#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""The tables of part 3d's measurements, from the committed output of the runs.

`docs/benchmarks/stage3d/<set>.tsv` holds the tab-separated lines that the
ignored test `measure::tests::<set>` of `prism-norm-equation` printed (its
README has the commit and the command). This script reads them, holds the
identities the counts of a call satisfy, and prints the tables of the
notebook's entry as Markdown. `--check` holds the identities, holds the
committed `docs/benchmarks/stage3d/TABLES.md` to what it would print, and
prints one line; CI runs it.

The identities, for every set, input kind, exponent and arm:

- every pass ends in exactly one of: the generator refused at step 1, or
  by the reference's first condition; a multiplier skipped; step 2's drop;
  one of step 5's four refusals, or the reference's second condition; F5
  finding no pair; or one of step 7's six outcomes;
- every generator ends in exactly one of: step 1's refusal, the
  reference's first condition, step 2's drop, not being retained, its cap,
  one of step 7's three drops, or the witness of its call; but that a
  call which ends at the cap `passes` may leave one generator with none of
  these, the one the cap stopped between two multipliers;
- a witness is one of step 7's three acceptances, and `b = 1` is the two
  of them that transform;
- a call ends with a witness, at the cap `passes`, or in another way the
  output names, and an arm counts no refusal by a condition it has off;
- the split of an arm by the parity of the input's least norm `n` adds up
  to the arm, column by column; the signing inputs with `n` even are as
  many as part 3c counted; and where `n` is odd the arm `derived` is the
  arm `sum`, every count;
- an arm's witnesses against the plain arm's add up to the arm's
  witnesses on one side and the plain arm's on the other.

