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
                           reduce_lattice, symmetric)
from stage3c_oracle import (NAMES, REFUSALS, SETS, challenge_degree, conjugate, exact, gaussian_combination,
                            gaussian_norm, lift, multiply, prime_of, sample_root, shortest_equivalent,
                            stage2, stream_bytes, terminal_pair)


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
    # Equality at the drop threshold is possible even when the generator
    # fails other steps. This tests the local decision alone.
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


def candidate(prime, n, alpha, lattice, x, target, limbs, width, counts):
    """Steps 4 and 5. A refused multiplier can still leave its generator usable."""
    residue = target * pow(alpha[0], -1, n) % n if n > 1 else 0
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


def equation(prime, norm, pair, form, exponent, set_exponent, limbs, width, source, counts,
             pass_cap=400_000, per_generator=20_000):
    """One bounded invocation on a public fixture. The first multiplier shares the draw's pass."""
    if not 4 <= exponent <= set_exponent or width < set_exponent + 2:
        raise Refused("invariant:parameters")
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
            if gcd(multiplier, n) != 1:
                counts["skipped"] += 1
                continue
            m = kept_target(prime, n, exponent, multiplier, coeff_b, generator)
            if m is None:
                counts["step2_drop"] += 1
                break
            if m <= 0:
                counts["m_nonpositive"] += 1
            if lattice is None:
                x = generator[1] * pow(generator[0], -1, n) % n if n > 1 else 0
                lattice = reduce_lattice(n, x, limbs)
            alpha = tuple(multiplier * k for k in generator)
            gammas = candidate(prime, n, alpha, lattice, x, m, limbs, width, counts)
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
            if gcd(generator[0], generator[1]) != 1 or sum(k*k for k in lattice[2:]) >= isqrt(prime):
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
    def recorded(coefficients):
        return Bytes(b"".join((k + (1 << 17)).to_bytes(3, "little") for k in coefficients))
    for exponent in (3, 6):
        empty = Bytes(b"")
        try:
            equation(prime, norm, (u, v), form, exponent, t, 2, 64, empty, Counter())
        except Refused as error:
            assert error.args == ("invariant:parameters",) and empty.used == 0
        else:
            raise AssertionError("invalid exponent accepted")
    # With β₁ = 1 and β₂ = j the first five identities hold and θ = j
    # is integral. Each variant below first violates its named identity.
    identity, j = (2, 0, 0, 0), (0, 0, 2, 0)
    integral = Witness(identity, j, j, 1, 31, 0)
    four = (8, 0, 0, 0)
    cases = (("E1", replace(integral, first=(1, 0, 0, 0))),
             ("E2", replace(integral, d1=3)),
             ("E3", replace(integral, b=1)),
             ("E4", Witness(four, four, (32, 0, 0, 0), 16, 16, 0)),
             ("E5", replace(integral, theta=identity)),
             ("E6", integral))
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


def vector_lines():
    """All inputs here are published synthetic fixtures. The stream field contains just the consumed bytes."""
    for name in NAMES:
        e = SETS[name][1]
        for kind, norm, root in public_ideals(name):
            for t in (e, e - 2):
                label = f"shekyl-prism stage 3d/{name}/{kind}/{t}"
                source = Bytes(shake_256(label.encode("ascii")).digest(1 << 20))
                witness, counts = fixture(name, norm, root, t, source)
                payload = [name, kind, hex(norm), *map(hex, root), str(t), source.data[:source.used].hex(), "="]
                output = (*witness.first, *witness.second, *witness.theta, witness.d1, witness.d2, witness.b)
                yield "\t".join(payload + [hex(k) for k in output] +
                                [f"{k}={v}" for k, v in sorted(counts.items())])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare against the published synthetic fixtures")
    args = parser.parse_args()
    check_kept_target()
    check_residues()
    check_controls()
    path = Path(__file__).resolve().parents[1] / "prism-norm-equation/tests/data/equation.tsv"
    header = "# set, kind, T, lifted root (2), t, consumed stream hex, =, beta1 (4), beta2 (4), theta (4), d1, d2, b, nonzero counts\n"
    made = header + "\n".join(vector_lines()) + "\n"
    if args.check:
        if path.read_text() != made:
            raise SystemExit("equation.tsv differs from the oracle")
    else:
        path.write_text(made)
    print(f"{len(made.splitlines()) - 1} public F10 fixtures, E1–E6 checked on each")


if __name__ == "__main__":
    main()
