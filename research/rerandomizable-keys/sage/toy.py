# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The toy-prime tests of `../SPEC.md` section G, on the Sage reference.

`hop1_covers_once`, `hop2_covers_once`, `hop2_never_backtracks`,
`walk_uniform_toy`, with `model_is_pinned`, `second_point` and
`q_is_above_zero` at the same primes, and two checks of the reference's
own isogeny against Sage's.

`walk_uniform_toy` takes its expected counts from `expected_counts`
below, which shares nothing with the walk: it is a recurrence on
Montgomery coefficients. It has no point, no kernel, no basis and no
scalar, and it does not import `walk`'s arithmetic.

Run with `sage -python toy.py [workers]`. It prints one line a test and
a prime, and exits non-zero on the first failure.
"""
import json
import sys
from collections import Counter
from pathlib import Path

from sage.all import ZZ, GF

import shards
import walk as w

# (e, f): primes f * 2^e - 1 above 1000, so that the 128 candidates of
# B.6 are 128 distinct field elements and the graph has some hundreds of
# curves for the 6,144 to 98,304 walks to land on.
TOY = [(6, 17), (7, 9), (8, 5)]
KEYS_A_PRIME = 3


def fail(name, detail):
    print(f"FAIL {name}: {detail}", flush=True)
    raise SystemExit(1)


# --- the recurrence: coefficients only ----------------------------------------


def roots_of(A):
    """The two roots of `x^2 + A x + 1`."""
    disc = (A * A - 4).sqrt()
    return [(-A + disc) / 2, (-A - disc) / 2]


def forward(A):
    """From a model whose `(0,0)` is the dual's kernel: the two steps that
    do not go back. The 2-isogeny with kernel `(alpha, 0)` has codomain
    coefficient `2 (1 - 2 alpha^2)`, and that model's `(0,0)` is again the
    dual's kernel."""
    return [2 * (1 - 2 * alpha * alpha) for alpha in roots_of(A)]


def first_steps(A):
    """The three steps from a key. Two are `forward`. The third has kernel
    `(0,0)`: in the model `(3 alpha + A)/lam` that puts `(alpha, 0)` at
    `(0,0)`, the old `(0,0)` is `(-alpha/lam, 0)`."""
    steps = forward(A)
    third = []
    for alpha in roots_of(A):
        lam2 = alpha * alpha - 1
        beta2 = alpha * alpha / lam2
        third.append(2 * (1 - 2 * beta2))
    if recurrence_j(third[0]) != recurrence_j(third[1]):
        raise AssertionError("the third step depends on the model it was taken from")
    return steps + [third[0]]


def recurrence_j(A):
    return 256 * (A * A - 3) ** 3 / (A * A - 4)


def recurrence_excluded(A):
    return A == 0 or A * A == 3 or 2 * A * A == 9


def lesser_sign(A):
    """The lesser of `A` and `-A` in the fp2 order, written out here."""
    def key(z):
        coeffs = list(z.polynomial()) + [0, 0]
        return (int(coeffs[0]), int(coeffs[1]))
    return A if key(A) < key(-A) else -A


def expected_counts(A, e):
    """For a key `A`: the multiset of intermediate coefficients over the
    `3 * 2^(e-1)` first hops (B.5's model: the lesser sign), and for each
    intermediate the multiset of endpoint j-invariants over its `2^e`
    second hops. Excluded classes are counted under the refusal's name,
    at steps `e` and `2e` only, as the walk refuses them."""
    states = Counter(first_steps(A))
    for _ in range(e - 1):
        nxt = Counter()
        for coefficient, count in states.items():
            for target in forward(coefficient):
                nxt[target] += count
        states = nxt
    intermediates = Counter()
    for coefficient, count in states.items():
        if recurrence_excluded(coefficient):
            intermediates["Intermediate"] += count
        else:
            intermediates[lesser_sign(coefficient)] += count
    endpoints = {}
    for coefficient in intermediates:
        if coefficient == "Intermediate":
            continue
        states = Counter([coefficient])
        for _ in range(e):
            nxt = Counter()
            for value, count in states.items():
                for target in forward(value):
                    nxt[target] += count
            states = nxt
        tally = Counter()
        for value, count in states.items():
            if recurrence_excluded(value):
                tally["Endpoint"] += count
            else:
                tally[recurrence_j(value)] += count
        endpoints[coefficient] = tally
    return intermediates, endpoints


