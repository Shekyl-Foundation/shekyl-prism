#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""v2 CSVs -> two-class RTLF inputs + manifest.

  extract_v2.py OUTDIR RUNLABEL FILE...

Per process file (one `v2meta` line, then `v2,set,class,arm,phase,round,position,ns`):
  fixture arm fN  vs the process reference fixture (named in the meta line)
  null, injL, injM, injH  vs the reference fixture (they are copies of it)
  krand vs kfix           (fixed key vs fresh random key)
Each contrast over the whole run (n = rounds) and, for the control arms, also in
chunks of CHUNK rounds. Class "1" is the first named arm (reference or fixed key),
class "2" the other. Statistics recorded: Welch t, round-paired t, mean and median
differences.
"""
import collections, json, math, os, sys
import numpy as np
from scipy import stats

CHUNK = 4096
ARCHIVED_PHASES = ("adm", "herm", "full")
ADMISSION_PHASES = ("reducer_constructor", "herm", "full", "admission")
P248_ARMS = {"f0", "f1", "f2", "f3", "f4", "null", "injL", "injM", "injH", "kfix", "krand"}


def phase_layout(cells):
    """Both instruments have a fixed layout; require complete rounds in each."""
    phases = ARCHIVED_PHASES if any(p == "adm" for _, p in cells) else ADMISSION_PHASES
    if set(cells) != {(arm, phase) for arm in P248_ARMS for phase in phases}:
        raise ValueError("incomplete or unknown arm/phase layout")
    rounds = cells["f0", phases[0]].keys()
    if len(rounds) < 2 or min(rounds) != 0 or max(rounds) != len(rounds) - 1:
        raise ValueError("expected at least two consecutive rounds starting at zero")
    if any(data.keys() != rounds for data in cells.values()):
        raise ValueError("arm/phase cells disagree on round coverage")
    return phases

def write(out, cid, x, y):
    f = os.path.join(out, "inputs", cid + ".csv")
    with open(f, "w") as fh:
        fh.write("V1,V2\n" + "".join("1,%d\n" % max(v, 1) for v in x) + "".join("2,%d\n" % max(v, 1) for v in y))
    return f

def stat(x, y):
    x = np.asarray(x, float); y = np.asarray(y, float); d = y - x
    sd = d.std(ddof=1)
    return dict(t_welch=float(stats.ttest_ind(y, x, equal_var=False).statistic),
                t_paired=float(d.mean() * math.sqrt(len(d)) / sd) if sd else float("nan"),
                mean_diff_ns=float(y.mean() - x.mean()), median_diff_ns=float(np.median(y) - np.median(x)),
                sd_pair_ns=float(sd))

def main():
    out, run, files = sys.argv[1], sys.argv[2], sys.argv[3:]
    stems = [os.path.splitext(os.path.basename(path))[0] for path in files]
    if not stems or len(stems) != len(set(stems)):
        raise ValueError("expected process files with distinct output names")
    os.makedirs(out + "/inputs", exist_ok=True)
    man = []
    campaign_phases = None
    for path in files:
        base = os.path.splitext(os.path.basename(path))[0]
        meta = {}; cells = collections.defaultdict(dict)
        positions = collections.defaultdict(set)
        for line in open(path):
            p = line.strip().split(",")
            if p[0] == "v2meta":
                if meta or p[1:2] != ["p248"]:
                    raise ValueError(f"{path}: expected one P248 metadata record")
                meta = dict(kv.split("=", 1) for kv in p[2:] if "=" in kv); meta["set"] = p[1]
            elif p[0] == "v2":
                if len(p) != 8 or p[1:3] != ["p248", "sign-generic"]:
                    raise ValueError(f"{path}: unexpected measurement row")
                data = cells[p[3], p[4]]
                rnd = int(p[5])
                if rnd in data:
                    raise ValueError(f"{path}: duplicate cell in round {rnd}")
                pos, ns = int(p[6]), int(p[7])
                if pos in positions[rnd] or ns < 0:
                    raise ValueError(f"{path}: duplicate position or negative duration")
                positions[rnd].add(pos)
                data[rnd] = ns
        ref = meta.get("reference")
        if ref not in {"f0", "f1", "f2", "f3", "f4"}:
            raise ValueError(f"{path}: missing or unknown reference fixture")
        arms = sorted({a for a, _ in cells})
        phases = phase_layout(cells)
        complete = set(range(len(P248_ARMS) * len(phases)))
        if any(order != complete for order in positions.values()):
            raise ValueError(f"{path}: invalid position grid")
        if campaign_phases is not None and campaign_phases != phases:
            raise ValueError("cannot mix historical and admission processes in one run")
        campaign_phases = phases
        for ph in phases:
            pairs = []
            for a in arms:
                if a in (ref, "kfix", "krand"):
                    continue
                kind = "fixture" if a.startswith("f") else ("null" if a == "null" else "inject")
                pairs.append((ref, a, kind))
            pairs.append(("kfix", "krand", "keys"))
            for (r, a, kind) in pairs:
                cr, ca = cells[(r, ph)], cells[(a, ph)]
                rounds = sorted(set(cr) & set(ca))
                x = [cr[k] for k in rounds]; y = [ca[k] for k in rounds]
                spans = [("all", slice(0, len(x)))]
                if kind in ("null", "inject") and len(x) >= 2 * CHUNK:
                    spans += [("c%d" % i, slice(i * CHUNK, (i + 1) * CHUNK)) for i in range(len(x) // CHUNK)]
                for tag, sl in spans:
                    cid = "%s__%s__%s__%s__%s__%s" % (run, base, ph, a, "vs" + r, tag)
                    f = write(out, cid, x[sl], y[sl])
                    man.append(dict(id=cid, file=f, run=run, src=base, seed=meta.get("seed"), perm=meta.get("perm"),
                                    ref=ref, phase=ph, arm=a, versus=r, kind=kind, span=tag, n=len(x[sl]), **stat(x[sl], y[sl])))
            # identity contrasts: fixture f against the pooled other fixtures, independent of
            # which fixture is this process's reference
            fx = sorted(a for a in arms if a.startswith("f"))
            for f in fx:
                rounds = sorted(set.intersection(*[set(cells[(a, ph)]) for a in fx]))
                y = [cells[(f, ph)][k] for k in rounds]
                x = [cells[(a, ph)][k] for k in rounds for a in fx if a != f]
                cid = "%s__%s__%s__%s__vsothers__all" % (run, base, ph, f)
                fl = write(out, cid, x, y)
                yy = np.asarray(y, float); others = np.mean([[cells[(a, ph)][k] for k in rounds] for a in fx if a != f], axis=0)
                d = yy - others; sd = d.std(ddof=1)
                man.append(dict(id=cid, file=fl, run=run, src=base, seed=meta.get("seed"), perm=meta.get("perm"), ref=ref, phase=ph, arm=f,
                                versus="others", kind="loo", span="all", n=len(y),
                                t_welch=float(stats.ttest_ind(yy, np.asarray(x, float), equal_var=False).statistic),
                                t_paired=float(d.mean() * math.sqrt(len(d)) / sd), mean_diff_ns=float(d.mean()), median_diff_ns=float(np.median(yy) - np.median(x)),
                                sd_pair_ns=float(sd)))
    json.dump(man, open(out + "/manifest.json", "w"))
    print(len(man), "contrasts")

main()
