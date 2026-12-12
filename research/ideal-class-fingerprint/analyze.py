#!/usr/bin/env python3
"""Ideal-class fingerprint analysis for branch experiment/ideal-class-fingerprint.

Reads the TSV rows written by prism-signer/examples/ideal_fingerprint.rs
(public signature bytes and local counters only) and asks whether the
public codomain curve / ideal class of PRISM signatures can be linked to
the signing key, with the native signing stream keyed (production) and
from a public seed (baseline).

Usage: analyze.py <data-dir> <out.json> [--level lvl1] [--seed 1]
"""
import argparse, glob, json, math, os, sys, time
import numpy as np
from scipy import stats
from sklearn.cluster import KMeans, DBSCAN, AgglomerativeClustering
from sklearn.metrics import (adjusted_rand_score, normalized_mutual_info_score,
                             silhouette_score)
from sklearn.preprocessing import StandardScaler
from sklearn.model_selection import StratifiedKFold, cross_val_score, permutation_test_score
from sklearn.linear_model import LogisticRegression
from sklearn.ensemble import RandomForestClassifier
from sklearn.neighbors import KNeighborsClassifier, NearestNeighbors

PRIMES = {"lvl1": 5 * 2**248 - 1, "lvl3": 65 * 2**376 - 1, "lvl5": 27 * 2**500 - 1}

# ---------------------------------------------------------------- F_{p^2}
def f2mul(a, b, p):
    return ((a[0]*b[0] - a[1]*b[1]) % p, (a[0]*b[1] + a[1]*b[0]) % p)
def f2sub(a, b, p):
    return ((a[0]-b[0]) % p, (a[1]-b[1]) % p)
def f2inv(a, p):
    n = (a[0]*a[0] + a[1]*a[1]) % p
    ni = pow(n, p-2, p)
    return (a[0]*ni % p, (-a[1]) * ni % p)
def j_invariant(A, p):
    """j of the Montgomery curve y^2 = x^3 + A x^2 + x: 256 (A^2-3)^3 / (A^2-4)."""
    A2 = f2mul(A, A, p)
    t = f2sub(A2, (3, 0), p)
    num = f2mul(f2mul(t, t, p), t, p)
    num = (256*num[0] % p, 256*num[1] % p)
    return f2mul(num, f2inv(f2sub(A2, (4, 0), p), p), p)