# --- the walk's side --------------------------------------------------------------


def subgroup(point):
    """A cyclic subgroup, as the set of its points."""
    members = set()
    current = point
    while not current.is_zero():
        members.add((current[0], current[1]))
        current = current + point
    members.add("O")
    return frozenset(members)


def toy_keys(par, how_many):
    """Keys at a toy prime: least models of curves that pass `check_public`,
    found by the recurrence's own steps from `A = 6`."""
    seen, queue, keys = set(), [par.Fp2(6)], []
    while queue and len(keys) < how_many:
        A = queue.pop(0)
        j = recurrence_j(A)
        if j in seen:
            continue
        seen.add(j)
        queue.extend(forward(A))
        if recurrence_excluded(A):
            continue
        candidate = w.least(w.montgomery_coefficients(A))
        try:
            keys.append(w.check_public(par, par.encode(candidate)))
        except w.Refusal:
            continue
    if len(keys) < how_many:
        fail("toy_keys", f"{par.name}: only {len(keys)} keys")
    return keys


_KEY = None


def _first_hop(args):
    """All `2^e` second hops behind one first hop; one task of a child.

    It returns plain Python values only, for JSON. A field element is
    returned as the hex of its encoding.
    """
    d, k1 = args
    key = _KEY
    par = key.par
    out = {"d": int(d), "k1": int(k1), "results": Counter(), "n": None,
           "flags": Counter(), "A1": None, "second_hop_subgroups": None}
    subgroups = set()
    for k2 in range(2**par.e):
        trace = w.Trace()
        try:
            w.walk(key, ZZ(d), ZZ(k1), ZZ(k2), trace)
            out["results"]["j:" + par.encode(trace.jE).hex()] += 1
        except w.Refusal as refusal:
            trace = refusal.trace
            if refusal.row == 11:
                out["results"]["j:" + par.encode(trace.jE).hex()] += 1
                out["flags"]["Basis"] += 1
            else:
                out["results"][refusal.name] += 1
            if refusal.row == 8:
                out["A1"] = "Intermediate"
                continue
            if refusal.row == 9:
                out["A1"] = "SecondPoint:" + par.encode(trace.A1).hex()
                continue
        out["A1"] = par.encode(trace.A1).hex()
        out["n"] = int(trace.n)
        if not trace.codomain_zero_is_dual:
            out["flags"]["codomain_zero_is_not_dual"] += 1
        if not (trace.p2_order_ok and trace.p2_top_not_zero):
            out["flags"]["second_point_bad"] += 1
        # hop2_never_backtracks: the top of K2 is not the top of Q2, and
        # the top of Q2 is (0,0).
        if not w.is_zero_zero(w.top(trace.Q2, par.e)):
            out["flags"]["q2_not_above_zero"] += 1
        if trace.k2_top == w.top(trace.Q2, par.e) or trace.k2_top.is_zero():
            out["flags"]["backtracks"] += 1
        subgroups.add(subgroup(trace.K2))
    out["second_hop_subgroups"] = len(subgroups)
    return out


def dual_kernel_check(key, d, k1):
    """Independently of `C`: the image under hop 1 of a point of order 2
    outside the kernel is the dual's point of order 2. It must be `(0,0)`
    in B.5's model, and it must be the top of `psi1(C)`."""
    par = key.par
    K1, C = w.hop1_kernel(key, d, k1)
    kernel_top = w.top(K1, par.e)
    outside = None
    for candidate in (w.top(key.P, par.e), w.top(key.Q, par.e)):
        if candidate != kernel_top:
            outside = candidate
            break
    A1, images = w.isogeny(key.A, K1, par.e, [C, outside])
    A1p, Q2 = w.pin_intermediate(par, A1, images[0])
    image = images[1]
    # Carry `outside` through the same change of model as `C`.
    if A1p != A1:
        _, both = w.negate_model(A1, [images[1]])
        image = both[0]
    return w.is_zero_zero(image) and w.is_zero_zero(w.top(Q2, par.e))


