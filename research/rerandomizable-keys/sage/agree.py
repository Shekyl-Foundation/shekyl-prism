# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The Sage side of the agreement run, and the files the Rust walk is compared against.

    sage -python agree.py keys                 write ../vectors/keys.tsv
    sage -python agree.py refusals             write ../vectors/refusals.tsv
    sage -python agree.py walks N OUT [workers]  N tweaks a key at the five sets, into OUT/<set>.tsv
    sage -python agree.py checks [workers]     the five-set tests that need full points

`walks 6 ../vectors` writes the committed `walk_vectors` files; a larger
`N` with another directory is the `walk_agrees` run. The tweaks of the
first are the first tweaks of the second.

Every file is tab-separated with `#` comment lines. A field element is
the hex of its canonical encoding (`../SPEC.md`, notation): real
component first, each little-endian. A scalar is a hex integer.
"""
import hashlib
import sys
from collections import Counter
from pathlib import Path

from sage.all import ZZ

import shards
import walk as w

HERE = Path(__file__).resolve().parent
SCRIPT = Path(__file__).resolve()
VECTORS = HERE.parent / "vectors"
COMMITTED = w.ROOT / "prism-vectors" / "data" / "verify"
KEYS_A_SET = 4
LEVEL_SET = {"NIST-I": "p248", "NIST-III": "p376", "NIST-V": "p500"}
WALK_COLUMNS = ("set", "key", "tweak", "stream") + w.Trace.FIELDS
FIXED_WALK_STEPS = 512


def tweak_for(set_name, key_index, counter):
    """The test tweaks: SHAKE256 of a label, the set, the key's index and a counter."""
    label = f"shekyl-prism-rerand-test-tweak/{set_name}/{key_index}/{counter}".encode()
    return hashlib.shake_256(label).digest(32)


# --- keys -----------------------------------------------------------------------


def committed_keys():
    """The distinct keys of the committed vectors, by set, in file-name order."""
    found = {name: [] for name in LEVEL_SET.values()}
    paths = sorted(COMMITTED.glob("s5_lvl*.txt")) + sorted((COMMITTED / "accept").glob("*.txt"))
    for path in paths:
        rows = {}
        for line in path.read_text().splitlines():
            if " " in line:
                field, value = line.split(" ", 1)
                rows[field] = value
        set_name = LEVEL_SET[rows["level"]]
        key = rows["A"]
        if key not in [k for k, _ in found[set_name]]:
            found[set_name].append((key, path.name))
    return found


