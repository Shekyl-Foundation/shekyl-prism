#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Control-flow trace equality of the structural-ct probe under QEMU user mode.

Each case runs `inter` (admission, then the intersection with its Fermat
ladder) in a static release binary under `qemu-ARCH -d nochain,exec`; the
log streams through a FIFO into `tracehash`, which hashes the sequence of
translation-block PCs from the probe's entry to `probe_end`, split at
`mark_admitted`. Segments:

  admit         entry -> mark_admitted, compared across every case of the
                file (accepted, refused, marked).
  intersection  mark_admitted -> probe_end, compared across admitted cases.

A difference is located: checkpoints give the 65,536-PC window, a second
pair of runs dumps it, and the first differing PCs are named by addr2line
(inline frames). The run is void unless `control-branch` gives different
traces for a secret byte of 0 and 1.
Usage: run_traces.py ARCH BINARY CASEDIR OUTDIR JOBS KIND[,KIND]  (KIND: trace, public)
"""
import json
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
TRACEHASH = os.environ.get("TRACEHASH", "/workspace/sct/tracehash")
SETS = ["p248", "p324", "p376", "p500", "p664"]


def symbols(binary):
    out = subprocess.run(["nm", str(binary)], capture_output=True, text=True, check=True).stdout
    table = {}
    for addr, name in re.findall(r"^([0-9a-f]+) [tT] (\S+)$", out, re.M):
        m = re.search(r"\d+(probe_(?:admit|inter)_p\d+|probe_end|mark_admitted|control_branch)$", name)
        if m:
            table[m[1]] = addr
    return table


def traced(arch, binary, args, start, end, mark, dump=None):
    with tempfile.TemporaryDirectory() as tmp:
        fifo = Path(tmp) / "log"
        os.mkfifo(fifo)
        env = dict(os.environ)
        if dump:
            env["DUMP"] = dump
        # The reader opens the FIFO first; its output goes to a file so that
        # neither process can block on a full pipe.
        result = Path(tmp) / "hash.txt"
        cmd = f"{TRACEHASH} {start} {end} {mark or ''} < {fifo} > {result}"
        hasher = subprocess.Popen(cmd, shell=True, env=env)
        q = subprocess.run([f"qemu-{arch}", "-d", "nochain,exec", "-D", str(fifo), str(binary), *args],
                           capture_output=True, text=True)
        hasher.wait()
        out = result.read_text()
    if q.returncode:
        raise RuntimeError(f"probe failed {args}: {q.stderr[-400:]}")
    res = {"count": None, "hash": None, "mark": None, "chk": [], "pcs": {}}
    for line in out.splitlines():
        f = line.split()
        if f[0] == "count":
            res["count"] = int(f[1])
        elif f[0] == "hash":
            res["hash"] = f[1]
        elif f[0] == "mark":
            res["mark"] = (int(f[1]), f[2])
        elif f[0] == "chk":
            res["chk"].append((int(f[1]), f[2]))
        elif f[0] == "pc":
            res["pcs"][int(f[1])] = f[2]
        elif f[0] == "complete" and f[1] != "1":
            raise RuntimeError(f"incomplete trace {args}")
    return res


def addr2line(arch, binary, pcs):
    tool = "addr2line" if arch == "x86_64" else "aarch64-linux-gnu-addr2line"
    out = subprocess.run([tool, "-f", "-i", "-C", "-e", str(binary), *[hex(int(p, 16)) for p in pcs]],
                         capture_output=True, text=True).stdout
    return out.strip()


def locate(arch, binary, args_a, args_b, a, b, start, end, mark):
    """First differing PC index between two runs, and both sites."""
    lo = 0
    for (n1, h1), (n2, h2) in zip(a["chk"], b["chk"]):
        if n1 != n2 or h1 != h2:
            break
        lo = n1
    hi = lo + 65536
    da = traced(arch, binary, args_a, start, end, mark, f"{lo}:{hi}")["pcs"]
    db = traced(arch, binary, args_b, start, end, mark, f"{lo}:{hi}")["pcs"]
    for i in range(lo, hi + 1):
        if da.get(i) != db.get(i):
            sa = addr2line(arch, binary, [da[i]]) if i in da else "(trace ended)"
            sb = addr2line(arch, binary, [db[i]]) if i in db else "(trace ended)"
            prev = addr2line(arch, binary, [da[i - 1]]) if i - 1 in da else ""
            return {"index": i, "pc_a": da.get(i), "pc_b": db.get(i), "site_a": sa, "site_b": sb, "previous": prev}
    return {"index": None}


def main():
    arch, binary, casedir, outdir, jobs, kinds = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4]), int(sys.argv[5]), sys.argv[6].split(",")
    outdir.mkdir(parents=True, exist_ok=True)
    sym = symbols(binary)
    report = {"arch": arch, "binary": str(binary), "controls": {}, "sets": {}}
    # Control: a secret branch must change the trace.
    c = [traced(arch, binary, ["control-branch", "p248", "-", f"{k:06d}"], sym["control_branch"], sym["probe_end"], None)
         for k in (0, 1, 2)]
    report["controls"]["control-branch"] = {
        "secret 0 vs 1 differ": c[0]["hash"] != c[1]["hash"],
        "secret 0 vs 2 equal (same branch)": c[0]["hash"] == c[2]["hash"],
        "counts": [x["count"] for x in c]}
    void = not (c[0]["hash"] != c[1]["hash"] and c[0]["hash"] == c[2]["hash"])
    print(arch, "control-branch", report["controls"]["control-branch"], flush=True)
    for kind in kinds:
        for name in SETS:
            casefile = casedir / f"{kind}_{name}.tsv"
            rows = [l.split("\t")[:2] for l in casefile.read_text().splitlines()]
            start, end, mark = sym[f"probe_inter_{name}"], sym["probe_end"], sym["mark_admitted"]

            def work(i):
                return i, traced(arch, binary, ["inter", name, str(casefile), f"{i:06d}"], start, end, mark)

            with ThreadPoolExecutor(jobs) as pool:
                res = dict(pool.map(work, range(len(rows))))
            ref = 0
            admit_groups, inter_groups = {}, {}
            for i, (cname, verdict) in enumerate(rows):
                r = res[i]
                admit_groups.setdefault(r["mark"][1], []).append(i)
                if verdict != "reject-admission":
                    inter_groups.setdefault((r["hash"], r["count"] - r["mark"][0]), []).append(i)
            entry = {"cases": len(rows), "verdicts": {}, "admit_classes": [], "intersection_classes": [],
                     "admit_count": sorted({res[i]["mark"][0] for i in res}),
                     "total_count": sorted({res[i]["count"] for i in res})}
            for _, v in rows:
                entry["verdicts"][v] = entry["verdicts"].get(v, 0) + 1
            for h, members in admit_groups.items():
                entry["admit_classes"].append({"hash": h, "n": len(members),
                                               "verdicts": sorted({rows[i][1] for i in members}),
                                               "example": rows[members[0]][0]})
            for (h, n), members in inter_groups.items():
                entry["intersection_classes"].append({"hash": h, "pcs": n, "n": len(members),
                                                      "verdicts": sorted({rows[i][1] for i in members}),
                                                      "example": rows[members[0]][0]})
            # Locate every split against the class of the first case.
            entry["divergences"] = []
            groups = list(admit_groups.values())
            if len(groups) > 1:
                a = groups[0][0]
                for g in groups[1:]:
                    b = g[0]
                    loc = locate(arch, binary, ["inter", name, str(casefile), f"{a:06d}"],
                                 ["inter", name, str(casefile), f"{b:06d}"], res[a], res[b], start, end, mark)
                    entry["divergences"].append({"segment": "admit", "a": rows[a], "b": rows[b], **loc})
            igroups = list(inter_groups.values())
            if len(igroups) > 1:
                a = igroups[0][0]
                for g in igroups[1:]:
                    b = g[0]
                    loc = locate(arch, binary, ["inter", name, str(casefile), f"{a:06d}"],
                                 ["inter", name, str(casefile), f"{b:06d}"], res[a], res[b], start, end, mark)
                    entry["divergences"].append({"segment": "intersection", "a": rows[a], "b": rows[b], **loc})
            report["sets"][f"{kind} {name}"] = entry
            print(arch, kind, name, json.dumps({k: entry[k] for k in ("cases", "verdicts", "admit_count", "total_count")}),
                  "admit classes", len(groups), "intersection classes", len(igroups), flush=True)
            for d in entry["divergences"]:
                print("  DIVERGENCE", d["segment"], d["a"], d["b"], "at", d["index"], "\n   A:", d.get("site_a", "").replace("\n", " | "),
                      "\n   B:", d.get("site_b", "").replace("\n", " | "), "\n   branch block:", d.get("previous", "").replace("\n", " | "), flush=True)
            (outdir / f"traces_{arch}.json").write_text(json.dumps(report, indent=1))
    print("controls:", "VOID" if void else "trace control detected")
    return 1 if void else 0


sys.exit(main())
