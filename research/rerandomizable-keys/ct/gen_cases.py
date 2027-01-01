#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""The input list of part 4's structural runs.

For each set and each of its four test keys: the first 40 tweaks of the
probe's seeded list and the 48 edge walks. Then tweaks are added, key by
key, until every masked choice of the walk has been exercised at every
set: each d, each sign at row 3, each n from 1 to 6 and an n above 6,
each choice at row 5, each of the six winners at row 6.

The probe's `choices` mode says which choices a walk made. It runs the
walk natively, with no instrument, and checks on the way that the
fixed-work walk (row 8 off and variable) returns the variable-time
walk's bytes.

Usage: gen_cases.py PROBE OUT.tsv    (PROBE: a native build of ct_probe)
Writes lines `set key case d sign n difference model`, and prints the
counts.
"""
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

SETS = ["p248", "p324", "p376", "p500", "p664"]
TWEAKS, EDGES, KEYS = 40, 48, 4
WANTED = ([("d", v) for v in range(3)] + [("sign", v) for v in range(2)]
          + [("n", v) for v in range(1, 8)] + [("difference", v) for v in range(2)]
          + [("model", v) for v in range(6)])


def choices(probe, name, key, case):
    out = subprocess.run([probe, "choices", name, str(key), case],
                         capture_output=True, text=True, check=True).stdout.split()
    assert out[:3] == [name, str(key), case], out
    return {k: int(v) for k, v in (cell.split("=") for cell in out[3:8])}


def classes(row):
    return {("d", row["d"]), ("sign", row["sign"]), ("n", min(row["n"], 7)),
            ("difference", row["difference"]), ("model", row["model"])}


def main():
    probe, out = sys.argv[1], sys.argv[2]
    lines = []
    for name in SETS:
        tasks = [(key, f"t{i}") for key in range(KEYS) for i in range(TWEAKS)]
        tasks += [(key, f"e{i}") for key in range(KEYS) for i in range(EDGES)]
        with ThreadPoolExecutor(8) as pool:
            rows = list(pool.map(lambda t: (t, choices(probe, name, *t)), tasks))
        seen = set()
        for _, row in rows:
            seen |= classes(row)
        # More tweaks until every choice appears: key 0's tweak 40, key 1's
        # tweak 40, ..., then tweak 41, and so on. A tweak is kept only if
        # it exercises a choice not yet seen.
        index, added = TWEAKS, 0
        while not seen.issuperset(WANTED):
            for key in range(KEYS):
                row = choices(probe, name, key, f"t{index}")
                if classes(row) - seen:
                    rows.append(((key, f"t{index}"), row))
                    seen |= classes(row)
                    added += 1
            index += 1
            assert index < 5000, "a choice does not appear"
        counts = {}
        for (key, case), row in rows:
            lines.append(f"{name}\t{key}\t{case}\t{row['d']}\t{row['sign']}\t{row['n']}\t{row['difference']}\t{row['model']}")
            for cls in classes(row):
                counts[cls] = counts.get(cls, 0) + 1
        print(f"{name}: {len(rows)} walks ({added} added, tweaks searched to {index - 1});",
              " ".join(f"{k}{'>=7' if (k, v) == ('n', 7) else '=' + str(v)}:{counts[(k, v)]}" for k, v in WANTED))
    header = ("# The input list of part 4's structural runs. Written by ct/gen_cases.py.\n"
              "# case: tN is tweak N of the probe's seeded list, eN is edge walk N of 48.\n"
              "# The last five columns are the masked choices the fixed-work walk made.\n"
              "# set\tkey\tcase\td\tsign\tn\tdifference\tmodel\n")
    with open(out, "w") as f:
        f.write(header + "\n".join(lines) + "\n")
    print(f"{len(lines)} walks")


main()
