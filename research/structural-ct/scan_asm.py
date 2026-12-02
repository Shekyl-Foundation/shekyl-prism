#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Assembly scan of the structural-ct probe's release code.

From each probe symbol (`probe_admit_SET`, `probe_inter_SET`) the static call
graph is followed through direct calls and tail jumps. In every reached
function it lists:

  - integer hardware divides (x86 div/idiv, AArch64 udiv/sdiv) and other
    instructions whose latency can depend on operands on common cores
    (x86 FP divide/sqrt; AArch64 fdiv/fsqrt);
  - every conditional branch, with its inline source chain (addr2line -i).

Each branch's innermost source line is classed by the code it belongs to:
`public` (prism-verify's primality, public `Int`, core/std/alloc, loop
bounds over public widths) or `secret-type` (prism-int secret code or
the ideal module). A branch in secret-type code is not by itself a leak:
Memcheck, which tracks the data, decides; the list is for review.
One pattern is tagged on sight: a conditional branch whose innermost line
is `SecretInt::from_parts` (secret.rs:472) or `is_zero` (secret.rs:32),
the sign normalization `negative & (is_zero(fold(limbs)) ^ 1)` that LLVM
can compile to a jump on "magnitude is zero" (Memcheck flags each such
site it executes).
The run is void unless `control_div` is found to contain a divide.
Usage: scan_asm.py ARCH BINARY OUTDIR
"""
import collections
import json
import re
import subprocess
import sys
from pathlib import Path

arch, binary, outdir = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
outdir.mkdir(parents=True, exist_ok=True)
objdump = "objdump" if arch == "x86_64" else "aarch64-linux-gnu-objdump"
a2l = "addr2line" if arch == "x86_64" else "aarch64-linux-gnu-addr2line"
listing = subprocess.run([objdump, "-d", "--no-show-raw-insn", str(binary)], capture_output=True, text=True, check=True).stdout

funcs = {}
order = []
cur = None
for line in listing.splitlines():
    m = re.match(r"^([0-9a-f]+) <(.+)>:$", line)
    if m:
        cur = m[2]
        funcs[cur] = {"addr": int(m[1], 16), "insns": []}
        order.append(cur)
        continue
    m = re.match(r"^\s+([0-9a-f]+):\s+(\S+)(?:\s+(.*))?$", line)
    if m and cur:
        funcs[cur]["insns"].append((int(m[1], 16), m[2], (m[3] or "").strip()))

if arch == "x86_64":
    CALL = re.compile(r"^(call|jmp)q?$")
    COND = re.compile(r"^j(?!mp)[a-z]+$")
    DIV = re.compile(r"^i?div[bwlq]?$")
    VAR = re.compile(r"^(i?div[bwlq]?|div[sp][sd]|sqrt[sp][sd]|fdiv\w*|fsqrt)$")
else:
    CALL = re.compile(r"^(bl|b)$")
    COND = re.compile(r"^(b\.\w+|cbz|cbnz|tbz|tbnz)$")
    DIV = re.compile(r"^[us]div$")
    VAR = re.compile(r"^([us]div|fdiv|fsqrt)$")
target = re.compile(r"<([^>+]+)(?:\+0x[0-9a-f]+)?>")


def reach(roots):
    seen, todo, indirect = set(), list(roots), 0
    while todo:
        f = todo.pop()
        if f in seen or f not in funcs:
            continue
        seen.add(f)
        for _, op, args in funcs[f]["insns"]:
            if CALL.match(op):
                t = target.search(args)
                if t and t[1] != f:
                    todo.append(t[1])
                elif not t:
                    indirect += 1
    return seen, indirect


def demangle(names):
    out = subprocess.run(["c++filt"], input="\n".join(names), capture_output=True, text=True).stdout.splitlines()
    return dict(zip(names, out))


def lines_for(addrs):
    if not addrs:
        return {}
    out = subprocess.run([a2l, "-i", "-a", "-f", "-C", "-e", str(binary), *[hex(a) for a in addrs]],
                         capture_output=True, text=True).stdout
    res, cur = {}, None
    for line in out.splitlines():
        if line.startswith("0x"):
            cur = int(line, 16)
            res[cur] = []
        elif cur is not None:
            res[cur].append(line)
    # pairs: function, file:line (innermost first)
    return {a: [(v[i], v[i + 1] if i + 1 < len(v) else "") for i in range(0, len(v), 2)] for a, v in res.items()}


def owner(chain):
    """Class of the innermost frame that is not the Rust standard library."""
    for fn, loc in chain:
        if "/rustlib/src/rust/library/" in loc or loc.startswith("??"):
            continue
        if "prism-verify/src/prime" in loc:
            return "public:prime", fn, loc
        if "prism-int/src/public.rs" in loc or "prism-int/src/number.rs" in loc or "prism-int/src/division.rs" in loc:
            return "public:Int", fn, loc
        if loc.endswith(("prism-int/src/secret.rs:472", "prism-int/src/secret.rs:32")):
            return "SECRET-DATA:from_parts-is_zero", fn, loc
        if "prism-int/src/secret" in loc or "prism-int/src/limbs.rs" in loc or "prism-ct-barrier" in loc:
            return "secret-type:prism-int", fn, loc
        if "shekyl-prism/src/ideal" in loc:
            return "ideal", fn, loc
        if "examples/structural_ct" in loc or "examples/stage2c" in loc:
            return "probe", fn, loc
        return "other", fn, loc
    fn, loc = chain[0] if chain else ("?", "?")
    return "std", fn, loc


report = {"arch": arch, "binary": str(binary), "control": {}, "probes": {}}
ctl = [f for f in funcs if re.search(r"control_div", f)]
report["control"]["control_div has a divide"] = any(DIV.match(op) for f in ctl for _, op, _ in funcs[f]["insns"])
dem = demangle(list(funcs))
for name in ["p248", "p324", "p376", "p500", "p664"]:
    for mode in ("admit", "inter"):
        root = [f for f in funcs if re.search(rf"probe_{mode}_{name}$", f)]
        reached, indirect = reach(root)
        var = []
        branches = []
        for f in reached:
            for a, op, args in funcs[f]["insns"]:
                if VAR.match(op):
                    var.append((a, op, args, f))
                if COND.match(op):
                    branches.append((a, op, f))
        chains = lines_for([a for a, *_ in var] + [a for a, *_ in branches])
        vrows = []
        for a, op, args, f in var:
            cls, fn, loc = owner(chains.get(a, []))
            vrows.append({"addr": hex(a), "op": op, "args": args, "function": dem[f][:160], "class": cls, "site": f"{fn} {loc}"})
        brows = collections.Counter()
        bsites = collections.defaultdict(list)
        for a, op, f in branches:
            cls, fn, loc = owner(chains.get(a, []))
            brows[cls] += 1
            key = f"{cls}\t{fn[:110]}\t{loc.split('/workspace/wt-dev-fcca2ea/')[-1]}"
            bsites[key].append(hex(a))
        entry = {"functions": len(reached), "instructions": sum(len(funcs[f]["insns"]) for f in reached),
                 "indirect_calls": indirect, "variable_latency": vrows, "branches_by_class": dict(brows),
                 "branch_sites": {k: len(v) for k, v in sorted(bsites.items())},
                 "data_branch_chains": {a: [f"{fn} {loc.split('/workspace/wt-dev-fcca2ea/')[-1]}" for fn, loc in chains[int(a, 16)]]
                                        for k, v in bsites.items() if k.startswith("SECRET-DATA") for a in v},
                 "divide_callers": sorted({dem[f][:140] for f in reached for _, op, args in funcs[f]["insns"]
                                           if CALL.match(op) and re.search(r"<__(u?div|u?mod)[a-z]i3>", args)})}
        report["probes"][f"{mode} {name}"] = entry
        vl = collections.Counter((r["class"], r["op"]) for r in vrows)
        print(f"{arch} {mode} {name}: {entry['functions']} functions, {entry['instructions']} instructions, "
              f"{indirect} indirect calls; variable-latency {dict(vl)}; branches {dict(brows)}", flush=True)
print("control_div divide found:", report["control"]["control_div has a divide"])
(outdir / f"asm_{arch}.json").write_text(json.dumps(report, indent=1))
sys.exit(0 if report["control"]["control_div has a divide"] else 1)
