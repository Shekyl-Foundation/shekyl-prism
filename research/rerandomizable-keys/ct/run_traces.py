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
addr2line with inline frames.

Looking past a split. Two sequences that differ at one branch differ in
their hashes from there on, so a second branch behind the first would
not be seen. When the first differing blocks of a split are both inside
`fp2` (the crate this part may not change), the blocks of both arms up
to where the sequences meet again are added to an ignore list, the
group is run again without them, and this repeats until the group is one
class or splits at a site that is not `fp2`'s. Both results are
reported: the classes with nothing ignored, and the classes with the
listed blocks ignored. Every ignored block is listed with its site. The
list is kept in OUTDIR/ignore_ARCH.tsv and read at the start, so a full
run starts from what a sample found. The run counts only if `control-branch`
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


IGNORE = {}


def traced(arch, binary, tracehash, args, start, end, mark, dump=None, ignore=True):
    with tempfile.TemporaryDirectory() as tmp:
        fifo = Path(tmp) / "log"
        os.mkfifo(fifo)
        env = dict(os.environ)
        if dump:
            env["DUMP"] = dump
        if ignore and IGNORE:
            env["IGNORE"] = ",".join(sorted(IGNORE))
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


def locate(arch, binary, tracehash, args_a, args_b, a, b, start, end, mark, ignore):
    """The first differing address between two runs, and both sites."""
    lo = 0
    for (n1, h1), (n2, h2) in zip(a["chk"], b["chk"]):
        if n1 != n2 or h1 != h2:
            break
        lo = n1
    hi = lo + 65536
    da = traced(arch, binary, tracehash, args_a, start, end, mark, f"{lo}:{hi}", ignore)["pcs"]
    db = traced(arch, binary, tracehash, args_b, start, end, mark, f"{lo}:{hi}", ignore)["pcs"]
    for i in range(lo, hi + 1):
        if da.get(i) != db.get(i):
            # Where the two meet again: the fewest blocks to drop from each.
            arms = None
            for total in range(2, 13):
                for j in range(0, total + 1):
                    k = total - j
                    if i + j in da and i + k in db and da[i + j] == db[i + k] and \
                            all(da.get(i + j + t) == db.get(i + k + t) for t in range(1, 4)):
                        arms = ([da[i + t] for t in range(j)], [db[i + t] for t in range(k)])
                        break
                if arms:
                    break
            return {"index": i, "pc_a": da.get(i), "pc_b": db.get(i),
                    "site_a": addr2line(arch, binary, da[i]) if i in da else "(trace ended)",
                    "site_b": addr2line(arch, binary, db[i]) if i in db else "(trace ended)",
                    "branch_block": addr2line(arch, binary, da[i - 1]) if i - 1 in da else "",
                    "arms": arms}
    return {"index": None}


