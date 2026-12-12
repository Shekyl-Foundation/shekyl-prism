#!/usr/bin/env python3
"""Out-of-sample replication: train on the main batch, test on a fresh batch
(new message indices, same keys). Test accuracy on independent signatures
gives an exact binomial p-value against chance with no CV dependence.

Usage: replicate.py <train-dir> <test-dir> <out.json> [--level lvl1]
"""
import argparse, json, sys, os
import numpy as np
from scipy import stats
from sklearn.preprocessing import StandardScaler
from sklearn.linear_model import LogisticRegression
from sklearn.ensemble import RandomForestClassifier
from sklearn.neighbors import KNeighborsClassifier
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import analyze as A

ap = argparse.ArgumentParser()
ap.add_argument("train"); ap.add_argument("test"); ap.add_argument("out")
ap.add_argument("--level", default="lvl1"); ap.add_argument("--inject", type=float, default=0.10)
args = ap.parse_args()
p, _, tr = A.load(args.train, args.level)
_, _, te = A.load(args.test, args.level)
res = {"level": args.level}
for mode, inject in (("keyed", 0), ("public", 0), ("keyed", args.inject)):
    name = mode + ("+leak" if inject else "")
    a = [r for r in tr if r["ok"] and r["mode"] == mode]
    b = [r for r in te if r["ok"] and r["mode"] == mode]
    ya = np.array([r["key"] for r in a]); yb = np.array([r["key"] for r in b])
    k = len(set(ya))
    out = {"n_train": len(a), "n_test": len(b), "chance": 1 / k}
    for kind in ("raw", "j", "all"):
        Xa = A.features(a, p, kind); Xb = A.features(b, p, kind)
        if inject:
            Xa[:, 0] = A.leak(Xa[:, 0], ya, k, inject, a); Xb[:, 0] = A.leak(Xb[:, 0], yb, k, inject, b)
        sc = StandardScaler().fit(Xa); Xa = sc.transform(Xa); Xb = sc.transform(Xb)
        row = {}
        for mn, m in (("logistic_regression", LogisticRegression(max_iter=2000)),
                      ("knn_15", KNeighborsClassifier(n_neighbors=15)),
                      ("random_forest_100", RandomForestClassifier(n_estimators=100, min_samples_leaf=5, n_jobs=-1, random_state=1))):
            acc = float((m.fit(Xa, ya).predict(Xb) == yb).mean())
            c = int(round(acc * len(yb)))
            row[mn] = dict(accuracy=acc, binom_p=float(stats.binomtest(c, len(yb), 1 / k, alternative="greater").pvalue))
        out[kind] = row
    res[name] = out
json.dump(res, open(args.out, "w"), indent=1)
print("| Mode | Features | n train / test | chance | logistic acc (p) | k-NN acc (p) | random forest acc (p) |")
print("|---|---|---|---|---|---|---|")
for name in ("keyed", "public", "keyed+leak"):
    o = res[name]
    for kind in ("raw", "j", "all"):
        r = o[kind]
        print(f"| {name} | {kind} | {o['n_train']} / {o['n_test']} | {o['chance']:.4f} | " + " | ".join(
            f"{r[m]['accuracy']:.4f} ({r[m]['binom_p']:.2g})" for m in ("logistic_regression", "knn_15", "random_forest_100")) + " |")
