#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Assembly scan of the fixed-work walk in the part 4 probe.

After research/structural-ct/scan_asm.py. From the two entries of the
fixed-work walk at each set (`region_fixed_tweak`, `region_fixed_drawn`)
the static call graph is followed through direct calls and tail jumps,
and not into the two exits (`fixed::exit_verdict`, `fixed::exit_row_8`):
what is under them is the verdict and the verifier's variable-time
search. In every function reached it lists:

  - instructions whose time can depend on their operands on common
    cores: integer divides (x86 div/idiv, AArch64 udiv/sdiv), and
    floating-point divides and square roots;
  - every conditional branch, counted by the source its innermost line
    belongs to (addr2line -i): `fp2`, this crate's `fixed` module, the
    hash (`sha3`, `keccak`), the barrier, the standard library, other.

A conditional branch is not by itself a leak: a loop over a public
width is one. Memcheck and the traces, which follow the data, decide;
the counts are for review, and they say where the code that was traced
comes from. What the scan adds to them is the first list: neither
Memcheck nor a trace of block addresses sees a divide's time.

"Elsewhere" is what a panic reaches (the C library, the unwinder): the
walk's bounds checks are on public lengths, and no run entered one.

What it does not see: an address computed from a secret value. On
x86-64 Memcheck reports those. On AArch64 nothing in this part does.

The scan counts only if it can see what it says is absent: the binary
must contain a hardware divide somewhere (the standard library has
them), and the reached code must contain the conditional branches the
runs located, when those are passed as KNOWN.