def owner_is_fp2(arch, binary, pc):
    """Whether a block's innermost source line outside the standard library is fp2's."""
    out = subprocess.run([TOOLS[arch] + "addr2line", "-i", "-e", str(binary), hex(int(pc, 16))],
                         capture_output=True, text=True).stdout
    for line in out.splitlines():
        if "/rustlib/src/rust/library/" in line or "/rustc/" in line or line.startswith("??"):
            continue
        return "fp2-0.6.0/src/" in line
    return False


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

    ignore_file = outdir / f"ignore_{arch}.tsv"
    if ignore_file.exists():
        for line in ignore_file.read_text().splitlines():
            if line and not line.startswith("#"):
                pc, site = line.split("\t", 1)
                IGNORE[pc] = site

    def classes(members, start, mark, ignore):
        with ThreadPoolExecutor(jobs) as pool:
            res = list(pool.map(lambda args: traced(arch, binary, tracehash, args, start, end, mark, None, ignore), members))
        to_exit, whole = {}, {}
        for i, r in enumerate(res):
            key = r["mark"] if mark else (r["count"], r["hash"])
            to_exit.setdefault(tuple(key), []).append(i)
            whole.setdefault((r["count"], r["hash"]), []).append(i)
        return res, to_exit, whole

    def summary(to_exit, whole):
        return {"classes": len(to_exit), "classes_with_the_exit": len(whole),
                "blocks": sorted(k[0] for k in to_exit),
                "class_sizes": sorted((len(v) for v in to_exit.values()), reverse=True)[:8],
                "hashes": sorted(k[1] for k in to_exit)[:8]}

    for (mode, name, entry), (start, mark, members) in groups.items():
        if not members:
            # A group with no walk would be skipped and the run would
            # still pass: refuse it.
            raise SystemExit(f"{cases}: no walk for {mode} {name} {entry}")
        res, to_exit, whole = classes(members, start, mark, False)
        item = {"walks": len(members), "nothing_ignored": summary(to_exit, whole), "divergences": [], "rounds": 0}
        label = f"{mode} {name} {entry}"
        print(arch, label, "walks", item["walks"], "classes", len(to_exit),
              "blocks", item["nothing_ignored"]["blocks"][:3], "with the exit", len(whole), flush=True)
        ordered = sorted(to_exit.values(), key=len, reverse=True)
        a = ordered[0][0]
        for other in ordered[1:3]:
            b = other[0]
            d = {"a": " ".join(members[a]), "b": " ".join(members[b]), "walks_in_b": len(other), "ignoring": 0,
                 **locate(arch, binary, tracehash, members[a], members[b], res[a], res[b], start, end, mark, False)}
            d.pop("arms", None)
            item["divergences"].append(d)
        # Look past the splits that are fp2's.
        if len(to_exit) > 1 and mode != "variable":
            for _ in range(24):
                res, to_exit, whole = classes(members, start, mark, True)
                if len(to_exit) == 1:
                    break
                ordered = sorted(to_exit.values(), key=len, reverse=True)
                a, b = ordered[0][0], ordered[1][0]
                d = locate(arch, binary, tracehash, members[a], members[b], res[a], res[b], start, end, mark, True)
                arms = d.pop("arms", None)
                in_fp2 = d.get("index") is not None and all(
                    owner_is_fp2(arch, binary, d[k]) for k in ("pc_a", "pc_b") if d.get(k))
                item["divergences"].append({"a": " ".join(members[a]), "b": " ".join(members[b]),
                                            "walks_in_b": len(ordered[1]), "ignoring": len(IGNORE), **d})
                # Every block left out must be fp2's, not the first of each arm only.
                if not (in_fp2 and arms and all(owner_is_fp2(arch, binary, pc) for pc in arms[0] + arms[1])):
                    break
                for pc in arms[0] + arms[1]:
                    IGNORE[pc] = addr2line(arch, binary, pc)
                item["rounds"] += 1
                ignore_file.write_text("# blocks left out of the sequence, and their sites\n" +
                                       "".join(f"{pc}\t{site}\n" for pc, site in sorted(IGNORE.items())))
            item["fp2_blocks_ignored"] = summary(to_exit, whole)
            print("  with fp2's located blocks ignored:", len(to_exit), "classes,", len(IGNORE), "blocks in the list", flush=True)
        item["classes"] = len(to_exit)
        report["groups"][label] = item
        for d in item["divergences"]:
            print("  SPLIT", d["a"], "|", d["b"], f"({d['walks_in_b']} walks, {d['ignoring']} ignored) at", d["index"],
                  "\n    A:", d.get("site_a"), "\n    B:", d.get("site_b"), "\n    after:", d.get("branch_block"), flush=True)
        if mode == "variable":
            ok &= item["classes"] > 1
        (outdir / f"traces_{arch}_{'_'.join(what)}.json").write_text(json.dumps(report, indent=1))

    fixed = [(k, v) for k, v in report["groups"].items() if not k.startswith("variable")]
    print("groups of a fixed mode or an operation with more than one class, nothing ignored:",
          [k for k, v in fixed if v["nothing_ignored"]["classes"] != 1] or "none")
    print("the same with fp2's located blocks ignored:", [k for k, v in fixed if v["classes"] != 1] or "none")
    print("ignored blocks:", len(IGNORE))
    print("the control and the variable mode in this call:", "flagged" if ok else "A CONTROL WAS MISSED: fix the harness")
    return 0 if ok else 1


sys.exit(main())