def fixed_walk_key(par, index):
    """A test key at a set without a signer: `FIXED_WALK_STEPS` steps of
    degree 2 from `A = 6`, chosen by the bits of a public hash, then the
    least model. The walk is public, so the curve's endomorphism ring is
    known: these keys are test inputs and nothing else."""
    label = f"shekyl-prism-rerand-test-key/{par.name}/{index}".encode()
    bits = int.from_bytes(hashlib.shake_256(label).digest(FIXED_WALK_STEPS // 8), "little")
    A = par.Fp2(6)
    for step in range(FIXED_WALK_STEPS):
        disc = w.fast_sqrt(A * A - 4)
        roots = [(-A + disc) / 2, (-A - disc) / 2]
        lesser, greater = (roots if w.ext_less(roots[0], roots[1]) else roots[::-1])
        alpha = greater if (bits >> step) & 1 else lesser
        A = 2 * (1 - 2 * alpha * alpha)
    return w.least(w.montgomery_coefficients(A))


def test_keys():
    """`KEYS_A_SET` keys a set: `(set, source, key bytes)`."""
    rows = []
    committed = committed_keys()
    for set_name in w.SETS:
        par = w.params(set_name)
        chosen = []
        if set_name in committed:
            for key_hex, source in committed[set_name]:
                A = par.decode(bytes.fromhex(key_hex))
                least = w.least(w.montgomery_coefficients(A))
                raw = par.encode(least)
                try:
                    w.check_public(par, raw)
                except w.Refusal:
                    continue
                if raw not in [k for _, k in chosen]:
                    chosen.append((f"least model of the key of {source}", raw))
                if len(chosen) == KEYS_A_SET:
                    break
        else:
            index = 0
            while len(chosen) < KEYS_A_SET:
                raw = par.encode(fixed_walk_key(par, index))
                try:
                    w.check_public(par, raw)
                    chosen.append((f"fixed public walk {index} from A = 6; endomorphism ring known", raw))
                except w.Refusal:
                    pass
                index += 1
        rows.extend((set_name, source, raw) for source, raw in chosen)
    return rows


def write_keys():
    VECTORS.mkdir(exist_ok=True)
    lines = [
        "# Test keys for the rerandomizable-keys walk. Written by sage/agree.py keys.",
        "# TEST INPUTS ONLY. The keys at p324 and p664 are reached by a public walk",
        "# from a known curve, so their endomorphism rings are known to everyone.",
        "# set\tkey\tsource",
    ]
    for set_name, source, raw in test_keys():
        lines.append(f"{set_name}\t{raw.hex()}\t{source}")
    (VECTORS / "keys.tsv").write_text("\n".join(lines) + "\n")
    print(f"wrote {len(lines) - 4} keys")


def read_keys():
    keys = {name: [] for name in w.SETS}
    for line in (VECTORS / "keys.tsv").read_text().splitlines():
        if line.startswith("#") or not line:
            continue
        set_name, key_hex, _ = line.split("\t")
        keys[set_name].append(bytes.fromhex(key_hex))
    return keys


# --- walks ------------------------------------------------------------------------

_PARAMS = {}
_CHECKED = {}


def checked(set_name, raw):
    if set_name not in _PARAMS:
        _PARAMS[set_name] = w.params(set_name)
    if (set_name, raw) not in _CHECKED:
        _CHECKED[(set_name, raw)] = w.check_public(_PARAMS[set_name], raw)
    return _CHECKED[(set_name, raw)]


def cell(par, value):
    if value is None:
        return "-"
    if isinstance(value, bytes):
        return value.hex()
    if value.parent() is par.Fp2:
        return par.encode(value).hex()
    return format(int(value), "x")


def one_walk(task):
    """One walk: its line, and what the tests of full points saw."""
    set_name, raw, tweak, sample = task
    key = checked(set_name, raw)
    par = key.par
    trace = w.Trace()
    stream = w.stream_bytes(par, raw, tweak)
    refusal = "-"
    try:
        derived = w.rerandomize_checked(key, tweak, trace)
        assert derived == par.encode(trace.derived)
    except w.Refusal as error:
        refusal = f"{error.row}:{error.name}"
    cells = [set_name, raw.hex(), tweak.hex(), stream.hex()]
    cells += [cell(par, getattr(trace, field)) for field in w.Trace.FIELDS]
    cells.append(refusal)
    seen = {
        "set": set_name,
        "refusal": refusal,
        "d": None if trace.d is None else int(trace.d),
        "n": None if trace.n is None else int(trace.n),
        "codomain_zero_is_dual": trace.codomain_zero_is_dual,
        "second_point": bool(trace.p2_order_ok and trace.p2_top_not_zero),
        "never_backtracks": None,
        "generic": None,
    }
    if trace.K2 is not None:
        summit = w.top(trace.Q2, par.e)
        seen["never_backtracks"] = bool(
            w.is_zero_zero(summit) and trace.k2_top != summit and not trace.k2_top.is_zero()
            and trace.k2_top[1] == 0
        )
    if sample and trace.derived is not None:
        # Sage's own isogenies, at both hops, by j-invariant.
        first = key.E.isogeny(trace.K1, algorithm="factored")
        second = trace.E1.isogeny(trace.K2, algorithm="factored")
        seen["generic"] = bool(
            first.codomain().j_invariant() == w.j_invariant(trace.A1)
            and second.codomain().j_invariant() == w.j_invariant(trace.derived)
            and second.codomain().j_invariant() == trace.jE
        )
    return "\t".join(cells), seen


def walk_tasks(set_name, count):
    tasks = []
    for key_index, raw in enumerate(read_keys()[set_name]):
        for counter in range(count):
            # Sage's generic isogeny on the first three walks of each key.
            tasks.append((set_name, raw, tweak_for(set_name, key_index, counter), counter < 3))
    return tasks


def write_walks(count, out_dir, workers):
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    keys = read_keys()
    for set_name in w.SETS:
        tasks = walk_tasks(set_name, count)
        results = shards.run_parent(SCRIPT, ["walks", set_name, count], len(tasks), workers)
        header = [
            f"# Walks of the Sage reference at {set_name}. Written by sage/agree.py walks {count}.",
            "# " + "\t".join(WALK_COLUMNS + ("refusal",)),
        ]
        (out_dir / f"{set_name}.tsv").write_text("\n".join(header + [line for line, _ in results]) + "\n")
        seen = [s for _, s in results]
        d_counts = Counter(s["d"] for s in seen)
        n_counts = Counter(s["n"] for s in seen)
        refusals = Counter(s["refusal"] for s in seen if s["refusal"] != "-")
        bad = Counter()
        for s in seen:
            for flag in ("codomain_zero_is_dual", "second_point", "never_backtracks"):
                if s[flag] is not True:
                    bad[flag] += 1
            if s["generic"] is False:
                bad["generic"] += 1
        generic = sum(1 for s in seen if s["generic"] is True)
        print(f"WALKS {set_name}: {len(seen)} walks on {len(keys[set_name])} keys; "
              f"d {dict(sorted(d_counts.items()))}; n {dict(sorted(n_counts.items()))}; "
              f"refusals {dict(refusals)}; failed checks {dict(bad)}; "
              f"hop2_never_backtracks and second_point hold on {len(seen) - bad['never_backtracks']}"
              f" and {len(seen) - bad['second_point']}; Sage's generic isogeny agrees on {generic} sampled",
              flush=True)
        if bad or set(d_counts) != {0, 1, 2}:
            raise SystemExit(f"{set_name}: a check failed or a direction is missing")


# --- refusals -----------------------------------------------------------------------


def ordinary_coefficient(par):
    """A coefficient of an ordinary curve that passes rows 1 to 5, if one is
    found among small integers plus `i`; and one that fails row 5."""
    from sage.all import EllipticCurve
    passing, failing = None, None
    for a in range(2, 4000):
        A = par.Fp2([a, 1])
        if A * A == 4 or w.excluded_class(A):
            continue
        if w.montgomery(A).is_supersingular():
            continue
        if not (A * A - 4).is_square():
            if failing is None:
                failing = A
            continue
        least = w.least(w.montgomery_coefficients(A))
        if passing is None and not w.montgomery(least).is_supersingular():
            passing = least
        if passing is not None and failing is not None:
            break
    return passing, failing


def refusal_cases():
    keys = read_keys()
    cases = []
    for set_name in w.SETS:
        par = w.params(set_name)
        good_tweak = tweak_for(set_name, 0, 0)
        good = keys[set_name][0]
        p = int(par.p)
        width = par.fp_len

        def enc(re, im):
            return int(re).to_bytes(width, "little") + int(im).to_bytes(width, "little")

        def add(name, key, tweak=good_tweak):
            cases.append((set_name, name, key, tweak))

        # refuses_lengths
        add("refuses_lengths/key_short", good[:-1])
        add("refuses_lengths/key_long", good + b"\x00")
        add("refuses_lengths/key_empty", b"")
        add("refuses_lengths/tweak_31", good, good_tweak[:-1])
        add("refuses_lengths/tweak_33", good, good_tweak + b"\x00")
        add("refuses_lengths/tweak_empty", good, b"")
        # Canonical
        add("refuses_canonical/re_is_p", enc(p, 1))
        add("refuses_canonical/im_is_p", enc(1, p))
        if 8 * width > par.p.nbits():
            add("refuses_canonical/top_bit", good[: width - 1] + bytes([good[width - 1] | 0x80]) + good[width:])
        # refuses_excluded
        add("refuses_excluded/origin", enc(0, 0))
        add("refuses_excluded/singular_plus", enc(2, 0))
        add("refuses_excluded/singular_minus", enc(p - 2, 0))
        root3 = w.fast_sqrt(par.Fp2(3))
        add("refuses_excluded/j0_a", par.encode(root3))
        add("refuses_excluded/j0_b", par.encode(-root3))
        root92 = w.fast_sqrt(par.Fp2(9) / 2)
        add("refuses_excluded/j1728_a", par.encode(root92))
        add("refuses_excluded/j1728_b", par.encode(-root92))
        # refuses_non_least: the five other models of every test key
        for key_index, raw in enumerate(keys[set_name]):
            A = par.decode(raw)
            others = [c for c in w.montgomery_coefficients(A) if c != A]
            assert len(others) == 5
            for model_index, other in enumerate(others):
                add(f"refuses_non_least/key{key_index}_model{model_index}", par.encode(other))
        # refuses_non_supersingular
        passing, failing = ordinary_coefficient(par)
        if passing is not None:
            add("refuses_non_supersingular/least_model", par.encode(passing))
        if failing is not None:
            add("refuses_non_supersingular/disc_not_square", par.encode(failing))
        # refusal_order: two faults at once
        add("refusal_order/length_and_canonical", enc(p, p)[:-1])
        add("refusal_order/length_key_and_tweak", good[:-1], good_tweak[:-1])
        add("refusal_order/canonical_and_tweak", enc(p, 1), good_tweak[:-1])
        add("refusal_order/origin_and_tweak", enc(0, 0), good_tweak[:-1])
        add("refusal_order/singular_and_tweak", enc(2, 0), good_tweak[:-1])
        add("refusal_order/model_and_tweak", par.encode(root3), good_tweak[:-1])
        if passing is not None:
            add("refusal_order/basis_and_tweak", par.encode(passing), good_tweak[:-1])
        add("refusal_order/canonical_and_origin", enc(0, p))
        add("refusal_order/canonical_and_singular", enc(2, p))
        others = [c for c in w.montgomery_coefficients(par.decode(good)) if c != par.decode(good)]
        add("refusal_order/model_and_tweak_non_least", par.encode(others[0]), good_tweak + b"\x00")
        # A key that passes, as the control.
        add("control/accepted", good)
    return cases


def write_refusals():
    lines = [
        "# Refusals of check_public and rerandomize_public, from the Sage reference.",
        "# Written by sage/agree.py refusals. `check` is check_public's verdict on the key,",
        "# `rerandomize` is rerandomize_public's on the key and the tweak: `-` is no refusal,",
        "# otherwise the row of SPEC.md B.1 and its name.",
        "# set\tcase\tkey\ttweak\tcheck\trerandomize",
    ]
    tally = Counter()
    for set_name, name, key, tweak in refusal_cases():
        par = w.params(set_name) if set_name not in _PARAMS else _PARAMS[set_name]
        _PARAMS[set_name] = par
        try:
            w.check_public(par, key)
            check = "-"
        except w.Refusal as error:
            check = f"{error.row}:{error.name}"
        try:
            w.rerandomize_public(par, key, tweak)
            rerandomize = "-"
        except w.Refusal as error:
            rerandomize = f"{error.row}:{error.name}"
        tally[(name.split("/")[0], check, rerandomize)] += 1
        lines.append("\t".join([set_name, name, key.hex() or "-", tweak.hex() or "-", check, rerandomize]))
    (VECTORS / "refusals.tsv").write_text("\n".join(lines) + "\n")
    for (group, check, rerandomize), count in sorted(tally.items()):
        print(f"REFUSALS {group}: check {check}, rerandomize {rerandomize}: {count}")


# --- the five-set checks on full points ---------------------------------------------


def check_committed(task):
    set_name, key_hex = task
    par = w.params(set_name) if set_name not in _PARAMS else _PARAMS[set_name]
    _PARAMS[set_name] = par
    A = par.decode(bytes.fromhex(key_hex))
    out = []
    for label, coefficient in (("given", A), ("least", w.least(w.montgomery_coefficients(A)))):
        E, P, Q, R, index, square = w.basis_row(par, coefficient)
        ok = (
            w.is_zero_zero(w.top(P - R, par.e)) and w.is_zero_zero(w.top(P + R, par.e))
            and not w.is_zero_zero(w.top(P, par.e)) and not w.is_zero_zero(w.top(R, par.e))
        )
        out.append((label, ok, bool(square)))
    return set_name, out


def check_pinned(task):
    import toy
    set_name, raw, tweak = task
    key = checked(set_name, raw)
    k1, d, k2 = w.stream_fields(key.par, w.stream_bytes(key.par, raw, tweak))
    ok, detail = toy.model_is_pinned(key, d, k1)
    return set_name, int(d), ok, detail


def committed_tasks():
    return [(set_name, key) for set_name, rows in committed_keys().items() for key, _ in rows]


def pinned_tasks():
    keys = read_keys()
    tasks = []
    for set_name in w.SETS:
        for key_index, raw in enumerate(keys[set_name]):
            for counter in range(6):
                tasks.append((set_name, raw, tweak_for(set_name, key_index, counter)))
    return tasks


def run_checks(workers):
    tasks = committed_tasks()
    results = shards.run_parent(SCRIPT, ["committed"], len(tasks), workers)
    total, squares = 0, 0
    for set_name, out in results:
        for label, ok, square in out:
            if not ok:
                raise SystemExit(f"q_is_above_zero fails at {set_name} ({label} model)")
        total += 1
        squares += out[0][2]
    print(f"CHECKS q_is_above_zero: both candidates above (0,0), P and R not, on {total} committed keys "
          f"as given ({squares} with A a square) and on their least models")
    keys = read_keys()
    tasks = pinned_tasks()
    results = shards.run_parent(SCRIPT, ["pinned"], len(tasks), workers)
    by_set = Counter()
    for set_name, d, ok, detail in results:
        if not ok:
            raise SystemExit(f"model_is_pinned fails at {set_name}: {detail}")
        by_set[(set_name, d)] += 1
    print(f"CHECKS model_is_pinned: one (A1, x(Q2)) from the six models on {len(results)} first hops: "
          f"{dict(sorted(by_set.items()))}")
    for set_name in w.SETS:
        par = w.params(set_name)
        for raw in keys[set_name]:
            key = checked(set_name, raw)
            for label, point in (("P-R", key.P - key.R), ("P+R", key.P + key.R)):
                assert w.is_zero_zero(w.top(point, par.e)), f"{set_name}: {label}"
            for point in (key.P, key.R):
                assert not w.is_zero_zero(w.top(point, par.e))
    print("CHECKS q_is_above_zero: holds on the 20 test keys")
    # walk_refusals_by_construction, at the step.
    for set_name in w.SETS:
        par = w.params(set_name)
        root3 = w.fast_sqrt(par.Fp2(3))
        root92 = w.fast_sqrt(par.Fp2(9) / 2)
        for value in (par.Fp2(0), root3, -root3, root92, -root92):
            assert w.excluded_class(value)
        for raw in keys[set_name]:
            assert not w.excluded_class(par.decode(raw))
            assert w.second_point(par, par.decode(raw), bound=0) is None
    # P7: zero is a square. With A1 = -(u^2 + 1)/u the first candidate is the
    # abscissa of a point of order 2, its test value is zero, and the search
    # passes over it.
    for set_name in w.SETS:
        par = w.params(set_name)
        A1 = -(par.u * par.u + 1) / par.u
        assert par.u * par.u + A1 * par.u + 1 == 0
        assert par.Fp2(0).is_square()
        assert w.second_point(par, A1, bound=1) is None
        found = w.second_point(par, A1)
        assert found is not None and found[0] > 1
    print("CHECKS zero_is_a_square: with A1 = -(u^2 + 1)/u the first candidate's test value is zero "
          "and the second-point search passes over it, at the five sets")
    print("CHECKS walk_refusals_by_construction: the class test holds on A = 0, A^2 = 3 and 2 A^2 = 9 "
          "and on no test key; the second-point search with a bound of zero finds nothing. "
          "No key or tweak that reaches Intermediate, SecondPoint, Endpoint or the walk's Basis is known.")


def child(shard, workers, kind, *rest):
    if kind == "walks":
        shards.run_child(walk_tasks(rest[0], int(rest[1])), one_walk, shard, workers)
    elif kind == "committed":
        shards.run_child(committed_tasks(), check_committed, shard, workers)
    elif kind == "pinned":
        shards.run_child(pinned_tasks(), check_pinned, shard, workers)
    else:
        raise SystemExit("unknown child kind")


def main():
    command = sys.argv[1]
    if command == "--child":
        child(int(sys.argv[2]), int(sys.argv[3]), *sys.argv[4:])
        return
    if command == "keys":
        write_keys()
    elif command == "refusals":
        write_refusals()
    elif command == "walks":
        workers = int(sys.argv[4]) if len(sys.argv) > 4 else 1
        write_walks(int(sys.argv[2]), sys.argv[3], workers)
    elif command == "checks":
        run_checks(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
    else:
        raise SystemExit("unknown command")


if __name__ == "__main__":
    main()
