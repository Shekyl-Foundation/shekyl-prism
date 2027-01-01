#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Public fixture oracle for SIGNER_SPEC 3.6, extending the Stage 3c oracle."""

import argparse
from collections import Counter
from dataclasses import dataclass, replace
from hashlib import shake_256
from itertools import product
from math import gcd, isqrt
from pathlib import Path

from stage3_oracle import (Bytes, PRIME_WIDTHS, Refused, close_vector, cornacchia_extended,
                           cornacchia_prime, is_prime, reduce_lattice, symmetric)
from stage3c_oracle import (NAMES, REFUSALS, SETS, challenge_degree, conjugate, exact, gaussian_combination,
                            gaussian_norm, lift, multiply, prime_of, sample_root, shortest_equivalent,
                            stage2, stream_bytes, terminal_pair)


# Item 4 of the brief: the branches of 3.6 at toy primes, each by name.
# A line is the first stream of its parameters, by index, that reaches its
# branch; `toy_reaches` says what reaching each means, and the check holds
# every line to it. Operands of two limbs take the primality width 64; of
# four, 128. `m_negative_accept` needs `n` above about 2^36, so its prime
# has 90 bits.
TOY_WIDTH = {2: 64, 4: 128}
# branch, prime, norm, t, e, limbs, passes, passes on one generator, index
TOY = (
    ("n1_accept", 7, 1, 60, 60, 2, 16, 2, 1),
    ("m_negative_accept", 0x2000008a708a824f612c957, 0x1000004d47b5a7a302cf48b, 83, 124, 4, 64, 8, 67),
    ("step2_drop", 7, 1, 4, 12, 2, 64, 8, 0),
    ("m_nonpositive", 0x2000008a708a824f612c957, 0x1000004d47b5a7a302cf48b, 83, 124, 4, 64, 8, 0),
    ("M_nonpositive", 7, 1, 30, 30, 2, 64, 8, 1),
    ("M_wrong_residue_for_0", 11, 3, 58, 60, 2, 64, 8, 0),
    ("M_wrong_residue_for_1", 23, 3, 58, 60, 2, 64, 8, 0),
    ("M_wrong_residue_for_2", 47, 59, 58, 60, 2, 64, 8, 0),
    ("F5_none", 7, 1, 58, 60, 2, 64, 8, 0),
    ("exchange", 23, 3, 58, 60, 2, 64, 8, 1),
    ("second_multiplier", 7, 1, 30, 30, 2, 64, 8, 2),
    ("not_retained", 7, 1, 58, 60, 2, 64, 8, 1),
    ("not_retained_at_equality", 31, 3, 58, 60, 2, 64, 8, 0),
    ("skipped", 11, 3, 58, 60, 2, 64, 8, 0),
    ("generator_cap", 7, 1, 58, 60, 2, 64, 8, 0),
    ("exhausted", 7, 1, 4, 12, 2, 64, 8, 0),
    ("generator_nonunit", 11, 3, 4, 12, 2, 64, 8, 0),
    ("even_first_degree", 7, 1, 58, 60, 2, 16, 2, 0),
    ("untransformed", 23, 3, 58, 60, 2, 64, 8, 2),
    ("one_accept", 7, 1, 60, 60, 2, 16, 2, 1),
    ("one_drop", 7, 1, 60, 60, 2, 16, 2, 10),
    ("i_accept", 47, 59, 58, 60, 2, 64, 8, 3),
    ("i_drop", 59, 19, 58, 60, 2, 64, 8, 1),
    ("rounding_tie", 47, 59, 37, 60, 2, 64, 8, 20036),
    ("least_generator_cap", 7, 1, 58, 60, 2, 16, 1, 0),
)


def toy_pair(prime, norm, limbs):
    """The terminal pair of a toy ideal: the order for norm 1, else one F7 draws."""
    if norm == 1:
        lifted = (0, 1)
    else:
        label = f"shekyl-prism stage 3d/toy root/{prime}/{norm}"
        lifted = lift(sample_root(norm, prime, Bytes(shake_256(label.encode()).digest(4096)), limbs),
                      norm, prime)
    return terminal_pair(prime, norm, lifted)


def toy_run(branch, prime, norm, t, e, limbs, passes, per_generator, index, reduce_target=True,
            **changed):
    """One toy invocation: the pair, the source, the tally, the trace, and the witness or the refusal."""
    u, v, form = toy_pair(prime, norm, limbs)
    label = f"shekyl-prism stage 3d/toy/{branch}/{index}"
    source = Bytes(shake_256(label.encode()).digest(1 << 16))
    counts, trace = Counter(), []
    try:
        outcome = equation(prime, norm, (u, v), form, t, e, limbs, TOY_WIDTH[limbs], source, counts,
                           pass_cap=passes, per_generator=per_generator, trace=trace,
                           reduce_target=reduce_target, **changed)
    except Refused as refusal:
        outcome = refusal.args[0]
    return (u, v, form), source, counts, trace, outcome


def toy_reaches(branch, prime, norm, t, e, limbs, passes, per_generator, index):
    """Whether the stream `index` of these parameters reaches `branch`."""
    pair, source, counts, trace, outcome = toy_run(branch, prime, norm, t, e, limbs, passes, per_generator, index)
    accepted = isinstance(outcome, Witness)
    if branch == "n1_accept":
        return accepted and shortest_equivalent(prime, norm, *pair)[0] == 1
    if branch == "m_negative_accept":
        return accepted and trace[-1][1] < 0
    if branch == "second_multiplier":
        return any(multiplier >= 2 for multiplier, _ in trace)
    if branch == "exhausted":
        return outcome == "exhausted:passes"
    if branch == "rounding_tie":
        # Step 4 reduces τ modulo n before F6b rounds. An unreduced τ is in
        # the same coset, since (n, 0) is in Λ, and gives the same (A, B)
        # unless a coordinate of the target is a tie: a tie is rounded
        # toward zero, and τ·inverse has the sign of m where τ is not
        # negative. This line is one where the two differ.
        _, other, other_counts, _, other_outcome = toy_run(branch, prime, norm, t, e, limbs, passes,
                                                           per_generator, index, reduce_target=False)
        return (outcome, counts, source.used) != (other_outcome, other_counts, other.used)
    if branch == "not_retained_at_equality":
        # Step 8 keeps a generator only below ⌊√p⌋, which is 5 at p = 31.
        # The ideal's n is 3, and a lattice of determinant 3 has a reduced
        # basis of squared lengths 2 and 5, or 1 and 9. So no generator of
        # this line is kept and each pass draws one; kept at equality, the
        # generators of the first kind take further multipliers. This line
        # is one where the two differ.
        _, other, other_counts, _, other_outcome = toy_run(branch, prime, norm, t, e, limbs, passes,
                                                           per_generator, index,
                                                           retained=STEP_EIGHT_CHANGES["at equality"])
        return (outcome, counts, source.used) != (other_outcome, other_counts, other.used)
    if branch == "least_generator_cap":
        # One pass on a generator is the least a generator has: the draw
        # and λ = 1 are that pass. So every generator spends one, the call
        # ends at the cap `passes` with as many generators as passes, and
        # a generator that reaches step 8 and is kept there ends at its
        # cap without a second multiplier.
        return (per_generator == 1 and outcome == "exhausted:passes"
                and counts["generators"] == counts["passes"] == passes
                and counts["generator_cap"] > 0 and all(multiplier == 1 for multiplier, _ in trace))
    if branch in ("one_accept", "i_accept"):
        return accepted and outcome.b == 1 and counts[branch] == 1
    if branch == "untransformed":
        return accepted and outcome.b == 0
    return counts[branch] > 0


