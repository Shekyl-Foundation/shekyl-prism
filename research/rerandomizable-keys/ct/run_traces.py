#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Control-flow trace equality under QEMU user mode: part 4.

Each walk of the input list runs in the static release probe under
`qemu-ARCH -d nochain,exec`; the log streams through a FIFO into
`tracehash` (research/structural-ct/tracehash), which hashes the
sequence of translation-block addresses from the entry of the region to
`probe_end` and reports the hash so far at the first entry to the exit.

What is compared is the sequence from the region's entry to its exit:

  fixed-off       entry -> `fixed::exit_verdict`
  fixed-variable  entry -> `fixed::exit_row_8`
  variable        entry -> `probe_end` (no exit: the whole walk branches)
  prim-OP         entry -> `probe_end`

A class is one such sequence. The two entries of the walk (from a tweak,
from drawn values) are two functions, so each has its own class at a
set. What comes after the exit is reported apart: it is the verdict, and
under row 8's exit the verifier's search.

A split is located: checkpoints give the 65,536-address window, a second
pair of runs dumps it, and the first differing addresses are named by
addr2line with inline frames. The run counts only if `control-branch`
gives different traces for a secret bit of 0 and 1 and equal traces for
0 and 2, and the `variable` mode (when asked for) splits at every set.
A secret index changes no trace: `control-index` is Memcheck's control.

Usage: run_traces.py ARCH BINARY TRACEHASH CASES.tsv OUTDIR JOBS WHAT[,WHAT]
  ARCH: x86_64, aarch64    WHAT: prims, fixed-off, fixed-variable, variable
"""
import json
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SETS = {"p248": "Fixed248", "p324": "Fixed324", "p376": "Fixed376", "p500": "Fixed500", "p664": "Fixed664"}
PRIMS = ["mul", "square", "invert", "sqrt", "is_square", "is_zero", "equals", "select",
         "cond_swap", "cond_negate", "encode", "less", "add_sub_negate"]
PRIM_VALUES = 20
TOOLS = {"x86_64": "", "aarch64": "aarch64-linux-gnu-"}


def symbols(arch, binary):
    out = subprocess.run([TOOLS[arch] + "nm", "-C", str(binary)], capture_output=True, text=True, check=True).stdout
    table = {}
    for addr, name in re.findall(r"^([0-9a-f]+) [tT] (.+)$", out, re.M):
        table.setdefault(name, addr)
    return table


def symbol(table, name, marker=None):
    """A function's address: plain, or the instance for one set."""
    if marker is None:
        return table[name]
    found = [a for n, a in table.items() if n.startswith(name + "::<") and n.endswith(f"::{marker}>")]
    if len(found) != 1:
        raise RuntimeError(f"{len(found)} symbols for {name} at {marker}")
    return found[0]


def traced(arch, binary, tracehash, args, start, end, mark, dump=None):
    with tempfile.TemporaryDirectory() as tmp:
        fifo = Path(tmp) / "log"
        os.mkfifo(fifo)
        env = dict(os.environ)
        if dump:
            env["DUMP"] = dump
        # The reader opens the FIFO first; its output goes to a file so that
        # neither process can block on a full pipe.
        result = Path(tmp) / "hash.txt"
        cmd = f"{tracehash} {start} {end} {mark or ''} < {fifo} > {result}"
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
        elif f[0] == "mark" and res["mark"] is None:
            res["mark"] = (int(f[1]), f[2])
        elif f[0] == "chk":
            res["chk"].append((int(f[1]), f[2]))
        elif f[0] == "pc":
            res["pcs"][int(f[1])] = f[2]
        elif f[0] == "complete" and f[1] != "1":
            raise RuntimeError(f"incomplete trace {args}")
    if mark and res["mark"] is None:
        raise RuntimeError(f"the exit was not entered: {args}")
    return res


def addr2line(arch, binary, pc):
    out = subprocess.run([TOOLS[arch] + "addr2line", "-f", "-i", "-C", "-e", str(binary), hex(int(pc, 16))],
                         capture_output=True, text=True).stdout
    lines = out.strip().splitlines()
    frames = [f"{re.sub(r'<[^<>]*>', '', lines[i])[-60:]} {'/'.join(lines[i + 1].split('/')[-2:])}"
              for i in range(0, len(lines) - 1, 2)]
    return " < ".join(frames[:4])


def locate(arch, binary, tracehash, args_a, args_b, a, b, start, end, mark):
    """The first differing address between two runs, and both sites."""
    lo = 0
    for (n1, h1), (n2, h2) in zip(a["chk"], b["chk"]):
        if n1 != n2 or h1 != h2:
            break
        lo = n1
    hi = lo + 65536
    da = traced(arch, binary, tracehash, args_a, start, end, mark, f"{lo}:{hi}")["pcs"]
    db = traced(arch, binary, tracehash, args_b, start, end, mark, f"{lo}:{hi}")["pcs"]
    for i in range(lo, hi + 1):
        if da.get(i) != db.get(i):
            return {"index": i, "pc_a": da.get(i), "pc_b": db.get(i),
                    "site_a": addr2line(arch, binary, da[i]) if i in da else "(trace ended)",
                    "site_b": addr2line(arch, binary, db[i]) if i in db else "(trace ended)",
                    "branch_block": addr2line(arch, binary, da[i - 1]) if i - 1 in da else ""}
    return {"index": None}