Usage: scan_asm.py ARCH BINARY OUTDIR [KNOWN_ADDRESS ...]
"""
import collections
import json
import re
import subprocess
import sys
from pathlib import Path

arch, binary, outdir = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
known = [int(a, 16) for a in sys.argv[4:]]
outdir.mkdir(parents=True, exist_ok=True)
prefix = "" if arch == "x86_64" else "aarch64-linux-gnu-"
listing = subprocess.run([prefix + "objdump", "-d", "-C", "--no-show-raw-insn", str(binary)],
                         capture_output=True, text=True, check=True).stdout

funcs, cur = {}, None
for line in listing.splitlines():
    m = re.match(r"^([0-9a-f]+) <(.+)>:$", line)
    if m:
        cur = m[2]
        funcs[cur] = []
        continue
    m = re.match(r"^\s+([0-9a-f]+):\s+(\S+)(?:\s+(.*))?$", line)
    if m and cur:
        funcs[cur].append((int(m[1], 16), m[2], (m[3] or "").strip()))

if arch == "x86_64":
    CALL = re.compile(r"^(call|jmp)q?$")
    COND = re.compile(r"^j(?!mp)[a-z]+$")
    VAR = re.compile(r"^(i?div[bwlq]?|div[sp][sd]|sqrt[sp][sd]|fdiv\w*|fsqrt)$")
else:
    CALL = re.compile(r"^(bl|b|blr|br)$")
    COND = re.compile(r"^(b\.\w+|cbz|cbnz|tbz|tbnz)$")
    VAR = re.compile(r"^([us]div|fdiv|fsqrt)$")
TARGET = re.compile(r"<(.+?)(?:\+0x[0-9a-f]+)?>$")
EXITS = ("fixed::exit_verdict", "fixed::exit_row_8")


def reach(roots):
    seen, todo, indirect = set(), list(roots), 0
    while todo:
        f = todo.pop()
        if f in seen or f not in funcs or any(e in f for e in EXITS):
            continue
        seen.add(f)
        for _, op, args in funcs[f]:
            if CALL.match(op):
                t = TARGET.search(args)
                if t and t[1] != f:
                    todo.append(t[1])
                elif not t:
                    indirect += 1
    return seen, indirect


def owners(addrs):
    """The class of each address: its innermost frame outside the standard library."""
    if not addrs:
        return {}
    out = subprocess.run([prefix + "addr2line", "-i", "-a", "-e", str(binary), *[hex(a) for a in addrs]],
                         capture_output=True, text=True).stdout
    chains, cur = {}, None
    for line in out.splitlines():
        if line.startswith("0x"):
            cur = int(line, 16)
            chains[cur] = []
        elif cur is not None:
            chains[cur].append(line)
    res = {}
    for a, chain in chains.items():
        cls = "std"
        for loc in chain:
            if "/rustlib/src/rust/library/" in loc or loc.startswith("??") or "/rustc/" in loc:
                continue
            if "fp2-0.6.0" in loc:
                cls = "fp2"
            elif "/src/fixed/" in loc:
                cls = "fixed"
            elif "sha3-" in loc or "keccak-" in loc:
                cls = "hash"
            elif "prism-ct-barrier" in loc:
                cls = "barrier"
            elif "ct_probe.rs" in loc:
                cls = "probe"
            else:
                cls = "other: " + "/".join(loc.split("/")[-3:]).split(":")[0]
            break
        res[a] = cls
    return res


report = {"arch": arch, "sets": {}}
anywhere = sum(1 for insns in funcs.values() for _, op, _ in insns if VAR.match(op))
ok = anywhere > 0
print(f"{arch}: variable-latency instructions anywhere in the binary: {anywhere}")
all_reached = set()
for name in ["248", "324", "376", "500", "664"]:
    roots = [f for f in funcs if re.search(rf"ct_probe::region_fixed_(tweak|drawn)::<.*Fixed{name}>$", f)]
    if len(roots) != 2:
        print(f"{arch} p{name}: {len(roots)} entries found, 2 expected")
        ok = False
        continue
    reached, indirect = reach(roots)
    all_reached |= reached
    var = [(a, op, args, f) for f in reached for a, op, args in funcs[f] if VAR.match(op)]
    branches = [a for f in reached for a, op, _ in funcs[f] if COND.match(op)]
    cls = owners(branches + [a for a, *_ in var])
    counts = collections.Counter(cls[a] for a in branches)
    entry = {"functions": len(reached), "instructions": sum(len(funcs[f]) for f in reached),
             "indirect_calls": indirect,
             "variable_latency": [{"address": hex(a), "op": op, "args": args, "function": f[:140], "class": cls[a]}
                                  for a, op, args, f in var],
             "conditional_branches": dict(sorted(counts.items())),
             "reached": sorted(f[:140] for f in reached)}
    report["sets"][f"p{name}"] = entry
    walk = ("fixed", "fp2", "hash", "barrier", "probe")
    shown = {k: v for k, v in sorted(counts.items()) if k in walk}
    shown["elsewhere"] = sum(v for k, v in counts.items() if k not in walk)
    print(f"{arch} p{name}: {entry['functions']} functions, {entry['instructions']} instructions, "
          f"{indirect} indirect calls; conditional branches {shown}; variable-latency instructions: "
          f"{sum(1 for row in entry['variable_latency'] if row['class'] in walk)} in the walk's code, "
          f"{sum(1 for row in entry['variable_latency'] if row['class'] not in walk)} elsewhere "
          f"{sorted({row['function'][:40] for row in entry['variable_latency'] if row['class'] not in walk})}",
          flush=True)
    for row in entry["variable_latency"]:
        if row["class"] in walk:
            print("   ", row["address"], row["op"], row["args"], "in", row["function"], f"({row['class']})")
inside = {a for f in all_reached for a, op, _ in funcs[f] if COND.match(op)}
for a in known:
    seen = a in inside
    print(f"{arch}: the located branch at {a:x}:", "seen" if seen else "NOT SEEN")
    ok &= seen
(outdir / f"asm_{arch}.json").write_text(json.dumps(report, indent=1))
print(f"{arch}: the scan", "counts" if ok else "DOES NOT COUNT: it cannot see what it says is absent")
sys.exit(0 if ok else 1)