def toy_lines():
    for branch, prime, norm, t, e, limbs, passes, per_generator, index in TOY:
        if not toy_reaches(branch, prime, norm, t, e, limbs, passes, per_generator, index):
            raise SystemExit(f"toy line {branch} does not reach its branch")
        (u, v, form), source, counts, _, outcome = toy_run(branch, prime, norm, t, e, limbs, passes,
                                                           per_generator, index)
        payload = ["toy", branch, str(limbs), hex(prime), hex(norm), *map(hex, (*u, *v, *form)),
                   str(t), str(e), str(passes), str(per_generator), source.data[:source.used].hex() or "-", "="]
        yield "\t".join(payload + witness_fields(outcome) + tally_fields(counts))


# A toy line on a recorded stream: a generator given by its four
# coefficients, which no search over streams reaches. `a = 4`, `b = 0` on
# the order at p = 7 and t = 5 has `nrd(α₀) = 16`, so `m = 2^5 − 2·16` is
# zero; with `n = 1` the coset is the lattice, `(A, B) = (0, 0)`, and
# `M = 2·m` is zero too. Step 2 counts `m ≤ 0` and step 5 refuses
# `M ≤ 0`: this is the one line at either equality.
# branch, prime, norm, t, e, limbs, passes, passes on one generator, coefficients
RECORDED = (
    ("m_zero_M_zero", 7, 1, 5, 12, 2, 1, 1, (4, 0, 0, 0)),
)


def recorded(coefficients):
    """The bytes F1 reads as these four coefficients, each in [−2¹⁷, 2¹⁷]."""
    return Bytes(b"".join((k + (1 << 17)).to_bytes(3, "little") for k in coefficients))


def recorded_lines():
    for branch, prime, norm, t, e, limbs, passes, per_generator, coefficients in RECORDED:
        u, v, form = toy_pair(prime, norm, limbs)
        source, counts, trace = recorded(coefficients), Counter(), []
        try:
            outcome = equation(prime, norm, (u, v), form, t, e, limbs, TOY_WIDTH[limbs], source, counts,
                               pass_cap=passes, per_generator=per_generator, trace=trace)
        except Refused as refusal:
            outcome = refusal.args[0]
        n = shortest_equivalent(prime, norm, u, v, form)[0]
        # The line reaches its branch: one kept pass with m = 0, on n = 1,
        # where the close vector of (0, 0) is (0, 0) and M = 2·m.
        if not (trace == [(1, 0)] and n == 1 and counts["m_nonpositive"] == 1 and counts["M_nonpositive"] == 1
                and tuple(close_vector(1, 0, reduce_lattice(1, 0, limbs), 0, limbs)) == (0, 0)
                and source.used == len(source.data)):
            raise SystemExit(f"recorded line {branch} does not reach its branch")
        payload = ["toy", branch, str(limbs), hex(prime), hex(norm), *map(hex, (*u, *v, *form)),
                   str(t), str(e), str(passes), str(per_generator), source.data.hex(), "="]
        yield "\t".join(payload + witness_fields(outcome) + tally_fields(counts))


def witness_fields(outcome):
    """The fifteen integers of a witness in order, or the name of the refusal."""
    if isinstance(outcome, Witness):
        return [hex(k) for k in (*outcome.first, *outcome.second, *outcome.theta, outcome.d1, outcome.d2,
                                 outcome.b)]
    return [outcome]


def tally_fields(counts):
    return [f"{k}={v}" for k, v in sorted(counts.items()) if v]


# The caps of 3.2 and 3.6: passes in a call, and passes on one generator.
PASSES = 400_000
PER_GENERATOR = 20_000


def kept_target(prime, n, exponent, multiplier, coefficient_b, generator):
    """Step 2 (R19). None denotes a drop, including equality at the threshold.

    generator is α₀ in numerator coordinates. Its last Gaussian component
    is b times a unit, so its squared magnitude can be read from b alone.
    """
    power = 1 << exponent
    multiplier_squared = multiplier * multiplier
    if prime * multiplier_squared * gaussian_norm(coefficient_b) >= 2 * n * power:
        return None
    norm = exact(stage2.inner(prime, generator, generator), 4)
    return power - 2 * multiplier_squared * exact(norm, n)


def check_kept_target():
    """For the unit ideal, 2 is represented by (4, 0, 0, 0)."""
    for name in NAMES:
        _, exponent, _, _ = SETS[name]
        prime = prime_of(name)
        # The earlier width counterexample: b=2, on the unit ideal. The
        # last component alone triggers the drop; the norm is never read.
        for t in range(4, exponent + 1):
            assert kept_target(prime, 1, t, 1, (2, 0), None) is None
            assert kept_target(prime, 1, t, 1, (0, 0), (4, 0, 0, 0)) == (1 << t) - 8

    # At t=5, generators 0, 4 and 5 give positive, zero and negative m.
    # A zero target is a kept pass and belongs to the nonpositive tally.
    results = [kept_target(7, 1, 5, 1, (0, 0), (2 * a, 0, 0, 0)) for a in (0, 4, 5)]
    assert results == [32, 0, -18]
    # Equality at the drop threshold, on the local decision alone. It
    # needs p to divide n·2^(t+1), so p to divide n, and this reaches it
    # with n = p. F9 returns no such n: its n is at most ⌊√(p/2)⌋ (3.5.3),
    # so on an input F10 accepts the drop is a strict inequality and no
    # line of the file is at equality (3.6, "Step 2's drop at equality").
    assert 7 * 1 * gaussian_norm((8, 0)) == 2 * 7 * (1 << 5)
    assert kept_target(7, 7, 5, 1, (8, 0), None) is None