def model_is_pinned(key, d, k1):
    """Hop 1 from each of the key's six models gives one `A1` and one `x(Q2)`."""
    par = key.par
    K1, C = w.hop1_kernel(key, d, k1)
    models = [(key.A, [K1, C])]
    models.append(w.negate_model(key.A, [K1, C]))
    for alpha in roots_of(key.A):
        moved = w.move_root_to_zero(key.A, alpha, [K1, C])
        models.append(moved)
        models.append(w.negate_model(moved[0], moved[1]))
    coefficients = {model[0] for model in models}
    if coefficients != set(w.montgomery_coefficients(key.A)) or len(coefficients) != 6:
        return False, "the six models are not the six coefficients"
    seen = set()
    for A, (kernel, complement) in models:
        A1, images = w.isogeny(A, kernel, par.e, [complement])
        A1, Q2 = w.pin_intermediate(par, A1, images[0])
        seen.add((A1, Q2[0]))
    return len(seen) == 1, f"{len(seen)} distinct (A1, x(Q2))"


def generic_isogeny_agrees(key, d, k1):
    """The reference's chain against Sage's own isogeny, by j-invariant."""
    par = key.par
    K1, C = w.hop1_kernel(key, d, k1)
    A1, _ = w.isogeny(key.A, K1, par.e, [C])
    generic = key.E.isogeny(K1, algorithm="factored")
    return generic.codomain().j_invariant() == w.j_invariant(A1)