"F5 calls" in the tables is a sum of events, not a count the run made: the
passes that F5 refused and those that reached step 7.
"""
import contextlib
import io
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "docs/benchmarks/stage3d"
TABLES = DATA / "TABLES.md"
E = {"p248": 248, "p324": 324, "p376": 376, "p500": 500, "p664": 664}
# `f = (p + 1)/2^e` (item 38 of the specification's section 1).
COFACTOR = {"p248": 5, "p324": 3, "p376": 65, "p500": 27, "p664": 17}
# Part 3c's figures on the same keys (the notebook's entry of 2026-12-25).
THREE_C = {"p248": (76328, 2048), "p324": (98962, 2046), "p376": (116875, 2064), "p500": (143801, 2063),
           "p664": (203460, 2025)}
KEYS, INTERSECTIONS, DEEP_KEYS, DEEP_DRAWS = 512, 4096, 32, 256
ARMS = ("plain", "both", "generator", "sum", "derived")
CONDITIONS = ("generator_norm", "M_zero_mod_8", "M_four_mod_8_n_even")
SWITCHED = {"plain": (False, False, False), "both": (True, True, False), "generator": (True, False, False),
            "sum": (False, True, False), "derived": (False, True, True)}
PARITIES = ("even", "odd", "refused-by-f9")
# The columns of a line `f10-by-parity` after the parity.
SPLIT = ("calls", "witnesses", "passes", "generators", "f5", "fewer", "equal", "more", "same", "another", "lost",
         "gained", "neither")
STEP_SEVEN = ("even_first_degree", "untransformed", "one_accept", "one_drop", "i_accept", "i_drop")
ACCEPTS = ("untransformed", "one_accept", "i_accept")
PASS_ENDS = ("generator_nonunit", "skipped", "step2_drop", "M_nonpositive", "M_wrong_residue_for_0",
             "M_wrong_residue_for_1", "M_wrong_residue_for_2", "F5_none") + STEP_SEVEN
GENERATOR_ENDS = ("generator_nonunit", "step2_drop", "not_retained", "generator_cap", "even_first_degree",
                  "one_drop", "i_drop")
F5_CALLS = ("F5_none",) + STEP_SEVEN


class Run:
    """The facts of one set's output."""

    def __init__(self, name):
        self.name = name
        self.facts = defaultdict(list)
        for line in (DATA / f"{name}.tsv").read_text().splitlines():
            key, *rest = line.split("\t")
            self.facts[key].append(rest)

    def rows(self, fact, *key):
        key = tuple(str(part) for part in key)
        return [row[len(key):] for row in self.facts[fact] if tuple(row[:len(key)]) == key]

    def number(self, fact, *key):
        (row,) = self.rows(fact, *key)
        (value,) = row
        return int(value)

    def cells(self):
        """Every input kind, exponent and arm the run has."""
        e = E[self.name]
        for kind in ("key", "signing"):
            for t in (e, e - 2):
                for arm in ARMS:
                    if self.rows("f10-calls", self.name, kind, t, arm):
                        yield kind, t, arm

    def cell(self, kind, t, arm):
        at = (self.name, kind, t, arm)
        events = {name: int(count) for name, count in self.rows("f10-event", *at)}
        conditions = {name: int(count) for name, count in self.rows("f10-condition", *at)}
        ends = {label: int(count) for label, count in self.rows("f10-end", *at)}
        return {
            "calls": self.number("f10-calls", *at),
            "witnesses": self.number("f10-witnesses", *at),
            "at_passes": self.number("f10-exhausted-passes", *at),
            "by_f9": self.number("f10-refused-by-f9", *at),
            "other": self.number("f10-other-ends", *at),
            "halved": self.number("f10-halved", *at),
            "passes": self.number("f10-passes-total", *at),
            "passes_most": self.number("f10-passes-most", *at),
            "generators": self.number("f10-generators-total", *at),
            "generators_most": self.number("f10-generators-most", *at),
            "events": events,
            "conditions": conditions,
            "ends": ends,
            "spread": [(int(power), int(calls)) for power, calls in self.rows("f10-passes-log2", *at)],
            "f5": sum(events[name] for name in F5_CALLS),
            "against": [int(count) for count in (self.rows("f10-passes-against-plain", *at) or [[]])[0]],
            "returned": [int(count) for count in (self.rows("f10-witness-against-plain", *at) or [[]])[0]],
            "split": {row[0]: dict(zip(SPLIT, map(int, row[1:]), strict=True))
                      for row in self.rows("f10-by-parity", *at)},
        }

    def hold(self):
        """The identities of the docstring, and the run's shape."""
        name, e = self.name, E[self.name]
        assert self.number("keys", name) == KEYS and self.number("keys-not-made", name) == 0, name
        assert (self.number("cap-passes", name), self.number("cap-per-generator", name)) == (400_000, 20_000), name
        assert (self.number("f8-candidates-total", name), self.number("f9-even", name, "signing")) == THREE_C[name]
        made = self.number("signing-intersections", name)
        assert made + self.number("signing-intersection-refused", name) == 8 * KEYS, name
        cells = list(self.cells())
        wanted = [(kind, t, arm) for kind in ("key", "signing") for t in (e, e - 2) for arm in ARMS
                  if kind == "key" or t == e or arm in ("plain", "both")]
        assert cells == wanted, (name, cells)
        for kind, t, arm in cells:
            cell, where = self.cell(kind, t, arm), (name, kind, t, arm)
            events, conditions = cell["events"], cell["conditions"]
            assert cell["calls"] == (KEYS if kind == "key" else made), where
            assert sum(cell["ends"].values()) == cell["calls"], where
            assert cell["ends"].get("witness", 0) == cell["witnesses"], where
            assert cell["witnesses"] + cell["at_passes"] + cell["by_f9"] + cell["other"] == cell["calls"], where
            assert sum(calls for _, calls in cell["spread"]) == cell["calls"], where
            assert cell["passes"] == sum(events[end] for end in PASS_ENDS) + sum(conditions.values()), where
            # A call that ends at the cap `passes` leaves at most one
            # generator with no end of its own, the one whose next
            # multiplier the cap stopped; and none, when the call's last
            # pass ended its generator (the order at a set, to a cap of
            # 4,096: 4,096 generators, 4,096 drops at step 2).
            ended = sum(events[end] for end in GENERATOR_ENDS) + conditions["generator_norm"] + cell["witnesses"]
            assert ended <= cell["generators"] <= ended + cell["at_passes"], where
            assert cell["witnesses"] == sum(events[end] for end in ACCEPTS), where
            assert cell["halved"] == events["one_accept"] + events["i_accept"], where
            assert tuple(conditions) == CONDITIONS, where
            for on, condition in zip(SWITCHED[arm], CONDITIONS, strict=True):
                assert on or conditions[condition] == 0, where
            assert (arm == "plain") == (not cell["against"]) == (not cell["returned"]), where
            plain = self.cell(kind, t, "plain")
            against = cell["against"] or [0, cell["calls"], 0]
            returned = cell["returned"] or [cell["witnesses"], 0, 0, 0, cell["calls"] - cell["witnesses"]]
            same, another, lost, gained, neither = returned
            assert sum(against) == sum(returned) == cell["calls"], where
            assert same + another + gained == cell["witnesses"], where
            assert same + another + lost == plain["witnesses"], where
            split = cell["split"]
            assert tuple(split) == PARITIES, where
            whole = dict(zip(SPLIT, (cell["calls"], cell["witnesses"], cell["passes"], cell["generators"], cell["f5"],
                                     *against, *returned), strict=True))
            for column in SPLIT:
                assert sum(split[parity][column] for parity in PARITIES) == whole[column], (where, column)
            assert split["refused-by-f9"]["calls"] == cell["by_f9"], where
            assert kind == "key" or split["even"]["calls"] == THREE_C[name][1], where
            assert split["even"]["calls"] == plain["split"]["even"]["calls"], where
            # The third condition refuses on an even n alone: where n is
            # odd its arm with the second is the second's.
            if arm == "derived":
                assert split["odd"] == self.cell(kind, t, "sum")["split"]["odd"], where
            absent = len(self.rows("f10-no-witness", *where))
            assert absent == cell["calls"] - cell["witnesses"], where
        keys = self.rows("discard-key", name)
        assert len(keys) == DEEP_KEYS == self.number("discard-keys", name), name
        assert all(int(row[1]) == DEEP_DRAWS for row in keys), name
        assert self.number("discard-draws", name) == DEEP_KEYS * DEEP_DRAWS, name
        discards = [sum(int(count) for count in row[2:6]) for row in keys]
        assert sum(discards) == self.number("discard-pooled", name), name
        assert max(discards) == self.number("discard-largest-for-a-key", name), name
        ends = {label: int(count) for label, count in self.rows("discard-end", name)}
        refused = sum(int(row[2]) for row in keys)
        assert sum(ends.values()) + refused == DEEP_KEYS * DEEP_DRAWS, name
        assert ends.get("witness", 0) + sum(discards) == DEEP_KEYS * DEEP_DRAWS, name