@dataclass(frozen=True)
class Witness:
    first: tuple
    second: tuple
    theta: tuple
    d1: int
    d2: int
    b: int


def check_witness(prime, norm, pair, exponent, witness):
    """E1–E6 from the input and returned values, independent of the search."""
    basis = stage2.columns(*pair)
    determinant = stage2.determinant(basis)
    first, second = witness.first, witness.second
    if not determinant or not all(stage2.in_lattice(basis, determinant, v) for v in (first, second)):
        raise Refused("invariant:E1")
    if any(d < 1 or stage2.inner(prime, v, v) != 4 * norm * d
           for v, d in ((first, witness.d1), (second, witness.d2))):
        raise Refused("invariant:E2")
    if witness.b not in (0, 1) or witness.d1 + witness.d2 != 1 << (exponent - witness.b):
        raise Refused("invariant:E3")
    if witness.d1 % 2 != 1:
        raise Refused("invariant:E4")
    a, b, c, d = witness.theta
    if ((a - d) % 2 or (b - c) % 2 or
            stage2.inner(prime, witness.theta, witness.theta) != 4 * witness.d1 * witness.d2 or
            multiply(prime, second, conjugate(first)) != tuple(norm * k for k in witness.theta)):
        raise Refused("invariant:E5")
    if all(k % 2 == 0 for k in witness.theta):
        raise Refused("invariant:E6")


def divided(vector, divisor):
    return tuple(exact(k, divisor) for k in vector)


def norm_four(prime, vector, n):
    return exact(stage2.inner(prime, vector, vector), 4 * n)


EITHER_PARITY = "at either parity"


def candidate(prime, n, alpha, lattice, x, target, limbs, width, counts, reduce_target=True,
              sum_modulo_eight=False, sum_even_norm=False):
    """Steps 4 and 5. A refused multiplier can still leave its generator usable.

    `reduce_target=False` leaves τ unreduced modulo n. It is the control of the
    toy line `rounding_tie` and nothing else passes it. `sum_modulo_eight` is
    the reference's second condition of `CONDITIONS` and `sum_even_norm`
    the third switch there. `sum_even_norm=EITHER_PARITY` is that switch
    without its test of n's parity: the control of the paired line
    `M_four_mod_8_n_odd`, and nothing else passes it.
    """
    residue = target * pow(alpha[0], -1, n) if n > 1 else 0
    if reduce_target:
        residue %= n
    near_a, near_b = close_vector(n, x, lattice, residue, limbs)
    a, b = residue - near_a, -near_b
    total = 2 * exact(target - alpha[0] * a - alpha[1] * b, n) - a * a - b * b
    if total <= 0:
        counts["M_nonpositive"] += 1
        return None
    required = a % 2 + b % 2
    if total % 4 != required:
        counts[f"M_wrong_residue_for_{required}"] += 1
        return None
    if sum_modulo_eight and total % 8 == 0:
        counts["M_zero_mod_8"] += 1
        return None
    if sum_even_norm and total % 8 == 4 and (n % 2 == 0 or sum_even_norm == EITHER_PARITY):
        counts["M_four_mod_8_n_even"] += 1
        return None
    squares = cornacchia_extended(total, limbs, width)
    if squares is None:
        counts["F5_none"] += 1
        return None
    u, v = squares
    if (u - a) % 2:
        u, v = v, u
        counts["exchange"] += 1
    # Numerators are twice the quaternion coordinates.
    def shifted(sign):
        return (alpha[0] + 2 * n * exact(a + sign * u, 2),
                alpha[1] + 2 * n * exact(b + sign * v, 2), *alpha[2:])
    return shifted(1), shifted(-1)


def transform(prime, n, first, second, counts):
    """Step 7 in numerator coordinates. A failed transformation drops the generator."""
    if norm_four(prime, first, n) % 2 == 0:
        counts["even_first_degree"] += 1
        return None
    theta = divided(multiply(prime, second, conjugate(first)), n)
    if any(k % 2 for k in theta):
        counts["untransformed"] += 1
        return first, second, 0
    a, b, c, d = divided(theta, 2)
    if (a - 1 - d) % 2 == 0 and (b - c) % 2 == 0:
        branch = "one"
    elif (a - d) % 2 == 0 and (b - 1 - c) % 2 == 0:
        branch = "i"
        second = stage2.times_i(second)
    else:
        raise Refused("invariant:theta_class")
    lower = divided(tuple(k - j for k, j in zip(first, second)), 2)
    upper = divided(tuple(k + j for k, j in zip(first, second)), 2)
    if norm_four(prime, lower, n) % 2 == 0:
        counts[branch + "_drop"] += 1
        return None
    counts[branch + "_accept"] += 1
    return lower, upper, 1


def retained(common, length, root):
    """Step 8: whether a generator is kept for its next multiplier.

    `common` is gcd(x₀, x₁), `length` the squared length of the longer
    vector of the reduced basis, `root` is ⌊√p⌋.
    """
    return common == 1 and length < root


# Three changes of step 8's test: the length kept at equality, the test
# without its gcd, and the test without its length. The toy line
# `not_retained_at_equality` is the one line a generator is not kept on
# by the equality alone, and `check_step_eight` holds every change to a
# line whose result it alters. Nothing else passes one of these.
STEP_EIGHT_CHANGES = {
    "at equality": lambda common, length, root: common == 1 and length <= root,
    "without the gcd": lambda common, length, root: length < root,
    "without the length": lambda common, length, root: common == 1,
}