def legendre(x, p):
    x %= p
    if x == 0:
        return 0
    return 1 if pow(x, (p-1)//2, p) == 1 else -1

# ---------------------------------------------------------------- loading
def load(data_dir, level):
    p = PRIMES[level]
    rows = []
    for path in sorted(glob.glob(os.path.join(data_dir, f"sig_{level}_k*.tsv"))):
        for line in open(path):
            f = line.rstrip("\n").split("\t")
            if f[12] != "ok":
                rows.append(dict(key=int(f[0]), mode=f[1], idx=int(f[2]), ok=False))
                continue
            rows.append(dict(key=int(f[0]), mode=f[1], idx=int(f[2]), pk=f[3],
                             hash_candidates=int(f[6]), sig=bytes.fromhex(f[10]),
                             micros=int(f[11]), ok=True))
    fp = (len(rows[0]["pk"]) // 2) // 2
    for r in rows:
        if not r["ok"]:
            continue
        s = r["sig"]
        el = [int.from_bytes(s[i*fp:(i+1)*fp], "little") for i in range(10)]
        assert all(0 <= v < p for v in el)
        r["coords"] = el                       # A0 A1 Px0 Px1 Py0 Py1 Qx0 Qx1 Qy0 Qy1
        r["salt"] = s[10*fp:]
        A = (el[0], el[1])
        j = j_invariant(A, p)
        r["j"] = j
        nj = (j[0]*j[0] + j[1]*j[1]) % p
        r["cat"] = {
            "j_in_Fp": int(j[1] == 0),
            "chi_norm_j": legendre(nj, p),
            "chi_norm_A2m4": legendre(((A[0]**2 - A[1]**2 - 4)**2 + (2*A[0]*A[1])**2) % p, p),
            "j0_mod3": j[0] % 3, "j0_mod5": j[0] % 5, "j0_mod7": j[0] % 7,
            "j0_low4": j[0] & 15, "j1_low4": j[1] & 15,
            "A0_low4": A[0] & 15, "A1_low4": A[1] & 15,
        }
    return p, fp, rows

def features(rows, p, kind):
    """Numeric embeddings. raw: the 10 signature F_p coordinates / p.
    j: the isomorphism-class invariant j(E_sig) = (j0, j1) / p (the ideal class
    representation that does not depend on the curve model).
    bits: the low 8 bits of each of j0, j1, A0, A1 (bit-level bias).
    all: raw + j + bits."""
    X = []
    for r in rows:
        raw = [c / p for c in r["coords"]]
        jj = [r["j"][0] / p, r["j"][1] / p]
        bits = []
        for v in (r["j"][0], r["j"][1], r["coords"][0], r["coords"][1]):
            bits += [(v >> b) & 1 for b in range(8)]
        X.append({"raw": raw, "j": jj, "bits": bits, "all": raw + jj + bits}[kind])
    return np.array(X, dtype=float)

# ---------------------------------------------------------------- tests
T0 = time.time()
def log(msg):
    print(f"[{time.time() - T0:7.1f}s] {msg}", flush=True)

def purity(labels_true, labels_pred):
    tot = 0
    for c in set(labels_pred):
        m = labels_pred == c
        tot += np.bincount(labels_true[m]).max()
    return tot / len(labels_true)

def clustering(X, y, k, rng, perms=200):
    Xs = StandardScaler().fit_transform(X)
    out = {}
    km = KMeans(n_clusters=k, n_init=10, random_state=int(rng.integers(1 << 31))).fit_predict(Xs)
    # hierarchical: ward on a stratified subsample of at most 400 per label
    sub = np.concatenate([rng.choice(np.where(y == c)[0], min(400, (y == c).sum()), replace=False)
                          for c in np.unique(y)])
    ag = AgglomerativeClustering(n_clusters=k, linkage="ward").fit_predict(Xs[sub])
    # DBSCAN: eps = median 10th-NN distance, min_samples = 10
    d10 = NearestNeighbors(n_neighbors=11).fit(Xs).kneighbors(Xs)[0][:, 10]
    db = DBSCAN(eps=float(np.median(d10)), min_samples=10).fit_predict(Xs)
    for name, pred, yy in (("kmeans", km, y), ("agglomerative_ward", ag, y[sub]), ("dbscan", db, y)):
        ari = adjusted_rand_score(yy, pred)
        nmi = normalized_mutual_info_score(yy, pred)
        # permutation null for ARI/NMI: shuffle the key labels
        null_ari = np.array([adjusted_rand_score(rng.permutation(yy), pred) for _ in range(perms)])
        null_nmi = np.array([normalized_mutual_info_score(rng.permutation(yy), pred) for _ in range(perms)])
        out[name] = dict(ARI=ari, NMI=nmi, purity=purity(yy, pred),
                         chance_purity=np.bincount(yy).max() / len(yy),
                         clusters=int(len(set(pred) - {-1})), noise=int((pred == -1).sum()),
                         p_ARI=float((1 + (null_ari >= ari).sum()) / (perms + 1)),
                         p_NMI=float((1 + (null_nmi >= nmi).sum()) / (perms + 1)))
    ss = rng.choice(len(y), min(4000, len(y)), replace=False)
    out["silhouette_true_labels"] = float(silhouette_score(Xs[ss], y[ss]))
    return out

def bh(pvals):
    p = np.asarray(pvals); n = len(p)
    order = np.argsort(p); ranked = p[order] * n / (np.arange(n) + 1)
    q = np.minimum.accumulate(ranked[::-1])[::-1]
    out = np.empty(n); out[order] = np.minimum(q, 1); return out

def rbf_mmd_perm(A, B, rng, perms=500):
    Z = np.vstack([A, B]); n = len(A)
    sq = (Z * Z).sum(1)
    D = sq[:, None] + sq[None, :] - 2 * Z @ Z.T
    med = np.median(D[np.triu_indices(len(Z), 1)])
    K = np.exp(-D / med)
    def stat(idx):
        a, b = idx[:n], idx[n:]
        return K[np.ix_(a, a)].mean() + K[np.ix_(b, b)].mean() - 2 * K[np.ix_(a, b)].mean()
    base = np.arange(len(Z)); s0 = stat(base)
    null = np.array([stat(rng.permutation(len(Z))) for _ in range(perms)])
    return float(s0), float((1 + (null >= s0).sum()) / (perms + 1))

def jsd(c1, c2):
    p = c1 / c1.sum(); q = c2 / c2.sum(); m = (p + q) / 2
    def kl(a, b):
        mask = a > 0
        return float((a[mask] * np.log2(a[mask] / b[mask])).sum())
    return 0.5 * kl(p, m) + 0.5 * kl(q, m)

def distances(groups, rng, Xraw_by, Xj_by, mmd_n=600, mmd_perms=500, bins=16):
    """groups: list of (label, rows). Pairwise over all label pairs."""
    names = ["A0", "A1", "Px0", "Px1", "Py0", "Py1", "Qx0", "Qx1", "Qy0", "Qy1", "j0", "j1"]
    labels = [g[0] for g in groups]
    cont = {}
    for gi, (lab, rows) in enumerate(groups):
        cont[lab] = np.hstack([Xraw_by[lab], Xj_by[lab]])
    pair_rows = []
    ks_p = []
    for a in range(len(labels)):
        for b in range(a + 1, len(labels)):
            A, B = cont[labels[a]], cont[labels[b]]
            for f, nm in enumerate(names):
                ks = stats.ks_2samp(A[:, f], B[:, f])
                w = stats.wasserstein_distance(A[:, f], B[:, f])
                ca = np.histogram(A[:, f], bins=bins, range=(0, 1))[0].astype(float)
                cb = np.histogram(B[:, f], bins=bins, range=(0, 1))[0].astype(float)
                pair_rows.append(dict(a=labels[a], b=labels[b], feature=nm, ks=ks.statistic, ks_p=ks.pvalue,
                                      wasserstein=w, jsd_bits=jsd(ca + 0.5, cb + 0.5),
                                      tvd=0.5 * np.abs(ca / ca.sum() - cb / cb.sum()).sum()))
                ks_p.append(ks.pvalue)
    q = bh(ks_p)
    for r, qq in zip(pair_rows, q):
        r["ks_q_bh"] = qq
    # chi^2 homogeneity across all labels, per binned continuous feature and per categorical invariant
    chi = {}
    for f, nm in enumerate(names):
        tab = np.array([np.histogram(cont[l][:, f], bins=bins, range=(0, 1))[0] for l in labels])
        empty = int((tab.sum(0) == 0).sum())
        tab = tab[:, tab.sum(0) > 0]  # a canonical-model coordinate can live in half the range
        c2, pv, dof, _ = stats.chi2_contingency(tab)
        chi[nm] = dict(chi2=float(c2), dof=int(dof), p=float(pv), empty_bins=empty)
    cats = list(groups[0][1][0]["cat"].keys())
    for cn in cats:
        vals = sorted({r["cat"][cn] for _, rows in groups for r in rows})
        tab = np.array([[sum(1 for r in rows if r["cat"][cn] == v) for v in vals] for _, rows in groups])
        tab = tab[:, tab.sum(0) > 0]
        if tab.shape[1] < 2:
            chi[cn] = dict(chi2=0.0, dof=0, p=1.0, note="constant")
            continue
        c2, pv, dof, _ = stats.chi2_contingency(tab)
        chi[cn] = dict(chi2=float(c2), dof=int(dof), p=float(pv))
    chi_q = bh([v["p"] for v in chi.values()])
    for (k, v), qq in zip(chi.items(), chi_q):
        v["q_bh"] = float(qq)
    # MMD (RBF, median heuristic) on the 12-dim continuous embedding, pairwise
    mmd = []
    for a in range(len(labels)):
        for b in range(a + 1, len(labels)):
            A, B = cont[labels[a]], cont[labels[b]]
            A = A[rng.choice(len(A), min(mmd_n, len(A)), replace=False)]
            B = B[rng.choice(len(B), min(mmd_n, len(B)), replace=False)]
            s, pv = rbf_mmd_perm(A, B, rng, mmd_perms)
            mmd.append(dict(a=labels[a], b=labels[b], mmd2=s, p=pv))
    return pair_rows, chi, mmd

def summarize_pairs(pair_rows, mmd):
    ks = np.array([r["ks"] for r in pair_rows]); kp = np.array([r["ks_p"] for r in pair_rows])
    return dict(
        n_tests=len(pair_rows),
        ks_stat_max=float(ks.max()), ks_stat_mean=float(ks.mean()),
        ks_p_min=float(kp.min()), ks_bonferroni_min=float(min(1, kp.min() * len(kp))),
        ks_q_bh_min=float(min(r["ks_q_bh"] for r in pair_rows)),
        ks_raw_p_below_0_05=int((kp < 0.05).sum()), expected_below_0_05=round(0.05 * len(kp), 1),
        wasserstein_max=float(max(r["wasserstein"] for r in pair_rows)),
        wasserstein_mean=float(np.mean([r["wasserstein"] for r in pair_rows])),
        jsd_bits_max=float(max(r["jsd_bits"] for r in pair_rows)),
        jsd_bits_mean=float(np.mean([r["jsd_bits"] for r in pair_rows])),
        tvd_max=float(max(r["tvd"] for r in pair_rows)),
        tvd_mean=float(np.mean([r["tvd"] for r in pair_rows])),
        mmd2_max=float(max(m["mmd2"] for m in mmd)), mmd_p_min=float(min(m["p"] for m in mmd)),
        mmd_bh_q_min=float(bh([m["p"] for m in mmd]).min()),
        mmd_pairs=len(mmd))

def classify(X, y, rng, perms_fast=100, perms_rf=20):
    cv = StratifiedKFold(n_splits=5, shuffle=True, random_state=int(rng.integers(1 << 31)))
    Xs = StandardScaler().fit_transform(X)
    k = len(np.unique(y)); n = len(y)
    out = {"chance": 1.0 / k, "n": int(n)}
    models = {
        "logistic_regression": (LogisticRegression(max_iter=2000), perms_fast),
        "knn_15": (KNeighborsClassifier(n_neighbors=15), perms_fast),
        "random_forest_100": (RandomForestClassifier(n_estimators=100, min_samples_leaf=5, n_jobs=1,
                                                     random_state=int(rng.integers(1 << 31))), perms_rf),
    }
    for name, (m, perms) in models.items():
        if perms > 0:
            score, null, pv = permutation_test_score(m, Xs, y, cv=cv, n_permutations=perms, n_jobs=-1,
                                                     random_state=int(rng.integers(1 << 31)))
            null_mean, null_sd, pv = float(null.mean()), float(null.std()), float(pv)
        else:
            # no permutation null: the exact binomial test against chance below is the p-value
            score = float(cross_val_score(m, Xs, y, cv=cv, n_jobs=-1).mean())
            null_mean, null_sd, pv = 1.0 / k, float("nan"), float("nan")
        correct = int(round(score * n))
        binom = stats.binomtest(correct, n, 1.0 / k, alternative="greater").pvalue
        out[name] = dict(accuracy=float(score), null_mean=null_mean, null_sd=null_sd,
                         perm_p=pv, binom_p_vs_chance=float(binom),
                         ci95=[float(v) for v in stats.binomtest(correct, n).proportion_ci(0.95)])
    return out

def leak(col, y, k, rate, rows):
    """Positive control: a synthetic key fingerprint of known size. For a
    fraction rate of signatures (chosen by a hash of the message index, so
    the same rows in every embedding), the coordinate is replaced by a value
    in the key's own 1/k slice of [0, 1): (key_rank + u) / k, u the original
    coordinate. The other signatures are untouched. Coordinate 0 is A0/p for
    raw and all, j0/p for j."""
    col = col.copy()
    ranks = {v: i for i, v in enumerate(sorted(set(int(v) for v in y)))} if k > 1 else {}
    for i, r in enumerate(rows):
        if ((r["idx"] * 2654435761 + r["key"] * 40503) % 1000) < rate * 1000:
            col[i] = (ranks.get(int(y[i]), int(y[i]) % max(k, 1)) + col[i]) / max(k, 1)
    return col

def experiment(rows, p, mode, rng, args, inject=0.0):
    rows = [r for r in rows if r["ok"] and r["mode"] == mode]
    keys = sorted({r["key"] for r in rows})
    by = {k: [r for r in rows if r["key"] == k] for k in keys}
    y = np.array([r["key"] for r in rows])
    res = {"mode": mode, "keys": keys, "per_key": {str(k): len(v) for k, v in by.items()},
           "n_total": len(rows)}
    feats = {}
    for kind in ("raw", "j", "all"):
        X = features(rows, p, kind)
        if inject:
            X[:, 0] = leak(X[:, 0], y, len(keys), inject, rows)
        feats[kind] = X
    log(f"{mode}{' +inject' if inject else ''}: clustering")
    res["clustering"] = {kind: clustering(feats[kind], y, len(keys), rng, args.cluster_perms)
                         for kind in ("raw", "j", "all")}
    log("distances")
    Xraw_by = {k: feats["raw"][y == k] for k in keys}
    Xj_by = {k: feats["j"][y == k] for k in keys}
    pairs, chi, mmd = distances([(k, by[k]) for k in keys], rng, Xraw_by, Xj_by,
                                mmd_n=args.mmd_n, mmd_perms=args.mmd_perms)
    res["distance_summary"] = summarize_pairs(pairs, mmd)
    res["chi2_homogeneity"] = chi
    res["mmd_pairs"] = mmd
    log("classifiers")
    res["classifier"] = {kind: classify(feats[kind], y, rng, args.clf_perms, args.rf_perms)
                         for kind in ("raw", "j", "all")}
    # within-key split-half null: each key split into its even and odd indices
    log("split-half null")
    halves = []
    for k in keys:
        rk = by[k]
        ev = [r for r in rk if r["idx"] % 2 == 0]; od = [r for r in rk if r["idx"] % 2 == 1]
        Xr = features(rk, p, "raw"); Xjj = features(rk, p, "j")
        if inject:
            kk = np.full(len(rk), k)
            Xr[:, 0] = leak(Xr[:, 0], kk, len(keys), inject, rk)
            Xjj[:, 0] = leak(Xjj[:, 0], kk, len(keys), inject, rk)
        e = np.array([r["idx"] % 2 == 0 for r in rk])
        lab = ("even", "odd")
        pr, ch, mm = distances([(lab[0], ev), (lab[1], od)], rng,
                               {lab[0]: Xr[e], lab[1]: Xr[~e]}, {lab[0]: Xjj[e], lab[1]: Xjj[~e]},
                               mmd_n=args.mmd_n, mmd_perms=args.mmd_perms)
        Xa = np.hstack([Xr, Xjj]); yy = (~e).astype(int)
        cl = clustering(Xa, yy, 2, rng, args.cluster_perms)
        cf = classify(Xa, yy, rng, args.half_clf_perms, 0)
        halves.append(dict(key=k, distance_summary=summarize_pairs(pr, mm),
                           chi2_min_p=float(min(v["p"] for v in ch.values())),
                           kmeans_ARI=cl["kmeans"]["ARI"], kmeans_p=cl["kmeans"]["p_ARI"],
                           silhouette=cl["silhouette_true_labels"],
                           lr_acc=cf["logistic_regression"]["accuracy"], lr_p=cf["logistic_regression"]["perm_p"],
                           rf_acc=cf["random_forest_100"]["accuracy"], rf_p=cf["random_forest_100"]["binom_p_vs_chance"],
                           knn_acc=cf["knn_15"]["accuracy"], knn_p=cf["knn_15"]["perm_p"]))
    res["split_half_null"] = halves
    return res

def paired(rows, p, rng, args):
    """Same key, same message and nonce, keyed vs public stream: does the
    keyed stream change the codomain distribution at all?"""
    out = []
    keys = sorted({r["key"] for r in rows if r["ok"]})
    for k in keys:
        kr = {(r["mode"], r["idx"]): r for r in rows if r["ok"] and r["key"] == k}
        idx = sorted(i for (m, i) in kr if m == "keyed" and ("public", i) in kr)
        same_salt = sum(kr[("keyed", i)]["salt"] == kr[("public", i)]["salt"] for i in idx)
        same_A = sum(kr[("keyed", i)]["coords"][:2] == kr[("public", i)]["coords"][:2] for i in idx)
        same_j = sum(kr[("keyed", i)]["j"] == kr[("public", i)]["j"] for i in idx)
        a = [kr[("keyed", i)] for i in idx]; b = [kr[("public", i)] for i in idx]
        Xa = np.hstack([features(a, p, "raw"), features(a, p, "j")])
        Xb = np.hstack([features(b, p, "raw"), features(b, p, "j")])
        pr, ch, mm = distances([("keyed", a), ("public", b)], rng,
                               {"keyed": Xa[:, :10], "public": Xb[:, :10]},
                               {"keyed": Xa[:, 10:], "public": Xb[:, 10:]},
                               mmd_n=args.mmd_n, mmd_perms=args.mmd_perms)
        # paired correlation of j0/p between modes (would be ~1 if the stream did not matter)
        r_j0 = stats.spearmanr(Xa[:, 10], Xb[:, 10]).statistic
        out.append(dict(key=k, pairs=len(idx), same_salt=same_salt, same_A=same_A, same_j=same_j,
                        spearman_j0_keyed_vs_public=float(r_j0),
                        distance_summary=summarize_pairs(pr, mm),
                        chi2_min_p=float(min(v["p"] for v in ch.values()))))
    return out

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data"); ap.add_argument("out")
    ap.add_argument("--level", default="lvl1"); ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--mmd-n", type=int, default=600); ap.add_argument("--mmd-perms", type=int, default=200)
    ap.add_argument("--cluster-perms", type=int, default=50)
    ap.add_argument("--clf-perms", type=int, default=30); ap.add_argument("--rf-perms", type=int, default=0)
    ap.add_argument("--half-clf-perms", type=int, default=20)
    ap.add_argument("--inject", type=float, default=0.10,
                    help="positive control: fraction of signatures whose coordinate 0 is moved into a key-specific 1/k slice (0 disables)")
    args = ap.parse_args()
    rng = np.random.default_rng(args.seed)
    t0 = time.time()
    p, fp, rows = load(args.data, args.level)
    ok = [r for r in rows if r["ok"]]
    res = {"level": args.level, "p_bits": p.bit_length(), "fp_bytes": fp,
           "rows": len(rows), "ok": len(ok), "failed": len(rows) - len(ok),
           "distinct_j": {m: len({r["j"] for r in ok if r["mode"] == m}) for m in ("keyed", "public")},
           "distinct_pk": len({r["pk"] for r in ok}),
           "args": vars(args)}
    res["keyed"] = experiment(rows, p, "keyed", rng, args)
    res["public"] = experiment(rows, p, "public", rng, args)
    res["paired_keyed_vs_public"] = paired(rows, p, rng, args)
    if args.inject:
        res["positive_control_keyed_plus_shift"] = experiment(rows, p, "keyed", rng, args, inject=args.inject)
    res["seconds"] = time.time() - t0
    json.dump(res, open(args.out, "w"), indent=1, default=lambda o: o.item() if hasattr(o, "item") else str(o))
    print("wrote", args.out, "in", round(res["seconds"]), "s")

if __name__ == "__main__":
    main()