def number(value):
    return f"{value:,}"


def table(header, alignment, rows):
    print("| " + " | ".join(header) + " |")
    print("| " + " | ".join("---" if side == "l" else "---:" for side in alignment) + " |")
    for row in rows:
        print("| " + " | ".join(str(cell) for cell in row) + " |")
    print()


def print_tables(runs):
    print("# Stage 3 part 3d: the tables of the measurements\n")
    print("Printed by `scripts/stage3d_tables.py` from the five files beside this one; its `--check`, which CI runs, "
          "holds this file to that output. The README here says what the files are, and "
          "`docs/SIGNER_SPEC.md` 3.10 what the figures say.\n")
    print("## Inputs\n")
    table(("Set", "Keys", "Candidates F8 drew", "Intersections", "Refused", "Least norm even"), "lrrrrr",
          [(f"`{run.name}`", KEYS, number(run.number("f8-candidates-total", run.name)),
            number(run.number("signing-intersections", run.name)),
            run.number("signing-intersection-refused", run.name),
            number(run.number("f9-even", run.name, "signing"))) for run in runs])

    print("## 3.10's row, as 3.6 has it\n")
    rows = []
    for run in runs:
        for kind, t, arm in run.cells():
            if arm != "plain":
                continue
            cell = run.cell(kind, t, arm)
            events = cell["events"]
            rows.append((f"`{run.name}`", kind, t, number(cell["calls"]), number(cell["witnesses"]), cell["at_passes"],
                         cell["by_f9"] + cell["other"], f"{cell['passes'] / cell['calls']:,.1f}",
                         number(cell["passes_most"]), f"{cell['generators'] / cell['calls']:,.2f}",
                         number(cell["generators_most"]), f"{cell['halved'] / cell['calls']:.3f}",
                         number(events["step2_drop"]), number(events["m_nonpositive"]),
                         number(events["generator_cap"])))
    table(("Set", "Input", "`t`", "Calls", "Witnesses", "At `passes`", "Other ends", "Passes a call, mean", "most",
           "Generators a call, mean", "most", "`b = 1`", "Step 2 drops", "`m ≤ 0`", "Generator caps"),
          "llrrrrrrrrrrrrr", rows)

    print("## Where the passes went, as 3.6 has it, both input kinds and both exponents pooled, in parts of a thousand\n")
    names = ("skipped", "generator_nonunit", "M_nonpositive", "M_wrong_residue_for_0", "M_wrong_residue_for_1",
             "M_wrong_residue_for_2", "F5_none") + STEP_SEVEN
    rows = []
    for run in runs:
        total, sums = 0, defaultdict(int)
        for kind, t, arm in run.cells():
            if arm == "plain":
                cell = run.cell(kind, t, arm)
                total += cell["passes"]
                for name in names:
                    sums[name] += cell["events"][name]
        rows.append((f"`{run.name}`", number(total)) + tuple(f"{1000 * sums[name] / total:.1f}" for name in names))
    table(("Set", "Passes") + tuple(f"`{name}`" for name in names), "lr" + "r" * len(names), rows)

    print("## Step 5's refusal of `M ≤ 0`, as 3.6 has it, against `f·2^(e − t)`, both input kinds pooled\n")
    rows = []
    for run in runs:
        for t in (E[run.name], E[run.name] - 2):
            cells = [run.cell(kind, t, "plain") for kind in ("key", "signing")]
            calls, passes = (sum(cell[name] for cell in cells) for name in ("calls", "passes"))
            refused = sum(cell["events"]["M_nonpositive"] for cell in cells)
            reached = refused + sum(cell["events"][name] for cell in cells
                                    for name in ("M_wrong_residue_for_0", "M_wrong_residue_for_1",
                                                 "M_wrong_residue_for_2")) + sum(cell["f5"] for cell in cells)
            # The largest call at an exponent is over the arms' calls and,
            # at `t = e`, the draws of the key-by-key run as well.
            most = max([cell["passes_most"] for cell in cells]
                       + [int(row[7]) for row in run.rows("discard-key", run.name) if t == E[run.name]])
            rows.append((COFACTOR[run.name] << (E[run.name] - t), f"`{run.name}`", t, COFACTOR[run.name],
                         number(reached), number(refused), f"{refused / reached:.4f}", f"{passes / calls:,.1f}",
                         f"{(passes / calls) * (1 - refused / reached) / E[run.name]:.2f}", number(most),
                         f"{run.number('cap-passes', run.name) / most:.1f}"))
    rows.sort(key=lambda row: row[0])
    table(("`f·2^(e − t)`", "Set", "`t`", "`f`", "Passes that reached step 5", "`M ≤ 0`", "Share",
           "Passes a call, mean", "That mean, times the share not refused, over `e`", "Most passes of a call",
           "The cap `passes` over it"), "rlrrrrrrrrr", rows)

    print("## Passes a call by the parity of `n`, as 3.6 has it\n")
    rows = []
    for run in runs:
        for kind, t, arm in run.cells():
            if arm == "plain":
                even, odd = (run.cell(kind, t, arm)["split"][parity] for parity in ("even", "odd"))
                means = [part["passes"] / part["calls"] for part in (even, odd)]
                rows.append((f"`{run.name}`", kind, t, number(even["calls"]), f"{means[0]:,.1f}",
                             number(odd["calls"]), f"{means[1]:,.1f}", f"{means[0] / means[1]:.2f}"))
    table(("Set", "Input", "`t`", "Calls, `n` even", "Passes a call, mean", "Calls, `n` odd", "Passes a call, mean",
           "Even over odd"), "llrrrrrr", rows)

    print("## The spread of passes a call, as 3.6 has it: calls by the power of two below their count\n")
    rows = []
    for run in runs:
        for kind, t, arm in run.cells():
            if arm == "plain":
                spread = dict(run.cell(kind, t, arm)["spread"])
                rows.append((f"`{run.name}`", kind, t) + tuple(spread.get(power, "") for power in range(19)))
    table(("Set", "Input", "`t`") + tuple(f"2^{power}" for power in range(19)), "llr" + "r" * 19, rows)

    print("## The paired run\n")
    rows = []
    for run in runs:
        for kind, t, arm in run.cells():
            cell, plain = run.cell(kind, t, arm), run.cell(kind, t, "plain")
            rows.append((f"`{run.name}`", kind, t, arm, number(cell["calls"]), number(cell["witnesses"]),
                         number(cell["passes"]), f"{cell['passes'] / plain['passes']:.3f}",
                         number(cell["generators"]), f"{cell['generators'] / plain['generators']:.3f}",
                         number(cell["f5"]), f"{cell['f5'] / plain['f5']:.3f}",
                         number(cell["conditions"]["generator_norm"]), number(cell["conditions"]["M_zero_mod_8"]),
                         number(cell["conditions"]["M_four_mod_8_n_even"]),
                         f"{cell['halved'] / cell['calls']:.3f}")
                        + tuple(map(number, cell["against"])) + ("",) * (3 - len(cell["against"]))
                        + tuple(map(number, cell["returned"])) + ("",) * (5 - len(cell["returned"])))
    table(("Set", "Input", "`t`", "Arm", "Calls", "Witnesses", "Passes", "to plain", "Generators", "to plain",
           "F5 calls", "to plain", "Refused by the generator's norm", "Refused by `M ≡ 0 (8)`",
           "Refused by `M ≡ 4 (8)`, `n` even", "`b = 1`", "Fewer passes than plain", "The same", "More",
           "Plain's witness", "Another witness", "None, plain has one", "One, plain has none", "Neither has one"),
          "llrlrrrrrrrrrrrrrrrrrrrr", rows)

    print("## The paired run, each arm's least and greatest over its cells at the five sets\n")
    rows = []
    for arm in ARMS[1:]:
        for parity in (None, "even", "odd"):
            if parity and arm not in ("sum", "derived"):
                continue
            ratios, lost, gained, cells = defaultdict(list), 0, 0, 0
            for run in runs:
                for kind, t, other in run.cells():
                    if other != arm:
                        continue
                    cell, plain = run.cell(kind, t, arm), run.cell(kind, t, "plain")
                    if parity:
                        part, whole = cell["split"][parity], plain["split"][parity]
                        another, missing, found = part["another"], part["lost"], part["gained"]
                    else:
                        part, whole = cell, plain
                        _, another, missing, found, _ = cell["returned"]
                    cells += 1
                    for column in ("passes", "generators", "f5"):
                        ratios[column].append(part[column] / whole[column])
                    ratios[kind].append(another / part["calls"])
                    lost, gained = lost + missing, gained + found
            spans = [f"{min(ratios[column]):.3f} to {max(ratios[column]):.3f}"
                     for column in ("passes", "generators", "f5", "key", "signing")]
            rows.append((arm, parity or "all", cells, *spans, lost, gained))
    table(("Arm", "`n`", "Cells", "Passes to plain", "Generators to plain", "F5 calls to plain",
           "Another witness, share of key calls", "of signing calls", "None, plain has one",
           "One, plain has none"), "llrlllllrr", rows)

    print("## The refusals on the sum, by the parity of `n`\n")
    rows = []
    for run in runs:
        for kind, t, arm in run.cells():
            if arm not in ("plain", "sum", "derived"):
                continue
            cell, plain = run.cell(kind, t, arm), run.cell(kind, t, "plain")
            for parity in ("even", "odd"):
                part, whole = cell["split"][parity], plain["split"][parity]
                rows.append((f"`{run.name}`", kind, t, arm, parity, number(part["calls"]), number(part["witnesses"]),
                             number(part["passes"]), f"{part['passes'] / whole['passes']:.3f}",
                             number(part["generators"]), f"{part['generators'] / whole['generators']:.3f}",
                             number(part["f5"]), f"{part['f5'] / whole['f5']:.3f}",
                             *(number(part[column]) for column in ("fewer", "equal", "more", "same", "another",
                                                                   "lost", "gained"))))
    table(("Set", "Input", "`t`", "Arm", "`n`", "Calls", "Witnesses", "Passes", "to plain", "Generators", "to plain",
           "F5 calls", "to plain", "Fewer passes than plain", "The same", "More", "Plain's witness",
           "Another witness", "None, plain has one", "One, plain has none"), "llrllrrrrrrrrrrrrrrr", rows)

    print("## The discard of a signing draw, key by key, at `t = e`\n")
    rows = []
    for run in runs:
        keys = run.rows("discard-key", run.name)
        kinds = [sum(int(row[index]) for row in keys) for index in (2, 3, 4, 5)]
        means = sorted(int(row[6]) / DEEP_DRAWS for row in keys)
        mean = sum(means) / len(means)
        spread = (sum((value - mean) ** 2 for value in means) / (len(means) - 1)) ** 0.5
        pooled = run.number("discard-pooled", run.name)
        rows.append((f"`{run.name}`", len(keys), DEEP_DRAWS, number(DEEP_KEYS * DEEP_DRAWS), *kinds, pooled,
                     run.number("discard-largest-for-a-key", run.name), f"{pooled / len(keys):.3f}",
                     f"{means[0]:,.0f} to {means[-1]:,.0f}", f"{mean:,.0f}", f"{spread:,.0f}",
                     number(max(int(row[7]) for row in keys))))
    table(("Set", "Keys", "Draws a key", "Draws", "Intersection refused", "F9", "F10 at `passes`", "Other",
           "Pooled", "Most for a key", "Mean over keys", "A key's mean passes a call, least to most",
           "The mean of those", "Their standard deviation", "Most passes of a call"), "lrrrrrrrrrrlrrr", rows)

    print("## Calls that returned no witness\n")
    absent = []
    for run in runs:
        absent += ["\t".join(row) for row in run.facts.get("f10-no-witness", [])]
        absent += [f"{run.name}\tdiscard\t{label}\t{count}" for label, count in run.rows("discard-end", run.name)
                   if label != "witness"]
    print("\n".join(f"    {line}" for line in absent) if absent else "None, in any arm or in the run key by key.")


def main():
    arguments = sys.argv[1:]
    if arguments not in ([], ["--check"]):
        print("usage: stage3d_tables.py [--check]", file=sys.stderr)
        return 2
    runs = [Run(name) for name in E]
    for run in runs:
        run.hold()
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        print_tables(runs)
    if not arguments:
        sys.stdout.write(printed.getvalue())
        return 0
    if TABLES.read_text() != printed.getvalue():
        print(f"{TABLES.relative_to(ROOT)} is not what this script prints from the files beside it; write it again "
              "with: python3 -B -S scripts/stage3d_tables.py > docs/benchmarks/stage3d/TABLES.md", file=sys.stderr)
        return 1
    calls = sum(run.cell(*cell)["calls"] for run in runs for cell in run.cells())
    print(f"part 3d's measurements: {len(runs)} sets, {calls:,} calls of F10 in the arms and "
          f"{len(runs) * DEEP_KEYS * DEEP_DRAWS:,} signing draws key by key; the identities of the counts hold, "
          "and the committed tables are the ones printed from them")
    return 0


if __name__ == "__main__":
    sys.exit(main())