def equation(prime, norm, pair, form, exponent, set_exponent, limbs, width, source, counts,
             pass_cap=PASSES, per_generator=PER_GENERATOR, trace=None, reduce_target=True,
             retained=retained, conditions=(False, False, False)):
    """One bounded invocation on a public fixture. The first multiplier shares the draw's pass.

    `trace`, when given, receives one entry for each pass: its multiplier,
    and the target `m` or `None` for a drop. The toy lines use it to show
    which branch each reaches; it is not an output. `retained` is step 8's
    test; the controls of `STEP_EIGHT_CHANGES` pass a change of it.
    `conditions` switches on the three conditions of `CONDITIONS`; 3.6
    takes none of them.

    `per_generator` is at least 1. The draw and its first multiplier are
    one pass (3.6, "Passes"), so a generator with no pass is not a thing
    3.6 has; and a call that drew generators without spending a pass would
    end only when its source did. That is no refusal of F10's: it is a
    cap this harness was given wrongly, and `ValueError` says so before
    anything is read.
    """
    if per_generator < 1:
        raise ValueError("a generator has at least one pass")
    if not 4 <= exponent <= set_exponent or width < set_exponent + 2:
        raise Refused("refused:count")
    n, g, unit = shortest_equivalent(prime, norm, *pair, form)
    base = (2 * n, 0, 0, 0), (*g, *unit)
    passes = 0
    while passes < pass_cap:
        counts["generators"] += 1
        a, b, c, d = (symmetric(1 << 17, source) for _ in range(4))
        coeff_b = c, d
        generator = gaussian_combination(*base, (a, b), coeff_b)
        x = lattice = None
        for multiplier in range(1, per_generator + 1):
            if passes == pass_cap:
                break
            passes += 1
            counts["passes"] += 1
            if multiplier == 1 and gcd(generator[0], n) != 1:
                counts["generator_nonunit"] += 1
                break
            if multiplier == 1 and conditions[0] and gcd(norm_four(prime, generator, n), n) != 1:
                counts["generator_norm"] += 1
                break
            if gcd(multiplier, n) != 1:
                counts["skipped"] += 1
                continue
            m = kept_target(prime, n, exponent, multiplier, coeff_b, generator)
            if trace is not None:
                trace.append((multiplier, m))
            if m is None:
                counts["step2_drop"] += 1
                break
            if m <= 0:
                counts["m_nonpositive"] += 1
            if lattice is None:
                x = generator[1] * pow(generator[0], -1, n) % n if n > 1 else 0
                lattice = reduce_lattice(n, x, limbs)
            alpha = tuple(multiplier * k for k in generator)
            gammas = candidate(prime, n, alpha, lattice, x, m, limbs, width, counts, reduce_target,
                               conditions[1], conditions[2])
            if gammas is not None:
                transformed = transform(prime, n, *gammas, counts)
                if transformed is None:
                    break
                first, second, bit = transformed
                witness = Witness(divided(multiply(prime, first, pair[0]), n),
                                  divided(multiply(prime, second, pair[0]), n),
                                  divided(multiply(prime, second, conjugate(first)), n),
                                  norm_four(prime, first, n), norm_four(prime, second, n), bit)
                check_witness(prime, norm, pair, exponent, witness)
                return witness
            if not retained(gcd(generator[0], generator[1]), sum(k*k for k in lattice[2:]), isqrt(prime)):
                counts["not_retained"] += 1
                break
        else:
            counts["generator_cap"] += 1
    raise Refused("exhausted:passes")


def check_residues():
    """The independent finite comparison in 3.6, in (1,i,j,k) coordinate order."""
    integral = {v for v in product(range(4), repeat=4) if stage2.inner(7, v, v) % 8 == 7}
    accepted = set()
    for theta in integral:
        a, b, c, d = theta
        if (a - 1 - d) % 2 or (b - c) % 2:
            theta = stage2.times_i(theta)
        if theta[0] % 4 == 2:
            accepted.add((a, b, c, d))
    # Values of get_endtype at the pin, with its last two coordinates
    # put back in natural order. The (2,2,2,3) entry has norm 3 modulo 8.
    reference = integral & {
        (2, 0, 2, 1), (2, 0, 2, 3), (2, 2, 0, 1), (2, 2, 2, 3),
        (0, 2, 1, 2), (0, 2, 3, 2), (2, 2, 1, 0), (2, 2, 3, 0),
    }
    assert (len(integral), len(accepted), len(reference)) == (32, 8, 7)
    assert accepted - reference == {(2, 2, 0, 3)} and not reference - accepted


def check_controls():
    """Witness identities and source/pass boundaries on a public toy fixture."""
    prime, norm, root, t = 31, 1, (0, 1), 5
    u, v, form = terminal_pair(prime, norm, root)
    for exponent in (3, 6):
        empty = Bytes(b"")
        try:
            equation(prime, norm, (u, v), form, exponent, t, 2, 64, empty, Counter())
        except Refused as error:
            assert error.args == ("refused:count",) and empty.used == 0
        else:
            raise AssertionError("invalid exponent accepted")
    # No pass on a generator is not a cap: it is refused before a byte is
    # read and before a generator is counted.
    empty, counts = Bytes(b""), Counter()
    try:
        equation(prime, norm, (u, v), form, t, t, 2, 64, empty, counts, pass_cap=4, per_generator=0)
    except ValueError:
        assert empty.used == 0 and not counts
    else:
        raise AssertionError("a generator with no pass accepted")
    # With β₁ = 1 and β₂ = j the first five identities hold and θ = j
    # is integral. Each variant below first violates its named identity.
    identity, j = (2, 0, 0, 0), (0, 0, 2, 0)
    integral = Witness(identity, j, j, 1, 31, 0)
    four = (8, 0, 0, 0)
    # E1 and E2 each say one thing of β₁ and the same of β₂, E2 says two
    # things of each, and E3 two things: every one of those has a variant
    # that fails by it alone. E5's clauses are one name here. Its product
    # clause implies the other two once E1 and E2 hold, so a θ that fails
    # the order or the norm fails the product as well, and only the
    # product can fail alone: θ = −j does. The Rust gives the three
    # clauses three names and a control each.
    zero, half, i_half = (0, 0, 0, 0), (1, 0, 0, 0), (0, 1, 0, 0)
    cases = (("E1", replace(integral, first=half)),
             ("E1", replace(integral, second=half)),
             ("E2", replace(integral, d1=3)),
             ("E2", replace(integral, d2=29)),
             ("E2", replace(integral, first=zero, d1=0)),
             ("E2", replace(integral, second=zero, d2=0)),
             ("E3", replace(integral, b=1)),
             # b outside {0, 1} alone: 1 + 63 = 2^(5 + 1), β₂ of norm 63.
             ("E3", Witness(identity, (10, 11, 1, 0), (10, 11, 1, 0), 1, 63, -1)),
             ("E4", Witness(four, four, (32, 0, 0, 0), 16, 16, 0)),
             ("E5", replace(integral, theta=identity)),
             ("E5", replace(integral, theta=half)),
             ("E5", replace(integral, theta=i_half)),
             ("E5", replace(integral, theta=(0, 0, -2, 0))),
             ("E6", integral))
    basis = stage2.columns(u, v)
    inside = lambda w: stage2.in_lattice(basis, stage2.determinant(basis), w)
    assert inside(identity) and inside(j) and inside(zero) and not inside(half)
    for label, witness in cases:
        try:
            check_witness(prime, norm, (u, v), t, witness)
        except Refused as error:
            assert error.args == (f"invariant:{label}",)
        else:
            raise AssertionError(f"control {label} passed")
    counts = Counter()
    try:
        equation(prime, norm, (u, v), form, t, t, 2, 64, recorded((0, 0, 3, 0)), counts, pass_cap=1)
    except Refused as error:
        assert error.args == ("exhausted:passes",)
        assert counts == {"passes": 1, "generators": 1, "step2_drop": 1}
    else:
        raise AssertionError("step-2 drop produced a witness")


