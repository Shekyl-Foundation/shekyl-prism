#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Check the P248 example's cell census. Durations are observations only."""
import csv
import os
import subprocess
from collections import Counter
from itertools import product
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
IDEALS = ROOT / "prism-ideal/examples/stage2c/ideals/p248.txt"
ROUNDS = 2
SEED = 29
COUNTS = {"sign-generic": 5, "prered-guard256": 6}
SPLIT = ("reducer_constructor", "red", "full", "inv", "herm", "nop")
CAMPAIGN = ("reducer_constructor", "herm", "full", "admission")
ARMS = ("f0", "f1", "f2", "f3", "f4", "null", "injL", "injM", "injH", "kfix", "krand")


def check(mode, pool):
    args = [mode, str(ROUNDS)]
    if mode != "matched":
        args.append(str(SEED))
    result = subprocess.run(["cargo", "run", "--quiet", "--release", "--locked", "-p",
                             "prism-ideal", "--example", "stage2c", "--", *args],
                            cwd=ROOT, env={**os.environ, "STAGE2C_KEYPOOL": str(pool)},
                            check=True, capture_output=True, text=True)
    rows = [r for r in csv.reader(result.stdout.splitlines()) if r[0] == mode]
    expected = Counter()
    found = Counter()
    positions = Counter()
    durations = []
    for cls, count in COUNTS.items():
        if mode == "matched":
            expected.update(product([cls], map(str, range(1, count + 1)), range(ROUNDS)))
        elif mode == "split":
            expected.update(product([cls], map(str, range(count + 1)), SPLIT, range(ROUNDS)))
        elif cls == "sign-generic":
            expected.update(product([cls], ARMS, CAMPAIGN, range(ROUNDS)))
    for _, name, cls, *data in rows:
        assert name == "p248"
        if mode == "matched":
            schedule, arm, repeat, first, reference_ns, other_ns = data
            assert schedule == "step-table" and first == str(int(repeat) % 2 == 0).lower()
            assert min(int(reference_ns), int(other_ns)) >= 0
            found[cls, arm, int(repeat)] += 1
        else:
            arm, phase, rnd, pos, ns = data
            assert int(ns) >= 0
            found[cls, arm, phase, int(rnd)] += 1
            positions[cls, int(rnd), int(pos)] += 1
            if phase == "admission" and arm.startswith("f"):
                durations.append(int(ns))
    assert expected == found, (mode, expected - found, found - expected)
    if mode != "matched":
        for cls, count in COUNTS.items():
            size = (count + 1) * len(SPLIT) if mode == "split" else len(ARMS) * len(CAMPAIGN)
            if mode == "split" or cls == "sign-generic":
                assert all(positions[cls, rnd, pos] == 1 for rnd, pos in product(range(ROUNDS), range(size)))
    print(f"{mode}: {len(rows)} cells")
    if durations:
        print(f"admission: {len(durations)} fixture cells, median {median(durations):g} ns")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("cell census requires assertions")
    with TemporaryDirectory() as directory:
        pool = Path(directory) / "smoke-keys.txt"
        roots = [line.split()[:3] for line in IDEALS.read_text().splitlines()]
        pool.write_text("".join(" ".join(root) + "\n" for root in roots[1:]))
        for mode in ("split", "matched", "v2"):
            check(mode, pool)