def main():
    arch, binary, tracehash = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    cases, outdir, jobs, what = Path(sys.argv[4]), Path(sys.argv[5]), int(sys.argv[6]), sys.argv[7].split(",")
    outdir.mkdir(parents=True, exist_ok=True)
    sym = symbols(arch, binary)
    end = sym["ct_probe::probe_end"]
    rows = [l.split("\t")[:3] for l in cases.read_text().splitlines() if l and not l.startswith("#")]
    report = {"arch": arch, "controls": {}, "groups": {}}
    ok = True

    def run(args, start, mark, dump=None):
        return traced(arch, binary, tracehash, args, start, end, mark, dump)

    c = [run(["control-branch", "p248", "0", str(k)], sym["ct_probe::control_branch"], None) for k in (0, 1, 2)]
    control = c[0]["hash"] != c[1]["hash"] and c[0]["hash"] == c[2]["hash"]
    report["controls"]["control-branch"] = {"bit 0 and bit 1 differ": c[0]["hash"] != c[1]["hash"],
                                            "0 and 2 equal": c[0]["hash"] == c[2]["hash"],
                                            "counts": [x["count"] for x in c]}
    print(arch, "control-branch", report["controls"]["control-branch"], flush=True)
    ok &= control

    groups = {}
    for w in what:
        for name, marker in SETS.items():
            if w == "prims":
                for op in PRIMS:
                    start = symbol(sym, "ct_probe::region_prim", marker)
                    groups[(f"prim-{op}", name, "values")] = (
                        start, None, [[f"prim-{op}", name, "0", f"v{v}"] for v in range(PRIM_VALUES)])
                continue
            for letter, entry in (("t", "tweak"), ("e", "drawn")):
                kind = "fixed" if w.startswith("fixed") else "variable"
                start = symbol(sym, f"ct_probe::region_{kind}_{entry}", marker)
                mark = None
                if w == "fixed-off":
                    mark = sym["rerandomizable_keys_walk::fixed::exit_verdict"]
                elif w == "fixed-variable":
                    mark = symbol(sym, "rerandomizable_keys_walk::fixed::exit_row_8", marker)
                members = [[w, n, k, case] for n, k, case in rows if n == name and case.startswith(letter)]
                groups[(w, name, entry)] = (start, mark, members)

    for (mode, name, entry), (start, mark, members) in groups.items():
        if not members:
            continue
        with ThreadPoolExecutor(jobs) as pool:
            res = list(pool.map(lambda args: run(args, start, mark), members))
        to_exit, whole = {}, {}
        for i, r in enumerate(res):
            key = r["mark"] if mark else (r["count"], r["hash"])
            to_exit.setdefault(tuple(key), []).append(i)
            whole.setdefault((r["count"], r["hash"]), []).append(i)
        item = {"walks": len(members), "classes": len(to_exit), "classes_with_the_exit": len(whole),
                "blocks": sorted(k[0] for k in to_exit)[:8],
                "class_sizes": sorted((len(v) for v in to_exit.values()), reverse=True)[:8],
                "hashes": sorted(k[1] for k in to_exit)[:8], "divergences": []}
        ordered = sorted(to_exit.values(), key=len, reverse=True)
        a = ordered[0][0]
        for other in ordered[1:4]:
            b = other[0]
            item["divergences"].append({"a": " ".join(members[a]), "b": " ".join(members[b]), "walks_in_b": len(other),
                                        **locate(arch, binary, tracehash, members[a], members[b], res[a], res[b], start, end, mark)})
        report["groups"][f"{mode} {name} {entry}"] = item
        print(arch, mode, name, entry, "walks", item["walks"], "classes", item["classes"],
              "blocks", item["blocks"][:3], "with the exit", item["classes_with_the_exit"], flush=True)
        for d in item["divergences"]:
            print("  SPLIT", d["a"], "|", d["b"], f"({d['walks_in_b']} walks) at", d["index"],
                  "\n    A:", d.get("site_a"), "\n    B:", d.get("site_b"), "\n    after:", d.get("branch_block"), flush=True)
        if mode == "variable":
            ok &= item["classes"] > 1
        (outdir / f"traces_{arch}_{'_'.join(what)}.json").write_text(json.dumps(report, indent=1))

    fixed = [(k, v) for k, v in report["groups"].items() if not k.startswith("variable")]
    print("groups of a fixed mode or an operation with more than one class:",
          [k for k, v in fixed if v["classes"] != 1] or "none")
    print("the control and the variable mode in this call:", "flagged" if ok else "A CONTROL WAS MISSED: fix the harness")
    return 0 if ok else 1


sys.exit(main())