def public_ideals(name):
    """Use the first published F8 result as a key ideal and intersect it with a public F7 fixture."""
    limbs, _, _, _ = SETS[name]
    prime = prime_of(name)
    data = Path(__file__).resolve().parents[1] / "prism-norm-equation/tests/data/ideal.tsv"
    with data.open() as fixtures:
        for line in fixtures:
            fields = line.split()
            if fields[:2] == ["equivalent", name]:
                # 3c writes the counts, then four coefficients, the norm and its root.
                start = fields.index("=") + 1 + 1 + len(REFUSALS) + 4
                n, r0, r1 = (int(s, 0) for s in fields[start:start + 3])
                break
        else:
            raise ValueError("missing F8 fixture")
    yield "key", n, (r0, r1)
    q = challenge_degree(name, 0)
    challenge = sample_root(q, prime, Bytes(stream_bytes(q, name, "3d-challenge", attempts=64)), limbs)
    root = tuple(r + n * (((c - r) * pow(n, -1, q)) % q) for r, c in zip((r0, r1), challenge))
    root = lift(tuple(k % (n * q) for k in root), n * q, prime)
    yield "intersection", n * q, root


def fixture(name, norm, root, exponent, stream):
    limbs, set_exponent, _, _ = SETS[name]
    prime = prime_of(name)
    u, v, form = terminal_pair(prime, norm, root)
    width = next(w for w in PRIME_WIDTHS if w >= 2 * set_exponent - 5)
    counts = Counter()
    witness = equation(prime, norm, (u, v), form, exponent, set_exponent, limbs, width, stream, counts)
    return witness, counts


# Item 5 of the brief: further streams at each set, by index, so that
# each set has an output with b = 1 from each branch of step 7, and a
# generator dropped by each. The lines with no index are the first 20.
STEP7 = {
    "p248": (("key", 0, 1), ("key", 0, 3), ("intersection", 0, 4)),
    "p324": (("intersection", 0, 1), ("intersection", 2, 1), ("key", 0, 2), ("intersection", 0, 2)),
    "p376": (("intersection", 2, 1), ("intersection", 0, 2), ("key", 0, 5)),
    "p500": (("key", 0, 1), ("key", 2, 1), ("intersection", 2, 1), ("intersection", 2, 6)),
    "p664": (("intersection", 0, 1), ("key", 2, 2), ("intersection", 2, 3)),
}
STEP7_BRANCHES = ("one_accept", "i_accept", "one_drop", "i_drop")


def set_line(name, kind, norm, root, t, index):
    label = f"shekyl-prism stage 3d/{name}/{kind}/{t}" + ("" if index is None else f"/{index}")
    source = Bytes(shake_256(label.encode("ascii")).digest(1 << 20))
    witness, counts = fixture(name, norm, root, t, source)
    payload = [name, kind, hex(norm), *map(hex, root), str(t), source.data[:source.used].hex(), "="]
    return witness, counts, "\t".join(payload + witness_fields(witness) + tally_fields(counts))


# Item 6: the order's run at each set takes this cap of passes, through the
# crate's internal entry as the toy lines do. The public cap's loop is the
# toy lines' with other numbers, and 400,000 passes at a set take tens of
# seconds a set in a test build, which every mutant would pay.
ORDER_PASSES = 4096


def order_line(name):
    """Item 6: the order itself, `n = 1`, at `t = e`, to the cap. Every byte is 1, so
    every coefficient is 65793 − 2^17 and every `b` is not zero: each generator is
    dropped by step 2 at its first multiplier. In the toy lines' layout."""
    limbs, e, _, _ = SETS[name]
    prime = prime_of(name)
    u, v, form = terminal_pair(prime, 1, (0, 1))
    source, counts = Bytes(bytes([1]) * (12 * ORDER_PASSES)), Counter()
    width = next(w for w in PRIME_WIDTHS if w >= e + 2)
    try:
        equation(prime, 1, (u, v), form, e, e, limbs, width, source, counts, pass_cap=ORDER_PASSES)
    except Refused as refusal:
        outcome = refusal.args[0]
    else:
        raise SystemExit(f"{name}: the order gave a witness")
    assert outcome == "exhausted:passes" and dict(counts) == {
        "generators": ORDER_PASSES, "passes": ORDER_PASSES, "step2_drop": ORDER_PASSES}, name
    payload = ["order", name, str(limbs), hex(prime), hex(1), *map(hex, (*u, *v, *form)), str(e), str(e),
               str(ORDER_PASSES), str(PER_GENERATOR), f"01*{source.used}", "="]
    return "\t".join(payload + [outcome] + tally_fields(counts))


