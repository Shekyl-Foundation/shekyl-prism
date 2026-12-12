#!/usr/bin/env python3
"""Print the REPORT tables from results_<level>.json files."""
import json, sys

def f(x, d=4):
    return f"{x:.{d}f}" if isinstance(x, float) else str(x)

def pe(x):
    return f"{x:.2g}"

for path in sys.argv[1:]:
    r = json.load(open(path))
    print(f"\n### {r['level']} (p of {r['p_bits']} bits): {r['ok']} signatures, {r['failed']} failures, "
          f"distinct j: {r['distinct_j']}, distinct public keys: {r['distinct_pk']}\n")
    modes = [("keyed", "Keyed stream (production)"), ("public", "Public stream (baseline)"),
             ("positive_control_keyed_plus_shift", "Positive control (keyed + 10% key-slice leak)")]
    modes = [m for m in modes if m[0] in r]
    print("**Clustering vs key labels** (ARI / NMI / purity, permutation p for ARI; silhouette of the true key labels)\n")
    print("| Mode | Features | k-means ARI | NMI | purity (chance) | p | ward ARI | p | DBSCAN clusters / noise | DBSCAN ARI | silhouette |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for m, name in modes:
        for kind, c in r[m]["clustering"].items():
            km, ag, db = c["kmeans"], c["agglomerative_ward"], c["dbscan"]
            print(f"| {name} | {kind} | {km['ARI']:.5f} | {km['NMI']:.5f} | {km['purity']:.3f} ({km['chance_purity']:.3f}) | {km['p_ARI']:.3f} | "
                  f"{ag['ARI']:.5f} | {ag['p_ARI']:.3f} | {db['clusters']} / {db['noise']} | {db['ARI']:.5f} | {c['silhouette_true_labels']:.4f} |")
    print("\n**Distances between keys** (all key pairs x 12 coordinates; MMD on the 12-dim embedding)\n")
    print("| Mode | KS max D | KS min p | BH min q | raw p<0.05 (expected) | W1 max | JSD max (bits) | TVD max | MMD^2 max | MMD min p | MMD BH min q |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for m, name in modes:
        d = r[m]["distance_summary"]
        print(f"| {name} | {d['ks_stat_max']:.4f} | {pe(d['ks_p_min'])} | {pe(d['ks_q_bh_min'])} | {d['ks_raw_p_below_0_05']} ({d['expected_below_0_05']}) | "
              f"{d['wasserstein_max']:.4f} | {d['jsd_bits_max']:.4f} | {d['tvd_max']:.4f} | {d['mmd2_max']:.5f} | {d['mmd_p_min']:.3f} | {d['mmd_bh_q_min']:.3f} |")
    print("\n**chi^2 homogeneity across keys** (binned coordinates and categorical invariants; min BH q, and the smallest few)\n")
    for m, name in modes:
        chi = r[m]["chi2_homogeneity"]
        worst = sorted(chi.items(), key=lambda kv: kv[1]["p"])[:3]
        qmin = min(v["q_bh"] for v in chi.values())
        consts = [k for k, v in chi.items() if v.get("note") == "constant"]
        print(f"- {name}: {len(chi)} tests, min BH q = {pe(qmin)}; smallest p: " +
              ", ".join(f"{k} p={pe(v['p'])}" for k, v in worst) + (f"; constant: {consts}" if consts else ""))
    print("\n**Signature-to-key classifiers** (5-fold CV accuracy; chance = 1/keys; permutation p; binomial p vs chance)\n")
    print("| Mode | Features | chance | logistic acc (p) | k-NN acc (p) | random forest acc (exact binomial p) |")
    print("|---|---|---|---|---|---|")
    for m, name in modes:
        for kind, c in r[m]["classifier"].items():
            lr, kn, rf = c["logistic_regression"], c["knn_15"], c["random_forest_100"]
            print(f"| {name} | {kind} | {c['chance']:.4f} | {lr['accuracy']:.4f} ({lr['perm_p']:.3f}) | {kn['accuracy']:.4f} ({kn['perm_p']:.3f}) | {rf['accuracy']:.4f} (binom {rf['binom_p_vs_chance']:.2g}) |")
    print("\n**Within-key split-half null** (even vs odd message index, same key)\n")
    print("| Mode | key | KS min p | BH min q | MMD min p | chi^2 min p | k-means ARI (p) | logistic acc (p) | RF acc (binom p) | k-NN acc (p) |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for m, name in modes[:2]:
        for h in r[m]["split_half_null"]:
            d = h["distance_summary"]
            print(f"| {name} | {h['key']} | {pe(d['ks_p_min'])} | {pe(d['ks_q_bh_min'])} | {d['mmd_p_min']:.3f} | {pe(h['chi2_min_p'])} | "
                  f"{h['kmeans_ARI']:.5f} ({h['kmeans_p']:.2f}) | {h['lr_acc']:.3f} ({h['lr_p']:.2f}) | {h['rf_acc']:.3f} ({h['rf_p']:.2f}) | {h['knn_acc']:.3f} ({h['knn_p']:.2f}) |")
    print("\n**Paired keyed vs public, same key, same message and nonce**\n")
    print("| key | pairs | same salt | same A | same j | Spearman j0 | KS min p | MMD min p | chi^2 min p |")
    print("|---|---|---|---|---|---|---|---|---|")
    for x in r["paired_keyed_vs_public"]:
        d = x["distance_summary"]
        print(f"| {x['key']} | {x['pairs']} | {x['same_salt']} | {x['same_A']} | {x['same_j']} | {x['spearman_j0_keyed_vs_public']:.4f} | {pe(d['ks_p_min'])} | {d['mmd_p_min']:.3f} | {pe(x['chi2_min_p'])} |")