def run_prime(e, f, workers):
    par = w.Params(e, f)
    summary = {"prime": par.name, "p": int(par.p), "e": int(e), "f": int(f), "keys": []}
    keys = toy_keys(par, KEYS_A_PRIME)
    for key in keys:
        name = f"{par.name} key {par.encode(key.A).hex()}"
        # q_is_above_zero
        for label, point in (("P-R", key.P - key.R), ("P+R", key.P + key.R)):
            if not w.is_zero_zero(w.top(point, par.e)):
                fail("q_is_above_zero", f"{name}: {label} is not above (0,0)")
        for label, point in (("P", key.P), ("R", key.R)):
            if w.is_zero_zero(w.top(point, par.e)):
                fail("q_is_above_zero", f"{name}: {label} is above (0,0)")

        # hop1_covers_once
        first_hops = [(d, k1) for d in range(3) for k1 in range(2 ** (e - 1))]
        hop1 = {subgroup(w.hop1_kernel(key, ZZ(d), ZZ(k1))[0]) for d, k1 in first_hops}
        if len(hop1) != 3 * 2 ** (e - 1) or len(first_hops) != 3 * 2 ** (e - 1):
            fail("hop1_covers_once", f"{name}: {len(hop1)} subgroups, want {3 * 2**(e-1)}")
        if any(len(group) != 2**e for group in hop1):
            fail("hop1_covers_once", f"{name}: a kernel has not order 2^e")

        # model_is_pinned, the dual's kernel, and Sage's generic isogeny, on a sample
        for d, k1 in [(0, 0), (1, 0), (2, 0), (0, 2 ** (e - 1) - 1), (1, 5), (2, 2 ** (e - 2) + 1)]:
            ok, detail = model_is_pinned(key, ZZ(d), ZZ(k1))
            if not ok:
                fail("model_is_pinned", f"{name} d={d} k1={k1}: {detail}")
        for d, k1 in first_hops:
            try:
                if not dual_kernel_check(key, ZZ(d), ZZ(k1)):
                    fail("hop2_never_backtracks", f"{name} d={d} k1={k1}: (0,0) is not the dual's kernel")
            except AssertionError as error:
                fail("hop2_never_backtracks", f"{name} d={d} k1={k1}: {error}")
            if not generic_isogeny_agrees(key, ZZ(d), ZZ(k1)):
                fail("chain_agrees_with_sage", f"{name} d={d} k1={k1}")

        # Every walk from this key.
        rows = shards.run_parent(Path(__file__).resolve(), [e, f, keys.index(key)],
                                 len(first_hops), workers)

        flags = Counter()
        for row in rows:
            flags.update(row["flags"])
        for flag in ("codomain_zero_is_not_dual", "second_point_bad", "q2_not_above_zero", "backtracks"):
            if flags[flag]:
                test = "second_point" if flag == "second_point_bad" else "hop2_never_backtracks"
                fail(test, f"{name}: {flag} on {flags[flag]} walks")
        for row in rows:
            refused_early = row["A1"] == "Intermediate" or row["A1"].startswith("SecondPoint:")
            if not refused_early and row["second_hop_subgroups"] != 2**e:
                if True:
                    fail("hop2_covers_once", f"{name} d={row['d']} k1={row['k1']}: "
                         f"{row['second_hop_subgroups']} subgroups, want {2**e}")

        # walk_uniform_toy
        want_intermediates, want_endpoints = expected_counts(key.A, e)
        # The walk's side arrives as hex; put the recurrence's in the same form.
        hexed = lambda value: value if isinstance(value, str) else par.encode(value).hex()
        want_intermediates = Counter({hexed(k): v for k, v in want_intermediates.items()})
        want_endpoints = {hexed(k): v for k, v in want_endpoints.items()}
        got_intermediates = Counter()
        second_point_refused = Counter()
        for row in rows:
            if row["A1"].startswith("SecondPoint:"):
                second_point_refused[row["A1"].split(":")[1]] += 1
                got_intermediates[row["A1"].split(":")[1]] += 1
            else:
                got_intermediates[row["A1"]] += 1
        if got_intermediates != want_intermediates:
            fail("walk_uniform_toy", f"{name}: the intermediate coefficients differ from the recurrence")
        want = Counter()
        for coefficient, count in want_intermediates.items():
            if coefficient == "Intermediate":
                want["Intermediate"] += count * 2**e
            elif second_point_refused[coefficient]:
                want["SecondPoint"] += count * 2**e
            else:
                for target, number in want_endpoints[coefficient].items():
                    key_name = target if target == "Endpoint" else "j:" + hexed(target)
                    want[key_name] += count * number
        got = Counter()
        for row in rows:
            got.update(row["results"])
        total = 3 * 2 ** (2 * e - 1)
        if sum(got.values()) != total or sum(want.values()) != total:
            fail("walk_uniform_toy", f"{name}: {sum(got.values())} walks and {sum(want.values())} expected, want {total}")
        if got != want:
            fail("walk_uniform_toy", f"{name}: the endpoint counts differ from the recurrence")
        n_hist = Counter(row["n"] for row in rows if row["n"] is not None)
        curves = len([k for k in got if k.startswith("j:")])
        summary["keys"].append({
            "key": par.encode(key.A).hex(),
            "walks": total,
            "first_hops": len(first_hops),
            "endpoint_curves": curves,
            "Intermediate": got["Intermediate"],
            "SecondPoint": got["SecondPoint"],
            "Endpoint": got["Endpoint"],
            "Basis": flags["Basis"],
            "n_by_first_hop": {str(k): v for k, v in sorted(n_hist.items())},
        })
        print(f"PASS {name}: q_is_above_zero, hop1_covers_once ({len(hop1)}), model_is_pinned (6), "
              f"chain_agrees_with_sage ({len(first_hops)}), hop2_never_backtracks, hop2_covers_once, "
              f"second_point, walk_uniform_toy ({total} walks, {curves} endpoint curves; refused: "
              f"Intermediate {got['Intermediate']}, SecondPoint {got['SecondPoint']}, "
              f"Endpoint {got['Endpoint']}, Basis {flags['Basis']})", flush=True)
    return summary


def child(shard, workers, e, f, key_index):
    """One child: this shard of the first hops of one key."""
    global _KEY
    par = w.Params(e, f)
    _KEY = toy_keys(par, KEYS_A_PRIME)[key_index]
    first_hops = [(d, k1) for d in range(3) for k1 in range(2 ** (e - 1))]
    shards.run_child(first_hops, _first_hop, shard, workers)


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "--child":
        child(*[int(a) for a in sys.argv[2:7]])
        return
    workers = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    summaries = [run_prime(e, f, workers) for e, f in TOY]
    print("TOY_SUMMARY " + json.dumps(summaries, sort_keys=True))
    print("toy: all tests passed")


if __name__ == "__main__":
    main()