# The wargame's question on n = 1 at real size. F10 returns no witness on
# the order at a set, at any t. With n = 1 both γ_k have the z₂ of α,
# which is λ·b·ε. If b ≠ 0, step 2 drops the generator, since
# p > 2^(e+1). If b = 0, both are Gaussian integers, whose odd norms are
# 1 modulo 4, so d₁ + d₂ is 2 modulo 4 and never 2^t. So no line at a set
# ends in a witness with n = 1. Steps 3 to 5 with n = 1, where every
# congruence is empty, are still run at each set's width by the
# `gaussian` lines: generators with b = 0, which step 2 keeps.
#
# That is a statement about F10's search, not about the class, and
# `check_order` computes the difference. An element of O0 that is not a
# Gaussian integer has norm at least (p + 1)/4. At four sets that is
# above 2^e, so the order has no witness of E1–E6 at all. At p324, where
# f = 3, it is below 2^e, and at t = e the order has a witness in which
# γ₁ is a Gaussian integer and γ₂ is not: the two do not share a z₂, so
# it is outside the family the search runs over.
GAUSSIAN_PASSES = 8


def gaussian_line(name):
    """The order at `t = e` on the generators `a = k + i`, `b = 0`, for `k` = 1 to 8.

    Each is kept by step 2, has `(A, B) = (0, 0)` and `M = 2^(t+1) − 4·|a|²`,
    which is no sum of two squares (its odd part is 3 modulo 4), and is
    not kept for a second
    multiplier, its numerators `2k` and `2` having the factor 2. In the toy
    lines' layout."""
    limbs, e, _, _ = SETS[name]
    prime = prime_of(name)
    u, v, form = terminal_pair(prime, 1, (0, 1))
    coefficients = [c for k in range(1, GAUSSIAN_PASSES + 1) for c in (k, 1, 0, 0)]
    source = Bytes(b"".join((c + (1 << 17)).to_bytes(3, "little") for c in coefficients))
    counts = Counter()
    width = next(w for w in PRIME_WIDTHS if w >= e + 2)
    try:
        equation(prime, 1, (u, v), form, e, e, limbs, width, source, counts, pass_cap=GAUSSIAN_PASSES)
    except Refused as refusal:
        outcome = refusal.args[0]
    else:
        raise SystemExit(f"{name}: the order gave a witness")
    assert outcome == "exhausted:passes" and source.used == len(source.data) and dict(counts) == {
        "generators": GAUSSIAN_PASSES, "passes": GAUSSIAN_PASSES, "F5_none": GAUSSIAN_PASSES,
        "not_retained": GAUSSIAN_PASSES}, (name, outcome, dict(counts))
    payload = ["gaussian", name, str(limbs), hex(prime), hex(1), *map(hex, (*u, *v, *form)), str(e), str(e),
               str(GAUSSIAN_PASSES), str(PER_GENERATOR), source.data.hex(), "="]
    return "\t".join(payload + [outcome] + tally_fields(counts))


# The paired run of 3.10 (O-3.3, R20): the reference's two conditions that
# 3.6 does not take, and a third that 3.6 derives and does not take, each
# behind a switch that is off in every line above.
#
# The first is its second test of a generator, `gcd(nrd(α₀), n²) = n`
# (**Read**, `quat_lideal_generator_small_coprime`): `nrd(α₀)/n` has no
# factor in common with n. The reference draws again without counting; here
# the generator is refused at its first pass, after step 1's test, and the
# pass is spent, as for step 1's refusal. The second is its refusal of
# `M ≡ 0` modulo 8 before Cornacchia (**Read**,
# `quat_qlapoti_check_mod_condition`). The reference tests it before the
# residue modulo 4; here it comes after, so that its count is the passes
# the switch takes from F5 and no others. The outcome of a pass is the same
# either way. The third is not the reference's: 3.6 ("The sum modulo 8")
# shows that a pass with `M ≡ 0` modulo 4 is never accepted when `n` is
# even, and this switch refuses before F5 the part of those the second
# leaves, `M ≡ 4` modulo 8 with `n` even. With the second it is the whole
# refusal that derivation allows, under the name `derived`.
#
# A line `paired` is in the toy lines' layout, and its name says which
# switches are on: `generator`, `sum`, `both` (the reference's two),
# `even` (the third alone) or `derived` (the second and third). At toy
# primes each is the first stream that reaches its counts. At each set
# `both` runs the key and the intersection of the first lines at t = e on
# their streams, so a line and its pair start from the same bytes, and the
# file has the one of the two that spends fewer passes; `derived` runs the
# one of the two whose `n` is even, which every set has: the crate's tests run these lines in a test
# build, and every mutant of the mutation job pays for them.
CONDITIONS = {"generator": (True, False, False), "sum": (False, True, False), "both": (True, True, False),
              "even": (False, False, True), "derived": (False, True, True)}
PLAIN = (False, False, False)
# name, switches, counts reached, whether the call ends in a witness, prime, norm, t, e, limbs, passes,
# passes on one generator, index
PAIRED_TOY = (
    ("generator_norm", "generator", ("generator_norm",), False, 47, 59, 58, 60, 2, 64, 8, 0),
    ("M_zero_mod_8", "sum", ("M_zero_mod_8",), False, 23, 3, 58, 60, 2, 64, 8, 0),
    ("both_accept", "both", ("generator_norm", "M_zero_mod_8"), True, 59, 19, 58, 60, 2, 64, 8, 10),
    ("M_four_mod_8_n_even", "even", ("M_four_mod_8_n_even",), False, 47, 59, 58, 60, 2, 64, 8, 0),
    ("derived_accept", "derived", ("M_four_mod_8_n_even",), True, 631, 47, 58, 60, 2, 64, 8, 8),
)


# The third switch tests two things, the sum and the parity of n, and the
# lines above have it on where n is even. This line has it on where n = 3.
# The call is then the call without it, byte for byte of the stream, and it
# ends at `one_accept`: a pass with `M ≡ 4` modulo 8 that is accepted. The
# switch without its test of the parity, `EITHER_PARITY`, refuses that pass.
# It is the first stream at this ideal that ends at `one_accept`.
# name, switches, prime, norm, t, e, limbs, passes, passes on one generator, index
PAIRED_ODD = (("M_four_mod_8_n_odd", "even", 31, 7, 58, 60, 2, 64, 8, 8),)


def paired_toy_run(name, switches, prime, norm, t, e, limbs, passes, per_generator, index, conditions):
    u, v, form = toy_pair(prime, norm, limbs)
    label = f"shekyl-prism stage 3d/paired/{name}/{index}"
    source = Bytes(shake_256(label.encode()).digest(1 << 16))
    counts = Counter()
    try:
        outcome = equation(prime, norm, (u, v), form, t, e, limbs, TOY_WIDTH[limbs], source, counts,
                           pass_cap=passes, per_generator=per_generator, conditions=conditions)
    except Refused as refusal:
        outcome = refusal.args[0]
    return (u, v, form), source, counts, outcome


def paired_lines():
    for name, switches, reached, accepted, prime, norm, t, e, limbs, passes, per_generator, index in PAIRED_TOY:
        arguments = (name, switches, prime, norm, t, e, limbs, passes, per_generator, index)
        (u, v, form), source, counts, outcome = paired_toy_run(*arguments, CONDITIONS[switches])
        _, plain, plain_counts, plain_outcome = paired_toy_run(*arguments, PLAIN)
        # Each named count is reached and the call is not the call without
        # the switches. An accepting line also ends in a witness, which is
        # then not what the call without them returns.
        ok = (all(counts[count] > 0 for count in reached)
              and (outcome, counts, source.used) != (plain_outcome, plain_counts, plain.used)
              and (not accepted or (isinstance(outcome, Witness) and outcome != plain_outcome)))
        if not ok:
            raise SystemExit(f"paired line {name} does not reach its branch")
        payload = ["paired", f"{switches}/{name}", str(limbs), hex(prime), hex(norm), *map(hex, (*u, *v, *form)),
                   str(t), str(e), str(passes), str(per_generator), source.data[:source.used].hex() or "-", "="]
        yield "\t".join(payload + witness_fields(outcome) + tally_fields(counts))
    for arguments in PAIRED_ODD:
        name, switches, prime, norm, t, e, limbs, passes, per_generator, index = arguments
        (u, v, form), source, counts, outcome = paired_toy_run(*arguments, CONDITIONS[switches])
        _, plain, plain_counts, plain_outcome = paired_toy_run(*arguments, PLAIN)
        _, _, control_counts, control_outcome = paired_toy_run(*arguments, (False, False, EITHER_PARITY))
        n = shortest_equivalent(prime, norm, u, v, form)[0]
        ok = (n > 1 and n % 2 == 1 and isinstance(outcome, Witness) and counts["one_accept"] == 1
              and (outcome, counts, source.used) == (plain_outcome, plain_counts, plain.used)
              and control_counts["M_four_mod_8_n_even"] > 0 and control_outcome != outcome)
        if not ok:
            raise SystemExit(f"paired line {name} does not reach its branch")
        payload = ["paired", f"{switches}/{name}", str(limbs), hex(prime), hex(norm), *map(hex, (*u, *v, *form)),
                   str(t), str(e), str(passes), str(per_generator), source.data[:source.used].hex() or "-", "="]
        yield "\t".join(payload + witness_fields(outcome) + tally_fields(counts))
    for name in NAMES:
        limbs, e, _, _ = SETS[name]
        prime = prime_of(name)
        width = next(w for w in PRIME_WIDTHS if w >= e + 2)
        made, even = [], []
        for kind, norm, root in public_ideals(name):
            u, v, form = terminal_pair(prime, norm, root)
            for switches, lines in (("both", made), ("derived", even)):
                if switches == "derived" and shortest_equivalent(prime, norm, u, v, form)[0] % 2:
                    continue
                label = f"shekyl-prism stage 3d/{name}/{kind}/{e}"
                source = Bytes(shake_256(label.encode("ascii")).digest(1 << 20))
                counts = Counter()
                witness = equation(prime, norm, (u, v), form, e, e, limbs, width, source, counts,
                                   conditions=CONDITIONS[switches])
                payload = ["paired", f"{switches}/{name}/{kind}", str(limbs), hex(prime), hex(norm),
                           *map(hex, (*u, *v, *form)), str(e), str(e), str(PASSES), str(PER_GENERATOR),
                           source.data[:source.used].hex(), "="]
                lines.append((counts["passes"], counts["M_four_mod_8_n_even"],
                              "\t".join(payload + witness_fields(witness) + tally_fields(counts))))
        yield min(made)[2]
        # The third switch has its subject at the set: an ideal whose n is
        # even, and a pass the switch refuses.
        if len(even) != 1 or not even[0][1]:
            raise SystemExit(f"{name}: no line for the third switch")
        yield even[0][2]


def check_order():
    """The note above `GAUSSIAN_PASSES`, computed at each set."""
    for name in NAMES:
        limbs, e, _, _ = SETS[name]
        prime = prime_of(name)
        assert prime > 1 << (e + 1), name
        least = (prime + 1) // 4
        if name != "p324":
            assert least > 1 << e, name
            continue
        assert least < 1 << e, name
        # γ₁ = 18 + i and γ₂ = (a + b·i + j)/2, a even and b odd:
        # d₁ = 325, and 4·d₂ = a² + b² + p with d₁ + d₂ = 2^e.
        d1 = 18 * 18 + 1
        rest = (1 << (e + 2)) - prime - 4 * d1
        assert is_prime(rest), name
        a, b = sorted(cornacchia_prime(rest, limbs), key=lambda k: k % 2)
        first, second = (36, 2, 0, 0), (a, b, 1, 0)
        d2 = (a * a + b * b + prime) // 4
        u, v, _ = terminal_pair(prime, 1, (0, 1))
        theta = tuple(multiply(prime, second, conjugate(first)))
        check_witness(prime, 1, (u, v), e, Witness(first, second, theta, d1, d2, 0))


def check_step_eight():
    """Each change of step 8's test alters the result of a toy line.

    The test is two conditions and a boundary under one event,
    `not_retained`. The line of that name is not kept by its gcd alone
    and `rounding_tie` has a generator not kept by its length alone; the
    boundary is the line `not_retained_at_equality` and no other.
    """
    def result(branch, *parameters, **changed):
        _, source, counts, _, outcome = toy_run(branch, *parameters, **changed)
        return outcome, counts, source.used
    told = {name: [branch for branch, *parameters in TOY
                   if result(branch, *parameters) != result(branch, *parameters, retained=change)]
            for name, change in STEP_EIGHT_CHANGES.items()}
    assert told["at equality"] == ["not_retained_at_equality"], told
    assert "not_retained" in told["without the gcd"] and "not_retained" not in told["without the length"], told
    assert "rounding_tie" in told["without the length"] and "rounding_tie" not in told["without the gcd"], told


# The toy ideals `check_sum_modulo_eight` runs, whose least norms `n` are
# 4, 3, 5 and 2, and the streams of each.
SUM_TOY = ((47, 59), (23, 3), (59, 19), (23, 7))
SUM_STREAMS = 500


def check_sum_modulo_eight():
    """What `M` modulo 8 decides in step 7 (3.6, "The sum modulo 8"), on every candidate of many calls.

    `γ₁ − γ₂ = n·(u + v·i)` and `θ = d₁ − (u + v·i)·conj(γ₁)`. When
    `M = u² + v²` is 0 modulo 4, `u` and `v` are even and `θ` is `d₁`
    modulo `2·O0`: the pass ends at an even `d₁` or in the class of 1,
    where `γ₁' = (γ₁ − γ₂)/2` has `d₁' = n·M/4`. So a pass with `M ≡ 0`
    modulo 8 is never accepted, and neither is one with `M ≡ 0` modulo 4
    when `n` is even. The other way, the class of 1 has
    `M ≡ 0` modulo 4: an odd `M` ends at an even `d₁` or with `b = 0`, and
    `M ≡ 2` modulo 4 at an even `d₁` or in the class of `i`. So a pass in
    the class of 1 is accepted exactly when `n` is odd and `M ≡ 4`
    modulo 8.

    Step 7 is wrapped for the run, and every candidate of 500 streams on
    four toy ideals, with `n` even and odd, and of a key's line at each
    set goes through the wrapper. Returns the candidates with `M ≡ 0`
    modulo 8, those with `M ≡ 4` modulo 8 and `n` even, and those accepted
    in the class of 1.
    """
    global transform
    seen, inner = Counter(), transform
    ends = {0: ("even_first_degree", "one_accept", "one_drop"),
            1: ("even_first_degree", "untransformed"),
            2: ("even_first_degree", "i_accept", "i_drop")}

    def checked(prime, n, first, second, counts):
        u, v = exact(first[0] - second[0], 2 * n), exact(first[1] - second[1], 2 * n)
        total = u * u + v * v
        before = Counter(counts)
        result = inner(prime, n, first, second, counts)
        (event,) = (counts - before).keys()
        assert total % 4 != 3 and event in ends[total % 4], (n % 4, total % 8, event)
        if event.startswith("one"):
            lower = divided(tuple(k - j for k, j in zip(first, second)), 2)
            assert 4 * norm_four(prime, lower, n) == n * total, event
            assert (event == "one_accept") == (n % 2 == 1 and total % 8 == 4), (n % 2, total % 8, event)
        if total % 8 == 0 or (total % 4 == 0 and n % 2 == 0):
            assert result is None, event
        seen["zero" if total % 8 == 0 else event] += 1
        seen["four, n even"] += total % 8 == 4 and n % 2 == 0
        seen["n even", total % 4] += n % 2 == 0
        seen["n", n % 4] += 1
        return result

    transform = checked
    try:
        for prime, norm in SUM_TOY:
            for index in range(SUM_STREAMS):
                toy_run("sum_modulo_eight", prime, norm, 58, 60, 2, 256, 8, index)
        for name in NAMES:
            norm, root = next((norm, root) for kind, norm, root in public_ideals(name) if kind == "key")
            set_line(name, "key", norm, root, SETS[name][1], None)
    finally:
        transform = inner
    # The check has its subject: enough candidates of each kind went
    # through it, with `n` of each residue modulo 4, and with `n` even for
    # each residue of `M`.
    assert seen["zero"] >= 1000 and seen["four, n even"] >= 100 and seen["one_accept"] >= 100, seen
    assert all(seen["n", residue] >= 100 for residue in range(4)), seen
    assert all(seen["n even", residue] >= 100 for residue in range(3)), seen
    return seen["zero"], seen["four, n even"], seen["one_accept"]


def vector_lines():
    """All inputs here are published synthetic fixtures. The stream field contains just the consumed bytes."""
    for name in NAMES:
        e = SETS[name][1]
        ideals = {kind: (norm, root) for kind, norm, root in public_ideals(name)}
        reached = Counter()
        for kind, (norm, root) in ideals.items():
            for t in (e, e - 2):
                witness, counts, line = set_line(name, kind, norm, root, t, None)
                reached.update(branch for branch in STEP7_BRANCHES if counts[branch]
                               and (branch.endswith("drop") or witness.b == 1))
                yield line
        for kind, less, index in STEP7[name]:
            witness, counts, line = set_line(name, kind, *ideals[kind], e - less, index)
            reached.update(branch for branch in STEP7_BRANCHES if counts[branch]
                           and (branch.endswith("drop") or witness.b == 1))
            yield line
        missing = [branch for branch in STEP7_BRANCHES if not reached[branch]]
        if missing:
            raise SystemExit(f"{name}: step 7 not reached: {missing}")
        yield order_line(name)
        yield gaussian_line(name)
    yield from toy_lines()
    yield from recorded_lines()
    yield from paired_lines()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare against the published synthetic fixtures")
    args = parser.parse_args()
    check_kept_target()
    check_residues()
    check_controls()
    check_order()
    check_step_eight()
    zero, four, one = check_sum_modulo_eight()
    path = Path(__file__).resolve().parents[1] / "prism-norm-equation/tests/data/equation.tsv"
    header = ("# set, kind, T, lifted root (2), t, consumed stream hex, =, beta1 (4), beta2 (4), theta (4), d1, d2, b"
              " or the refusal, nonzero counts\n"
              "# toy, order, gaussian or paired, branch or set, limbs, prime, T, U (4), V (4), form (4), t, e, passes,"
              " passes on one generator, consumed stream hex or byte*count, =, the same\n"
              "# paired: with the conditions named before the first slash switched on\n")
    made = header + "\n".join(vector_lines()) + "\n"
    if args.check:
        if path.read_text() != made:
            raise SystemExit("equation.tsv differs from the oracle")
    else:
        path.write_text(made)
    lines = [line for line in made.splitlines() if not line.startswith("#")]
    toys = sum(line.startswith("toy\t") for line in lines)
    orders = sum(line.startswith(("order\t", "gaussian\t")) for line in lines)
    paired = sum(line.startswith("paired\t") for line in lines)
    print(f"{len(lines) - toys - orders - paired} F10 lines at the sets, {orders} of the order, {toys} at toy"
          f" primes and {paired} with a condition switched on; E1–E6 checked on every witness")
    print(f"{zero} candidates with M = 0 modulo 8 and {four} with M = 4 modulo 8 and n even, none accepted;"
          f" {one} accepted in the class of 1, each with n odd and M = 4 modulo 8")


if __name__ == "__main__":
    main()
