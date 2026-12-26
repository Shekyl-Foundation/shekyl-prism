#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The oracle of signer stage 3, part 3c, and the committed vectors it writes.

    python3 scripts/stage3c_oracle.py            writes prism-norm-equation/tests/data/ideal.tsv
    python3 scripts/stage3c_oracle.py --check    fails if the committed file differs

It extends scripts/stage3_oracle.py, whose rules it keeps: written from
docs/SIGNER_SPEC.md section 3 and not from the Rust, in Python's unbounded
integers; each function committed before the Rust it checks; a
disagreement recorded in docs/lab/NOTEBOOK.md with the side that was
wrong (3.8). The number theory is part 3b's oracle, imported; the exact
reduction of a Gaussian pair is Stage 2's oracle, scripts/stage2c_oracle.py,
imported.

A line is a name, the parameter set (or `toy` and the prime), the
operands, `=`, the results, separated by tabs; integers and byte streams
as in part 3b's file.

`root`: F7 (3.4). The modulus `ℓ` and the stream; then the root `r₀`, `r₁`,
its lift `x`, `y` to the generic normal form, and the bytes used. Or an
error's name.

`ideals`: O-3.9 (3.4). A toy prime `p` and a prime `ℓ`; then the roots of
the `ℓ + 1` left ideals of norm `ℓ`, each `r₀` then `r₁`, in order. The
ideals are enumerated here as sublattices of `O0` closed under it, with no
use of the root form, and each is then named by the one root whose
generic element it contains.

`norm-d`: O-3.2 (3.5.1). A root's lift `x`, `y` for the set's norm `D`;
then the terminal pair `U`, `V` Stage 2's exact reduction reaches from the
generic pair `(2D, 0, 0, 0)`, `(x, y, 1, 0)`, and the form entries
`F00`, `F22`, `F20`, `F21` of 2.4.3.

`challenge`: a set's challenge scalars `s` and their prime degrees
`q = 2^(2e−5) − s²`, the degrees the `root` lines sample at.

`shortest`: F9 (2.4.2, 3.5.3). With a set's name: an odd norm `T` and the
lift `x`, `y` of a root of an ideal of that norm; then `n`, `g` and `ε` of
the shortest equivalent ideal, computed from the terminal pair of the
exact reduction. `T` is the set's `D`, or a product `N'·q` of the size of
a signing intersection. With `toy`: the prime, the norm, a pair `U`, `V`
and the form `F00`, `F22`, `F20`, `F21`; then `n`, `g`, `ε`, or
`invariant` where a division is inexact, `ε` is no unit, the form is not
the pair's, or `n` is above `⌊√(p/2)⌋`.

Standard library only.
"""

import argparse
import itertools
from fractions import Fraction
from math import isqrt
import os
import sys

import stage2c_oracle as stage2
from stage3_oracle import (SETS, Bytes, Refused, Stream, is_prime, search_prime, show, show_bytes, sqrt_mod,
                           uniform)

NAMES = tuple(SETS)
# The cap of 3.2 on F7's attempts.
CAP_ROOT = 256
# Roots of norm D reduced at each set, for O-3.2.
NORM_D_ROOTS = 48
# O-3.9: the toy primes p, and every prime ℓ that is 3 modulo 4 below this bound.
TOY_PRIMES = (7, 11, 19, 23, 31)
TOY_NORM_BOUND = 20
# The norms at which every sublattice of the index is tried, and not only
# those that contain ℓ·O0.
FULL_ENUMERATION = (3, 7)


HALF_LIMB_BITS = 32


def prime_of(name):
    _, exponent, cofactor, _ = SETS[name]
    return (cofactor << exponent) - 1


# F7. A random left ideal of a given prime norm, as its root.


def sample_root(modulus, prime, source, limbs, attempts=CAP_ROOT):
    """3.4: `(r₀, r₁)` in `[0, ℓ)²` with `r₀² + r₁² + p ≡ 0` modulo `ℓ`.

    Each attempt draws `⌈b(ℓ − 1)/8⌉` bytes and one more, whatever follows.
    """
    if modulus < 3 or modulus % 4 != 3 or modulus == prime:
        raise Refused("modulus")
    # The modular product takes a modulus of at most half the width (2.1.4).
    if modulus.bit_length() > HALF_LIMB_BITS * limbs:
        raise Refused("modulus")
    bits = (modulus - 1).bit_length()
    count = (bits + 7) // 8
    for _ in range(attempts):
        y = int.from_bytes(source.fill(count), "little") & ((1 << bits) - 1)
        sigma = source.fill(1)[0] & 1
        if y >= modulus:
            continue
        a = (-prime - y * y) % modulus
        if a == 0:
            if sigma:
                continue
            x = 0
        else:
            root = sqrt_mod(a, modulus, limbs)
            if root is None:
                continue
            x = modulus - root if sigma else root
        if (x * x + y * y + prime) % modulus:
            raise Refused("invariant")
        return (x, y)
    raise Refused("exhausted:root")


def lift(root, modulus, prime):
    """3.4: the root of the generic normal form, `x` even and `y` odd in `[0, 2ℓ)`."""
    x = root[0] if root[0] % 2 == 0 else root[0] + modulus
    y = root[1] if root[1] % 2 == 1 else root[1] + modulus
    assert 0 <= x < 2 * modulus and 0 <= y < 2 * modulus
    assert (x * x + y * y + prime) % (4 * modulus) == 0
    return (x, y)


def stream_bytes(modulus, *label, attempts=None):
    """A fixed stream of a few attempts: 64 of a short modulus, 12 of a long one, unless told.

    A call given it succeeds, or the source refuses when it runs out; the
    line records which.
    """
    count = ((modulus - 1).bit_length() + 7) // 8 + 1
    return Stream("root", *label).octets((attempts or (64 if count <= 17 else 12)) * count)


def challenge(name, index):
    """A scalar `s`, odd, and its prime degree `q = 2^(2e−5) − s²`, as a signature's challenge gives (2.1.4)."""
    _, exponent, _, _ = SETS[name]
    stream = Stream("degree", name, index)
    while True:
        s = stream.bits(exponent - 4) | 1
        q = (1 << (2 * exponent - 5)) - s * s
        if q > 0 and is_prime(q):
            return s, q


def challenge_degree(name, index):
    return challenge(name, index)[1]


CHALLENGES = 3


def challenge_lines(name):
    """The scalars of the degrees the `root` lines of a set use, for a test that needs the scalar."""
    return [["challenge", name, str(index), "="] + [show(value) for value in challenge(name, index)]
            for index in range(CHALLENGES)]


def root_line(tag, modulus, prime, data, limbs):
    source = Bytes(data)
    try:
        root = sample_root(modulus, prime, source, limbs)
        results = [show(value) for value in (*root, *lift(root, modulus, prime))] + [str(source.used)]
    except Refused as refusal:
        results = [refusal.args[0]]
    return ["root", tag, show(modulus), show(prime), show_bytes(data), "="] + results


def root_lines_small():
    """One and two limbs: toy and small primes, every refusal, and the coin on x = 0."""
    lines = []
    for limbs, moduli in ((1, (3, 7, 11, 19, 23, 31, 43, 1031, 65543, 4294967291)),
                          (2, (3, 1031, 4294967291, 18446744073709551427))):
        for prime in (7, 11, 19, 23, 1019, 2147483647):
            for modulus in moduli:
                count = ((modulus - 1).bit_length() + 7) // 8 + 1
                for index in range(3):
                    lines.append(root_line(str(limbs), modulus, prime,
                                           stream_bytes(modulus, limbs, prime, index), limbs))
                # The cap: 256 attempts of a `y` at or above the modulus, where the mask leaves one.
                if modulus & (modulus + 1):
                    lines.append(root_line(str(limbs), modulus, prime, [(0xff, CAP_ROOT * count)], limbs))
                    lines.append(root_line(str(limbs), modulus, prime, [(0xff, CAP_ROOT * count - 1)], limbs))
                    last = stream_bytes(modulus, limbs, prime, "last")
                    lines.append(root_line(str(limbs), modulus, prime,
                                           [(0xff, (CAP_ROOT - 1) * count), last[:16 * count]], limbs))
                # The source refuses before the second draw of the first attempt.
                lines.append(root_line(str(limbs), modulus, prime, bytes(count - 1), limbs))
                lines.append(root_line(str(limbs), modulus, prime, b"", limbs))
        # Refused moduli: 1 modulo 4, even, below 3, negative, and the prime itself.
        for modulus, prime in ((5, 7), (13, 7), (8, 7), (2, 7), (1, 7), (0, 7), (-7, 11), (9, 7), (7, 7),
                               (11, 11), (1019, 1019)):
            lines.append(root_line(str(limbs), modulus, prime, bytes(64), limbs))
        # One bit longer than half the width, refused before any draw.
        lines.append(root_line(str(limbs), (1 << (HALF_LIMB_BITS * limbs)) + 3, 7, bytes(64), limbs))
    # x = 0: −p is a square `y²` modulo ℓ. Both coins, at every such `y`.
    for prime, modulus in ((7, 11), (7, 23), (19, 23), (11, 3), (23, 3), (31, 43)):
        for y in range(modulus):
            if (y * y + prime) % modulus == 0:
                for coin in (0, 1):
                    lines.append(root_line("1", modulus, prime, bytes([y, coin]), 1))
                    lines.append(root_line("1", modulus, prime, bytes([y, coin]) + bytes(64), 1))
    return lines


def root_lines(name):
    """A set's general width: the norm D and challenge degrees, and the cap at each."""
    limbs, _, _, norm = SETS[name]
    prime = prime_of(name)
    lines = []
    for modulus in [norm] + [challenge_degree(name, index) for index in range(CHALLENGES)]:
        count = ((modulus - 1).bit_length() + 7) // 8 + 1
        for index in range(8):
            lines.append(root_line(str(limbs), modulus, prime, stream_bytes(modulus, name, index), limbs))
        lines.append(root_line(str(limbs), modulus, prime, [(0xff, CAP_ROOT * count)], limbs))
        lines.append(root_line(str(limbs), modulus, prime, [(0xff, CAP_ROOT * count - 1)], limbs))
        lines.append(root_line(str(limbs), modulus, prime, bytes(count), limbs))
    lines.append(root_line(str(limbs), prime, prime, bytes(64), limbs))
    lines.append(root_line(str(limbs), norm + 2, prime, bytes(64), limbs))
    lines.append(root_line(str(limbs), (1 << (HALF_LIMB_BITS * limbs)) + 3, prime, bytes(64), limbs))
    return lines


# The order O0 and its left ideals, as lattices, with no use of the root form.
#
# An element of O0 is (a + b·i + c·j + d·k)/2 with numerators (a, b, c, d),
# a ≡ d and b ≡ c modulo 2 (2.2.2). Its coordinates in the basis
# 1, i, H = (i + j)/2, (1 + k)/2 are ((a − d)/2, (b − c)/2, c, d), and a
# sublattice of O0 is a sublattice of Z⁴ in those coordinates.

ORDER_BASIS = ((2, 0, 0, 0), (0, 2, 0, 0), (0, 1, 1, 0), (1, 0, 0, 1))


def multiply(prime, left, right):
    """The numerators of the product of two elements given by their numerators.

    From i² = −1, j² = −p, k = ij: so ji = −k, ik = −j, ki = j, jk = p·i,
    kj = −p·i and k² = −p. The product of the two halves is a quarter of
    the product of the numerators, which is half of what is returned.
    """
    a, b, c, d = left
    e, f, g, h = right
    product = (a * e - b * f - prime * (c * g + d * h),
               a * f + b * e + prime * (c * h - d * g),
               a * g + c * e - b * h + d * f,
               a * h + d * e + b * g - c * f)
    assert all(value % 2 == 0 for value in product), "not both in the order"
    return tuple(value // 2 for value in product)


def coordinates(numerators):
    a, b, c, d = numerators
    assert (a - d) % 2 == 0 and (b - c) % 2 == 0, "not in the order"
    return ((a - d) // 2, (b - c) // 2, c, d)


def numerators(coordinate):
    return tuple(sum(c * basis[row] for c, basis in zip(coordinate, ORDER_BASIS)) for row in range(4))


def left_actions(prime):
    """For each element of the order's basis, the matrix of left multiplication by it, by columns."""
    return [[coordinates(multiply(prime, generator, column)) for column in ORDER_BASIS]
            for generator in ORDER_BASIS]


def apply(action, vector):
    return tuple(sum(action[column][row] * vector[column] for column in range(4)) for row in range(4))


def hnf_contains(columns, vector):
    """Whether `vector` is in the lattice of an upper-triangular column basis with positive diagonal."""
    rest = list(vector)
    for index in (3, 2, 1, 0):
        quotient, remainder = divmod(rest[index], columns[index][index])
        if remainder:
            return False
        for row in range(index + 1):
            rest[row] -= quotient * columns[index][row]
    return True


def sublattices(index):
    """Every sublattice of Z⁴ of this index, once, as its upper-triangular column basis."""
    for d0 in range(1, index + 1):
        if index % d0:
            continue
        for d1 in range(1, index // d0 + 1):
            if (index // d0) % d1:
                continue
            for d2 in range(1, index // (d0 * d1) + 1):
                if (index // (d0 * d1)) % d2:
                    continue
                d3 = index // (d0 * d1 * d2)
                for above in itertools.product(range(d0), range(d0), range(d1), range(d0), range(d1), range(d2)):
                    yield ((d0, 0, 0, 0), (above[0], d1, 0, 0), (above[1], above[2], d2, 0),
                           (above[3], above[4], above[5], d3))


def closed_sublattices(prime, index):
    """The sublattices of O0 of this index that are closed under left multiplication by O0."""
    actions = left_actions(prime)
    return [basis for basis in sublattices(index)
            if all(hnf_contains(basis, apply(action, column)) for action in actions for column in basis)]


def planes(modulus):
    """Every plane of the space of dimension 4 over the field of `modulus` elements, by a reduced basis."""
    for first, second in itertools.combinations(range(4), 2):
        free_first = [column for column in range(first + 1, 4) if column != second]
        free_second = list(range(second + 1, 4))
        for values in itertools.product(range(modulus), repeat=len(free_first) + len(free_second)):
            u = [0, 0, 0, 0]
            v = [0, 0, 0, 0]
            u[first] = 1
            v[second] = 1
            for column, value in zip(free_first, values):
                u[column] = value
            for column, value in zip(free_second, values[len(free_first):]):
                v[column] = value
            yield (first, second, tuple(u), tuple(v))


def plane_contains(modulus, plane, vector):
    first, second, u, v = plane
    return all((vector[row] - vector[first] * u[row] - vector[second] * v[row]) % modulus == 0
               for row in range(4))


def closed_planes(prime, modulus):
    """The lattices between ℓ·O0 and O0 of index ℓ² that are closed under O0, each as a plane modulo ℓ."""
    actions = left_actions(prime)
    return [plane for plane in planes(modulus)
            if all(plane_contains(modulus, plane, apply(action, vector))
                   for action in actions for vector in plane[2:])]


def roots_of(prime, modulus, contains):
    """The roots `r` whose generic element `(x + y·i + j)/2` is in the lattice `contains` tests."""
    found = []
    for r0 in range(modulus):
        for r1 in range(modulus):
            if (r0 * r0 + r1 * r1 + prime) % modulus == 0:
                x, y = lift((r0, r1), modulus, prime)
                if contains(coordinates((x, y, 1, 0))):
                    found.append((r0, r1))
    return found


def ideal_roots(prime, modulus):
    """The root of each left ideal of norm ℓ, the ideals enumerated as lattices. Sorted.

    Fails unless each ideal contains the generic element of exactly one
    root, which is 2.2.2's "every ideal of norm ℓ is generic" at this size.
    """
    ideals = closed_planes(prime, modulus)
    assert len(ideals) == modulus + 1, (prime, modulus, len(ideals))
    roots = []
    for plane in ideals:
        mine = roots_of(prime, modulus, lambda vector, plane=plane: plane_contains(modulus, plane, vector))
        assert len(mine) == 1, (prime, modulus, mine)
        roots += mine
    assert len(set(roots)) == modulus + 1
    return sorted(roots)


def toy_norms(prime):
    return [modulus for modulus in range(3, TOY_NORM_BOUND, 4) if is_prime(modulus) and modulus != prime]


def ideals_lines():
    lines = []
    for prime in TOY_PRIMES:
        for modulus in toy_norms(prime):
            roots = ideal_roots(prime, modulus)
            lines.append(["ideals", "toy", show(prime), show(modulus), "="]
                         + [show(value) for root in roots for value in root])
    return lines


def every_pair(prime, modulus):
    """Steps 3 and 4 of 3.4 on every pair `(y, σ)` with `y` below `ℓ`: the roots produced, and the failures."""
    produced, failed = [], 0
    for y in range(modulus):
        for coin in (0, 1):
            try:
                produced.append(sample_root(modulus, prime, Bytes(bytes([y, coin])), 1, attempts=1))
            except Refused as refusal:
                assert refusal.args[0] == "exhausted:root"
                failed += 1
    return produced, failed


# O-3.2. Stage 2's exact reduction of the generic pair of an ideal of norm D.


def terminal_pair(prime, norm, lifted):
    """The pair and form the exact step ends at, from the generic pair of 2.2.2."""
    u, v = stage2.reduce_exact(prime, (2 * norm, 0, 0, 0), (lifted[0], lifted[1], 1, 0))
    form = stage2.norm_form(prime, stage2.columns(u, v), norm)
    return u, v, (form[0][0], form[2][2], form[2][0], form[2][1])


def norm_d_lines(name):
    limbs, _, _, norm = SETS[name]
    prime = prime_of(name)
    lines = []
    for index in range(NORM_D_ROOTS):
        root = sample_root(norm, prime, Bytes(stream_bytes(norm, name, "norm-d", index, attempts=64)), limbs)
        lifted = lift(root, norm, prime)
        u, v, form = terminal_pair(prime, norm, lifted)
        lines.append(["norm-d", name, show(lifted[0]), show(lifted[1]), "="]
                     + [show(value) for value in (*u, *v, *form)])
    return lines


# F9. The shortest equivalent ideal (2.4.2, 3.5.3).

UNITS = ((1, 0), (0, 1), (-1, 0), (0, -1))


def exact(value, divisor):
    quotient, remainder = divmod(value, divisor)
    if remainder:
        raise Refused("invariant")
    return quotient


def hermitian(prime, v, u):
    """`D(V, U) + D(V, JU)·i`, as its two components."""
    return stage2.inner(prime, v, u), stage2.inner(prime, v, stage2.times_i(u))


def gaussian_determinant(u, v):
    """`det(U, V) = u₁·v₂ − v₁·u₂` with `U = u₁ + u₂·j`, as its two components."""
    a, b, c, d = u
    e, f, g, h = v
    return (a * g - b * h - (e * c - f * d), a * h + b * g - (e * d + f * c))


def statement(prime, norm, u, v):
    """2.4.2 for any Gaussian pair of an ideal of norm `T`: `A'`, `g` and `ε`.

    The ideal `I·conj(U/2)/T` has the pair `(A', 0, 0, 0)`, `(g, ε)` and
    norm `A'/2`. Every division is exact and `ε` is a unit, or the pair is
    not a pair of an ideal of that norm.
    """
    first = exact(stage2.inner(prime, u, u), 2 * norm)
    g = tuple(exact(value, 2 * norm) for value in hermitian(prime, v, u))
    unit = tuple(exact(value, 2 * norm) for value in gaussian_determinant(u, v))
    if unit not in UNITS or first % 2:
        raise Refused("invariant")
    return first, g, unit


def pair_form(prime, norm, u, v):
    """The form of a pair of an ideal of norm `T`, from the pair: `F00, F22, F20, F21`, and `ε`."""
    first, g, unit = statement(prime, norm, u, v)
    second = exact(stage2.inner(prime, v, v), 4 * norm)
    return (first // 2, second, *g), unit


def terminal_form(form):
    """The terminal state of 2.3 on a form: ordered, and both entries of `g` in `[−n, n)`."""
    n, second, a, b = form
    return n <= second and -n <= a < n and -n <= b < n


def shortest_equivalent(prime, norm, u, v, form):
    """F9: `n`, `g`, `ε` from a terminal pair and its form, which must be the pair's."""
    found, unit = pair_form(prime, norm, u, v)
    if found != tuple(form):
        raise Refused("invariant")
    n = found[0]
    # 3.5.3: n ≤ ⌊√(p/2)⌋, which is 2n² ≤ p.
    if 2 * n * n > prime:
        raise Refused("invariant")
    # 3.5.3: the pair is terminal (2.3, on the form), so `J`'s pair is.
    if not terminal_form(found):
        raise Refused("invariant")
    return n, found[2:], unit


def conjugate(vector):
    a, b, c, d = vector
    return (a, -b, -c, -d)


def inverse(basis):
    """The inverse of the matrix whose columns are `basis`, in exact fractions, by rows. None if singular."""
    size = len(basis)
    rows = [[Fraction(basis[column][row]) for column in range(size)]
            + [Fraction(int(row == column)) for column in range(size)] for row in range(size)]
    for column in range(size):
        pivot = next((row for row in range(column, size) if rows[row][column]), None)
        if pivot is None:
            return None
        rows[column], rows[pivot] = rows[pivot], rows[column]
        rows[column] = [value / rows[column][column] for value in rows[column]]
        for row in range(size):
            if row != column and rows[row][column]:
                factor = rows[row][column]
                rows[row] = [value - factor * other for value, other in zip(rows[row], rows[column])]
    return [row[size:] for row in rows]


def contains(inverted, vector):
    """A vector is in the lattice: its coordinates on the basis are integers."""
    return all(sum(entry * value for entry, value in zip(row, vector)).denominator == 1 for row in inverted)


def same_lattice(left, right):
    """Two bases by columns span one lattice: each vector of each is in the other."""
    left_inverse, right_inverse = inverse(left), inverse(right)
    return (left_inverse is not None and right_inverse is not None
            and all(contains(left_inverse, vector) for vector in right)
            and all(contains(right_inverse, vector) for vector in left))


def is_left_ideal(prime, basis, norm):
    """A lattice of numerators is a left ideal of `O0` of this norm: in the order, closed, of index `norm²`."""
    inverted = inverse(basis)
    in_order = all((v[0] - v[3]) % 2 == 0 and (v[1] - v[2]) % 2 == 0 for v in basis)
    return (inverted is not None and in_order and abs(stage2.determinant(basis)) == 4 * norm * norm
            and all(contains(inverted, multiply(prime, generator, vector))
                    for generator in ORDER_BASIS for vector in basis))


def right_multiple(prime, norm, basis, u):
    """A basis of `I·conj(U/2)/T`, computed as a product of lattices, with no use of the statement."""
    images = []
    for vector in basis:
        product = multiply(prime, vector, conjugate(u))
        images.append(tuple(exact(value, norm) for value in product))
    return tuple(images)


def is_terminal(prime, u, v):
    """The terminal state of 2.3: ordered, size-reduced half-up on both components, a fixed point of the step."""
    first = stage2.inner(prime, u, u)
    if first > stage2.inner(prime, v, v):
        return False
    for vector in (u, stage2.times_i(u)):
        twice = 2 * stage2.inner(prime, vector, v)
        if not -first <= twice < first:
            return False
    return stage2.reduce_exact(prime, u, v) == (u, v)


def generic_roots(prime, norm):
    """Every root of the generic normal form of an odd norm: `x` even, `y` odd, below `2T`, `x² + y² + p ≡ 0` mod `4T`."""
    return [(x, y) for x in range(0, 2 * norm, 2) for y in range(1, 2 * norm, 2)
            if (x * x + y * y + prime) % (4 * norm) == 0]


def attains_minima(prime, u, v):
    """3.5.1's lemma by enumeration: no lattice vector is shorter than `U`, and none outside `Z[i]·U` is shorter than `V`.

    Every lattice vector of norm below `N4(V)` is tried, by its integer
    coordinates `c` on the columns `U, JU, V, JV`. With `G` the Gram
    matrix of the columns, `cᵢ² ≤ (G⁻¹)ᵢᵢ·(cᵀ·G·c)` by the Cauchy–Schwarz
    inequality in the form `G`, so a vector of norm below `N4(V)` has
    `|cᵢ| ≤ √((G⁻¹)ᵢᵢ·N4(V))`: the box walked is that one, and the bound
    uses nothing of the lemma. So the successive minima are `N4(U)` twice
    and `N4(V)` twice, attained by `U`, `JU`, `V`, `JV`.
    """
    basis = stage2.columns(u, v)
    first, second = stage2.inner(prime, u, u), stage2.inner(prime, v, v)
    gram = [[stage2.inner(prime, x, y) for y in basis] for x in basis]
    dual = inverse(gram)
    limits = [isqrt(int(dual[index][index] * second)) + 1 for index in range(4)]
    for c in itertools.product(*(range(-limit, limit + 1) for limit in limits)):
        if not any(c):
            continue
        vector = stage2.combine(basis, c)
        size = stage2.inner(prime, vector, vector)
        # Shorter than U, or shorter than V and not a Gaussian multiple of U.
        if size < first or (size < second and (c[2] or c[3])):
            return False
    return True


# Changes of a Gaussian pair, rows `(a, b)` then `(c, d)`, of determinant a
# unit: shears each way by a unit and by larger Gaussian integers, their
# products, a rotation, coefficients at the edge of F8's box, and three
# of determinant `i`, `−1` and `−i`, which turn `ε`. That `a·d − b·c` is a
# unit is asserted where they are used.
CHANGES = (
    ((1, 0), (1, 0), (0, 0), (1, 0)),
    ((1, 0), (0, 1), (0, 0), (1, 0)),
    ((1, 0), (0, 0), (-1, 0), (1, 0)),
    ((1, 0), (0, 0), (0, -1), (1, 0)),
    ((1, 0), (2, -3), (0, 0), (1, 0)),
    ((1, 0), (0, 0), (-5, 2), (1, 0)),
    ((2, 1), (1, 1), (1, 0), (1, 0)),
    ((0, 0), (1, 0), (-1, 0), (0, 0)),
    ((1, 1), (1, 0), (1, 0), (1, -1)),
    ((3, 2), (2, -1), (4, 1), (2, -2)),
    ((0, 1), (0, 0), (7, -4), (0, -1)),
    ((64, -63), (1, 0), (-1, 0), (0, 0)),
    ((1, 0), (0, 0), (63, -64), (1, 0)),
    ((1, 0), (0, 0), (0, 0), (0, 1)),
    ((0, -1), (3, 1), (0, 0), (0, -1)),
    ((2, 1), (1, 1), (0, -1), (0, -1)),
)


def gaussian_times(left, right):
    return (left[0] * right[0] - left[1] * right[1], left[0] * right[1] + left[1] * right[0])


def gaussian_combination(u, v, a, b):
    """`a·U + b·V` for Gaussian integers `a`, `b`: their components on `U`, `JU`, `V`, `JV`."""
    return stage2.combine(stage2.columns(u, v), (a[0], a[1], b[0], b[1]))


# F8. The equivalent ideal of small prime norm (3.5.2).

BOX = 64
CAP_BOX = 65536
CAP_GAUSS = 32


def gaussian_norm(value):
    return value[0] * value[0] + value[1] * value[1]


def gaussian_nearest(numerator, denominator):
    """The Gaussian integer nearest `numerator/denominator`, each component rounded to nearest and a half up."""
    size = gaussian_norm(denominator)
    scaled = gaussian_times(numerator, (denominator[0], -denominator[1]))
    return tuple((2 * part + size) // (2 * size) for part in scaled)


def gaussian_minus(left, right):
    return (left[0] - right[0], left[1] - right[1])


def complete(a, b, steps=CAP_GAUSS):
    """3.5.2, step 3: `(c, d)` with `a·d − b·c = 1`, or None when `gcd(a, b)` is not a unit. And the steps taken.

    Euclid's algorithm in `Z[i]` with the nearest quotient, carrying the
    two cofactors: at every step `r = s·a + t·b`.
    """
    r0, s0, t0 = a, (1, 0), (0, 0)
    r1, s1, t1 = b, (0, 0), (1, 0)
    taken = 0
    while r1 != (0, 0):
        if taken == steps:
            raise Refused("exhausted:gauss")
        taken += 1
        q = gaussian_nearest(r0, r1)
        r0, r1 = r1, gaussian_minus(r0, gaussian_times(q, r1))
        s0, s1 = s1, gaussian_minus(s0, gaussian_times(q, s1))
        t0, t1 = t1, gaussian_minus(t0, gaussian_times(q, t1))
    if r0 not in UNITS:
        return None, taken
    # 1/r₀ is conj(r₀) for a unit. (s₀/r₀)·a + (t₀/r₀)·b = 1, so d = s₀/r₀ and c = −t₀/r₀.
    inverse_unit = (r0[0], -r0[1])
    d = gaussian_times(s0, inverse_unit)
    c = gaussian_times((-t0[0], -t0[1]), inverse_unit)
    return (c, d), taken


def divides(divisor, value):
    """A Gaussian integer divides another, by the norm and one exact division."""
    scaled = gaussian_times(value, (divisor[0], -divisor[1]))
    size = gaussian_norm(divisor)
    return scaled[0] % size == 0 and scaled[1] % size == 0


def coprime_by_search(a, b):
    """`gcd(a, b)` is a unit, with no use of Euclid: no Gaussian integer of norm above 1 divides both."""
    if a == (0, 0) and b == (0, 0):
        return False
    reach = isqrt(max(gaussian_norm(a), gaussian_norm(b)))
    return not any(divides((x, y), a) and divides((x, y), b)
                   for x in range(-reach, reach + 1) for y in range(-reach, reach + 1) if x * x + y * y > 1)


COMPLETE_BOX = 5
COMPLETE_EDGE = 192


def check_complete():
    """Step 3 on every `(a, b)` of a small box, and on a sample at the edge of F8's. Returns what it reports.

    The completion has determinant 1 exactly when the search finds no
    common divisor, its entries are within the 8 bits the width table
    takes, and the steps stay under the cap.
    """
    counts = dict(pairs=0, coprime=0, steps=0, entry=0)

    def one(a, b):
        found, taken = complete(a, b)
        counts["pairs"] += 1
        counts["steps"] = max(counts["steps"], taken)
        assert (found is not None) == coprime_by_search(a, b), (a, b)
        if found is None:
            return
        c, d = found
        assert gaussian_minus(gaussian_times(a, d), gaussian_times(b, c)) == (1, 0), (a, b)
        counts["coprime"] += 1
        counts["entry"] = max(counts["entry"], *(abs(part) for part in (*c, *d)))

    reach = range(-COMPLETE_BOX, COMPLETE_BOX + 1)
    for a in itertools.product(reach, reach):
        for b in itertools.product(reach, reach):
            one(a, b)
    stream = Stream("complete", "edge")
    for _ in range(COMPLETE_EDGE):
        parts = [BOX - stream.bits(2) if stream.bits(1) else stream.bits(2) - BOX for _ in range(4)]
        one((parts[0], parts[1]), (parts[2], parts[3]))
    return counts


def complete_lines():
    """Pairs for the Rust: the corners of F8's box, a sample of its edge, and small ones of each kind."""
    pairs = [((BOX, BOX), (BOX, BOX)), ((BOX, -BOX), (-BOX, BOX - 1)), ((BOX, BOX - 1), (BOX - 1, BOX)),
             ((0, 0), (0, 0)), ((1, 0), (0, 0)), ((0, 0), (0, -1)), ((2, 0), (0, 0)), ((0, 0), (1, 1)),
             ((3, 0), (0, 3)), ((2, 1), (1, 3)), ((5, 0), (2, 1)), ((7, 3), (4, -5)), ((-64, 1), (1, 64))]
    stream = Stream("complete", "lines")
    for _ in range(24):
        parts = [stream.bits(7) - BOX for _ in range(4)]
        pairs.append(((parts[0], parts[1]), (parts[2], parts[3])))
    lines = []
    for a, b in pairs:
        found, _ = complete(a, b)
        results = ["none"] if found is None else [show(part) for part in (*found[0], *found[1])]
        lines.append(["complete", "toy", *(show(part) for part in (*a, *b)), "="] + results)
    return lines


def form_value(form, coefficients):
    """`cᵀ·F·c` for the form of 2.4.3 on the columns `U, JU, V, JV`, from its four entries `F00, F22, F20, F21`."""
    f00, f22, f20, f21 = form
    c0, c1, c2, c3 = coefficients
    return (f00 * (c0 * c0 + c1 * c1) + f22 * (c2 * c2 + c3 * c3)
            + f20 * (c0 * c2 + c1 * c3) + f21 * (c1 * c2 - c0 * c3))


def candidate(prime, norm, u, v, form, bound_bits, coefficients):
    """3.5.2, steps 2 to 4, for one candidate: `N'`, the root of `I·conj(β)/T`, and `2β`. Or the refusal's name."""
    a, b = tuple(coefficients[:2]), tuple(coefficients[2:])
    value = form_value(form, coefficients)
    if value % 2 == 0:
        raise Refused("even")
    if value >= 1 << bound_bits:
        raise Refused("above")
    if not is_prime(value):
        raise Refused("composite")
    found, _ = complete(a, b)
    if found is None:
        raise Refused("coprime")
    first = gaussian_combination(u, v, a, b)
    second = gaussian_combination(u, v, *found)
    pivot, g, unit = statement(prime, norm, first, second)
    if pivot != 2 * value:
        raise Refused("invariant")
    # conj(ε)·g, reduced into [0, 2N')².
    x = (unit[0] * g[0] + unit[1] * g[1]) % pivot
    y = (unit[0] * g[1] - unit[1] * g[0]) % pivot
    return value, (x, y), first


def admitted(prime, norm, root, bound_bits):
    """What admission asks of an ideal offered by its norm and root (2.2.3): that the root is one for the
    prime, A2, and A11 on its terminal pair.

    The other checks hold for every ideal's normal form and terminal pair.
    Returns the verdict, and the pair and form.
    """
    x, y = root
    if x % 2 or not y % 2 or (x * x + y * y + prime) % (4 * norm):
        # No root of a generic normal form for this prime: no ideal is offered.
        return False, None
    u, v, form = terminal_pair(prime, norm, root)
    guarded = stage2.inner(prime, v, v) ** 2 <= prime * (1024 * norm) ** 2
    return norm < 1 << bound_bits and guarded, (u, v, form)


REFUSALS = ("even", "above", "composite", "coprime")
GUARD = 1024


def guarded(prime, form):
    """A11 on a class, from its reduced form: `N4(V) = 4·N·F22`, so the guard is `F22² ≤ 2¹⁶·p` at every norm."""
    return 16 * form[1] * form[1] <= prime * GUARD * GUARD


def held_input(prime, norm, u, v, form):
    """F8's test of its input, before anything else: the form is the pair's, and the pair is terminal.

    The same two tests F9 makes of the same input, without F9's bound on
    the least norm. Each failure has its name.
    """
    try:
        found, _ = pair_form(prime, norm, u, v)
    except Refused:
        raise Refused("invariant:input-pair") from None
    if found != tuple(form):
        raise Refused("invariant:input-form")
    if not terminal_form(found):
        raise Refused("invariant:input-terminal")


def small_prime_equivalent(prime, norm, u, v, form, bound_bits, source, cap=CAP_BOX, set_prime=None):
    """F8 (3.5.2): candidates from the box until one is admitted. Four draws of F1 each, in the order `Re a, Im a, Re b, Im b`.

    Before any draw the input is tested (`held_input`), and then its
    form is held to admission's guard: a class outside it is refused as
    `class`. Nothing is drawn before either. After that an offered
    candidate that admission refuses is an invariant, and the call ends
    there. `set_prime` is the prime admission holds, when the caller's
    is another.

    Returns the candidates drawn, the refusals by kind, the coefficients,
    `N'`, the root, `2β`, and the admitted ideal's terminal pair and form.
    """
    held_input(prime, norm, u, v, form)
    if not guarded(prime, form):
        raise Refused("class")
    refused = dict.fromkeys(REFUSALS, 0)
    for drawn in range(1, cap + 1):
        coefficients = tuple(uniform(2 * BOX + 1, source) - BOX for _ in range(4))
        try:
            value, root, element = candidate(prime, norm, u, v, form, bound_bits, coefficients)
        except Refused as refusal:
            if refusal.args[0] not in REFUSALS:
                raise
            refused[refusal.args[0]] += 1
            continue
        verdict, reduced = admitted(set_prime or prime, value, root, bound_bits)
        if not verdict:
            raise Refused("invariant:admission")
        return drawn, refused, coefficients, value, root, element, reduced
    raise Refused("exhausted:box")


CANDIDATES_EACH = 24
# At toy size no norm reaches a set's `2^B`. The test of Q4 is given a
# bound that does bite, on every other ideal.
TOY_BOUND_BITS = (64, 7)


def toy_coefficients(index):
    """Coefficients for a toy ideal: the first few are small, the rest from the whole box."""
    stream = Stream("candidate", index)
    small = [tuple(stream.bits(2) - 1 for _ in range(4)) for _ in range(CANDIDATES_EACH // 2)]
    return small + [tuple(stream.below(2 * BOX + 1) - BOX for _ in range(4)) for _ in range(CANDIDATES_EACH // 2)]


def check_candidates():
    """P-a to P-d of 3.5.2 on toy ideals, with the image computed as a product of lattices. Returns what it reports.

    For every toy ideal and each of its coefficient vectors: the form's
    value is `nrd(β)/T` computed from the vector itself; and a candidate
    that is not refused gives a root whose generic form is the lattice
    `I·conj(β)/T`, a left ideal of norm `N'`.
    """
    counts = dict(candidates=0, offered=0, **dict.fromkeys(REFUSALS[:4], 0))
    for index, (prime, norm, _, u, v, form) in enumerate(toy_ideals()):
        basis = stage2.columns(u, v)
        bound_bits = TOY_BOUND_BITS[index % 2]
        for coefficients in toy_coefficients(index):
            counts["candidates"] += 1
            element = gaussian_combination(u, v, coefficients[:2], coefficients[2:])
            assert stage2.inner(prime, element, element) == 4 * norm * form_value(form, coefficients)
            try:
                value, root, twice = candidate(prime, norm, u, v, form, bound_bits, coefficients)
            except Refused as refusal:
                counts[refusal.args[0]] += 1
                continue
            assert twice == element and is_prime(value) and value < 1 << bound_bits
            image = stage2.columns((2 * value, 0, 0, 0), (root[0], root[1], 1, 0))
            assert same_lattice(image, right_multiple(prime, norm, basis, element)), (prime, norm, coefficients)
            assert is_left_ideal(prime, image, value), (prime, norm, coefficients)
            # The reduced form's diagonal is the class's: admission's guard
            # is passed by every ideal of a class or by none.
            image_form = terminal_pair(prime, value, root)[2]
            assert image_form[:2] == form[:2], (prime, norm, coefficients)
            counts["offered"] += 1
    assert all(counts.values()), counts
    return counts


CANDIDATE_LINES_EVERY = 16


def candidate_lines():
    """Toy candidates for the Rust: every sixteenth toy ideal, with each of its coefficient vectors."""
    lines = []
    for index, (prime, norm, _, u, v, form) in enumerate(toy_ideals()):
        if index % CANDIDATE_LINES_EVERY:
            continue
        bound_bits = TOY_BOUND_BITS[(index // CANDIDATE_LINES_EVERY) % 2]
        for coefficients in toy_coefficients(index):
            operands = [show(value) for value in (prime, norm, *u, *v, *form, bound_bits, *coefficients)]
            try:
                value, root, element = candidate(prime, norm, u, v, form, bound_bits, coefficients)
                results = [show(part) for part in (value, *root, *element)]
            except Refused as refusal:
                results = [refusal.args[0]]
            lines.append(["candidate", "toy", *operands, "="] + results)
    kinds = {line[-1] for line in lines if len(line[line.index("=") + 1:]) == 1}
    assert kinds == set(REFUSALS[:4]), kinds
    return lines


TOY_SHORTEST_PRIMES = (3, 7, 11, 19, 23, 31, 43)
TOY_SHORTEST_NORMS = range(1, 20, 2)


TURNED_LINES_EVERY = 64


def turned_lines():
    """Toy candidates on a pair that is not the reducer's: `(Jᵏ·U, V)` for `k` = 1, 2, 3, with its own form.

    Such a pair's determinant over `2T` is the terminal pair's times
    `iᵏ`, so across the lines the unit `ε` of step 4 takes all four
    values and the root uses both of its components. Each offer is held
    to the product of lattices, as in `check_candidates`.
    """
    lines, units, offers = [], set(), 0
    for index, (prime, norm, _, u, v, _) in enumerate(toy_ideals()):
        if index % TURNED_LINES_EVERY:
            continue
        for turns in (1, 2, 3):
            first = u
            for _ in range(turns):
                first = stage2.times_i(first)
            whole = stage2.norm_form(prime, stage2.columns(first, v), norm)
            form = (whole[0][0], whole[2][2], whole[2][0], whole[2][1])
            units.add(statement(prime, norm, first, v)[2])
            for coefficients in toy_coefficients(index):
                operands = [show(value) for value in (prime, norm, *first, *v, *form, TOY_BOUND_BITS[0], *coefficients)]
                try:
                    value, root, element = candidate(prime, norm, first, v, form, TOY_BOUND_BITS[0], coefficients)
                except Refused as refusal:
                    lines.append(["turned", "toy", *operands, "=", refusal.args[0]])
                    continue
                image = stage2.columns((2 * value, 0, 0, 0), (root[0], root[1], 1, 0))
                basis = stage2.columns(first, v)
                assert same_lattice(image, right_multiple(prime, norm, basis, element)), (prime, norm, coefficients)
                offers += 1
                lines.append(["turned", "toy", *operands, "="] + [show(part) for part in (value, *root, *element)])
    assert len(units) == 4 and offers, (units, offers)
    return lines


def toy_ideals():
    """Every left ideal of every odd norm below 20 at the toy primes that has the generic form, with its terminal pair."""
    for prime in TOY_SHORTEST_PRIMES:
        for norm in TOY_SHORTEST_NORMS:
            for root in generic_roots(prime, norm):
                u, v, form = terminal_pair(prime, norm, root)
                yield prime, norm, root, u, v, form


def check_shortest():
    """D19 on `dev`, and the two lemmas of 3.5 (O-3.8). Returns the counts it reports.

    For every toy ideal: the generic pair spans a left ideal of the norm;
    the statement of 2.4.2 holds on the terminal pair, the image lattice
    computed as a product being the lattice of the stated pair and a left
    ideal of norm `n`; `n` is the least norm of the class and at most
    `⌊√(p/2)⌋`; the terminal pair's columns attain the successive minima;
    the image pair is terminal. For a general pair, each change of
    `CHANGES` applied to the terminal pair: the statement holds, and the root `conj(ε)·g` names the image in the generic form
    when its norm is odd.
    """
    counts = dict(ideals=0, even=0, general=0, general_odd=0, units=set())
    for a, b, c, d in CHANGES:
        ad, bc = gaussian_times(a, d), gaussian_times(b, c)
        assert (ad[0] - bc[0], ad[1] - bc[1]) in UNITS, (a, b, c, d)
    for prime, norm, root, u, v, form in toy_ideals():
        generic = stage2.columns((2 * norm, 0, 0, 0), (root[0], root[1], 1, 0))
        basis = stage2.columns(u, v)
        assert is_left_ideal(prime, generic, norm) and same_lattice(generic, basis), (prime, norm, root)
        n, g, unit = shortest_equivalent(prime, norm, u, v, form)
        image = stage2.columns((2 * n, 0, 0, 0), (g[0], g[1], unit[0], unit[1]))
        assert same_lattice(image, right_multiple(prime, norm, basis, u)), (prime, norm, root)
        assert is_left_ideal(prime, image, n), (prime, norm, root)
        assert attains_minima(prime, u, v), (prime, norm, root)
        assert is_terminal(prime, u, v) and is_terminal(prime, image[0], image[2]), (prime, norm, root)
        assert attains_minima(prime, image[0], image[2]), (prime, norm, root)
        counts["ideals"] += 1
        counts["even"] += n % 2 == 0
        counts["units"].add(unit)
        for a, b, c, d in CHANGES:
            first, second = gaussian_combination(u, v, a, b), gaussian_combination(u, v, c, d)
            pivot, g, unit = statement(prime, norm, first, second)
            image = stage2.columns((pivot, 0, 0, 0), (g[0], g[1], unit[0], unit[1]))
            assert same_lattice(image, right_multiple(prime, norm, basis, first)), (prime, norm, root, a, b)
            assert is_left_ideal(prime, image, pivot // 2), (prime, norm, root, a, b)
            counts["general"] += 1
            counts["units"].add(unit)
            if pivot % 4 == 2:
                # conj(ε)·g, reduced into [0, A')²: the root of the generic form of the image.
                x = (unit[0] * g[0] + unit[1] * g[1]) % pivot
                y = (unit[0] * g[1] - unit[1] * g[0]) % pivot
                assert x % 2 == 0 and y % 2 == 1 and (x * x + y * y + prime) % (2 * pivot) == 0
                assert same_lattice(image, stage2.columns((pivot, 0, 0, 0), (x, y, 1, 0))), (prime, norm, root)
                counts["general_odd"] += 1
    assert counts["units"] == set(UNITS), counts["units"]
    counts["units"] = len(counts["units"])
    return counts


def check_controls():
    """The negative controls of D19: what the statement needs, each dropped once. Returns the counts.

    (a) A lattice of the generic shape whose root does not satisfy the
    congruence is not closed under the order. The statement's own
    divisions (`A'`, `g`, `ε`) never refuse it, since its first vector is
    `2T`: what refuses every one is the second diagonal of the form,
    `N4(V)/(4T)`, which F9 also divides and which for this shape is the
    congruence itself. The counts are reported.
    (d) Every pair of elements of the order in a small box whose
    determinant has norm `4N²` for an integer `N`: the statement holds on
    every one that spans a left ideal of norm `N`, and refuses some that
    do not. It passes others that do not: its divisions are necessary for
    an ideal and are no test of one, which is Stage 2's.
    (b) The lattice `2·Z⟨1, i, j, k⟩` is closed under `i` and `j` and its
    determinant quotient is a unit, but its first entry `A'` is odd: it
    is not a pair of an ideal of `O0` of that norm, and is refused.
    (c) A terminal pair with `U` and `V` exchanged is a pair of the ideal
    and the statement holds on it, but it is not F9's input: `n` is then
    not the least norm, and where it exceeds `⌊√(p/2)⌋` F9 refuses.
    """
    refused = second_only = neither = closed = 0
    for prime in (7, 11):
        for norm in range(1, 10, 2):
            for x in range(0, 2 * norm, 2):
                for y in range(1, 2 * norm, 2):
                    u, v = (2 * norm, 0, 0, 0), (x, y, 1, 0)
                    if is_left_ideal(prime, stage2.columns(u, v), norm):
                        closed += 1
                        statement(prime, norm, u, v)
                        exact(stage2.inner(prime, v, v), 4 * norm)
                        continue
                    try:
                        statement(prime, norm, u, v)
                    except Refused:
                        refused += 1
                        continue
                    if stage2.inner(prime, v, v) % (4 * norm):
                        second_only += 1
                    else:
                        neither += 1
    for prime in (3, 7, 11):
        try:
            statement(prime, 2, (2, 0, 0, 0), (0, 0, 2, 0))
        except Refused:
            pass
        else:
            raise AssertionError("2·O1 passes the statement")
    exchanged = longer = 0
    for prime, norm, root, u, v, form in toy_ideals():
        swapped = (form[1], form[0], form[2], -form[3])
        pivot, g, unit = statement(prime, norm, v, u)
        assert (pivot // 2, g) == (swapped[0], (swapped[2], swapped[3])), (prime, norm, root)
        exchanged += 1
        try:
            shortest_equivalent(prime, norm, v, u, swapped)
        except Refused:
            longer += 1
    assert second_only and closed and longer and not refused and not neither
    boxed = dict(ideal=0, refused=0, passing=0)
    for prime in (7,):
        for u in itertools.product(range(-2, 3), repeat=4):
            if (u[0] - u[3]) % 2 or (u[1] - u[2]) % 2:
                continue
            for v in itertools.product(range(-1, 2), repeat=4):
                if (v[0] - v[3]) % 2 or (v[1] - v[2]) % 2:
                    continue
                size = sum(value * value for value in gaussian_determinant(u, v))
                norm = isqrt(size) // 2
                if size == 0 or 4 * norm * norm != size:
                    continue
                if is_left_ideal(prime, stage2.columns(u, v), norm):
                    statement(prime, norm, u, v)
                    boxed["ideal"] += 1
                    continue
                try:
                    statement(prime, norm, u, v)
                except Refused:
                    boxed["refused"] += 1
                else:
                    boxed["passing"] += 1
    assert boxed["ideal"] and boxed["refused"]
    return dict(generic_closed=closed, generic_not_closed_refused_by_the_second_diagonal=second_only,
                exchanged=exchanged, exchanged_refused=longer, boxed_ideals=boxed["ideal"],
                boxed_not_ideals_refused=boxed["refused"], boxed_not_ideals_passing=boxed["passing"])


def shortest_line(tag, prime, norm, u, v, form):
    try:
        n, g, unit = shortest_equivalent(prime, norm, u, v, form)
        results = [show(value) for value in (n, *g, *unit)]
    except Refused as refusal:
        results = [refusal.args[0]]
    return (["shortest", tag, show(prime), show(norm)] + [show(value) for value in (*u, *v, *form)]
            + ["="] + results)


def toy_shortest_lines():
    """Toy ideals at one-limb sizes: every unit, even and odd `n`, and each refusal."""
    lines = []
    seen = set()
    for prime, norm, root, u, v, form in toy_ideals():
        n, _, unit = shortest_equivalent(prime, norm, u, v, form)
        key = (prime, unit, n % 2)
        if key in seen and norm > 9:
            continue
        seen.add(key)
        lines.append(shortest_line("toy", prime, norm, u, v, form))
    # ε = ±i: the second vector turned by i, with the form that pair has. The ideal is the same.
    for prime, norm, root, u, v, form in list(toy_ideals())[5::97]:
        for turned, entries in ((stage2.times_i(v), (form[0], form[1], -form[3], form[2])),
                                (stage2.times_i(stage2.times_i(stage2.times_i(v))),
                                 (form[0], form[1], form[3], -form[2]))):
            lines.append(shortest_line("toy", prime, norm, u, turned, entries))
    prime, norm, root, u, v, form = next(ideal for ideal in toy_ideals() if ideal[0] == 19 and ideal[1] == 15)
    # Each exact division with a remainder: one coordinate of the pair moved.
    for index in range(4):
        moved = tuple(value + (1 if at == index else 0) for at, value in enumerate(u))
        lines.append(shortest_line("toy", prime, norm, moved, v, form))
        moved = tuple(value + (1 if at == index else 0) for at, value in enumerate(v))
        lines.append(shortest_line("toy", prime, norm, u, moved, form))
    # Another norm than the pair's.
    lines.append(shortest_line("toy", prime, norm + 2, u, v, form))
    lines.append(shortest_line("toy", prime, 3 * norm, u, v, form))
    # The determinant quotient is no unit: V doubled, and V replaced by JU.
    lines.append(shortest_line("toy", prime, norm, u, tuple(2 * value for value in v), form))
    lines.append(shortest_line("toy", prime, norm, u, stage2.times_i(u), form))
    # The form is not the pair's: each entry moved by one.
    for index in range(4):
        moved = tuple(value + (1 if at == index else 0) for at, value in enumerate(form))
        lines.append(shortest_line("toy", prime, norm, u, v, moved))
    # A pair of the ideal that is not terminal, with its own form: n above ⌊√(p/2)⌋.
    exchanged = 0
    for prime, norm, root, u, v, form in toy_ideals():
        swapped = (form[1], form[0], form[2], -form[3])
        if 2 * swapped[0] * swapped[0] > prime and exchanged < 6 and norm > 2 * exchanged:
            lines.append(shortest_line("toy", prime, norm, v, u, swapped))
            exchanged += 1
    assert exchanged == 6
    lines.extend(not_terminal_lines())
    return lines


def not_terminal_lines():
    """Pairs of an ideal, each with its own form, that are not terminal, and the terminal pairs at each edge.

    Every identity of the statement holds on each and `n` is within its
    bound, so the terminal test alone refuses them: the pair exchanged
    when the second norm is within the bound, and `V` moved by `±U` or
    `±JU`, which moves one entry of `g` by `2n`. The edges: `F22 = n`,
    `F20 = −n` and `F21 = −n` are terminal; `F22 = n − 1`, `F20 = n`,
    `F21 = n`, `F20 = −n − 1` and `F21 = −n − 1` are not.
    """
    def moved(u, v, form, sign, turned):
        n, second, a, b = form
        step = stage2.times_i(u) if turned else u
        shifted = tuple(x + sign * y for x, y in zip(v, step, strict=True))
        entry = b if turned else a
        entries = (n, second + sign * entry + n,
                   a + (0 if turned else sign * 2 * n), b + (sign * 2 * n if turned else 0))
        return u, shifted, entries

    wanted = {
        "terminal, F22 = n": lambda prime, n, second, a, b: (None, second == n),
        "terminal, F20 = −n": lambda prime, n, second, a, b: (None, a == -n),
        "terminal, F21 = −n": lambda prime, n, second, a, b: (None, b == -n),
        "exchanged, F22 = n − 1": lambda prime, n, second, a, b: (
            "exchange", second == n + 1 and 2 * second * second <= prime),
        "F20 = n": lambda prime, n, second, a, b: ((1, False), a == -n),
        "F21 = n": lambda prime, n, second, a, b: ((1, True), b == -n),
        "F20 = −n − 1": lambda prime, n, second, a, b: ((-1, False), a == n - 1),
        "F21 = −n − 1": lambda prime, n, second, a, b: ((-1, True), b == n - 1),
        "F20 above": lambda prime, n, second, a, b: ((1, False), a > -n),
        "F21 below": lambda prime, n, second, a, b: ((-1, True), b < n - 1),
    }
    lines, found = [], dict.fromkeys(wanted, 0)
    for prime, norm, root, u, v, form in toy_ideals():
        for name, rule in wanted.items():
            change, applies = rule(prime, *form)
            if not applies or found[name] == 2 or norm < 3:
                continue
            if change is None:
                pair = (u, v, form)
            elif change == "exchange":
                pair = (v, u, (form[1], form[0], form[2], -form[3]))
            else:
                pair = moved(u, v, form, *change)
            # Every identity holds and the bound holds: the terminal test decides.
            first, g, unit = statement(prime, norm, pair[0], pair[1])
            assert (first // 2, exact(stage2.inner(prime, pair[1], pair[1]), 4 * norm), *g) == pair[2]
            assert 2 * pair[2][0] ** 2 <= prime
            try:
                shortest_equivalent(prime, norm, *pair)
                assert change is None, name
            except Refused:
                assert change is not None, name
            lines.append(shortest_line("toy", prime, norm, *pair))
            found[name] += 1
    assert all(count == 2 for count in found.values()), found
    return lines


SHORTEST_ROOTS = 8


def signing_norm(name, index):
    """An odd norm of the size of a signing intersection, `N'·q`, and the lift of a root of an ideal of that norm.

    `N'` is a prime that is 3 modulo 4 of `B − 1` bits, `q` a challenge
    degree; a root modulo each is F7's, and the root modulo the product is
    theirs by the Chinese remainder theorem.
    """
    limbs, _, _, _ = SETS[name]
    prime = prime_of(name)
    bound_bits = (prime.bit_length() + 1) // 2 + 32
    stream = Stream("signing-norm", name, index)
    while True:
        secret = stream.bits(bound_bits - 1) | (1 << (bound_bits - 2)) | 3
        if is_prime(secret):
            break
    degree = challenge_degree(name, index % CHALLENGES)
    roots = [sample_root(modulus, prime, Bytes(stream_bytes(modulus, name, "shortest", index, attempts=64)), limbs)
             for modulus in (secret, degree)]
    norm = secret * degree
    combined = tuple((roots[0][part] * degree * pow(degree, -1, secret)
                      + roots[1][part] * secret * pow(secret, -1, degree)) % norm for part in range(2))
    return norm, lift(combined, norm, prime)


def shortest_lines(name):
    limbs, _, _, fixed = SETS[name]
    prime = prime_of(name)
    cases = []
    for index in range(SHORTEST_ROOTS):
        root = sample_root(fixed, prime, Bytes(stream_bytes(fixed, name, "norm-d", index, attempts=64)), limbs)
        cases.append((fixed, lift(root, fixed, prime)))
    cases += [signing_norm(name, index) for index in range(SHORTEST_ROOTS)]
    lines = []
    for norm, lifted in cases:
        u, v, form = terminal_pair(prime, norm, lifted)
        n, g, unit = shortest_equivalent(prime, norm, u, v, form)
        lines.append(["shortest", name, show(norm), show(lifted[0]), show(lifted[1]), "="]
                     + [show(value) for value in (n, *g, *unit)])
    return lines


EQUIVALENT_ROOTS = 8
# A box draw takes one byte and is accepted 129 times in 256.
EQUIVALENT_BYTES = 1 << 16


def bound_bits_of(name):
    """`B = ⌈L/2⌉ + 32` (Q4)."""
    return (prime_of(name).bit_length() + 1) // 2 + 32


def equivalent_line(name, norm, lifted, label):
    """One line `equivalent`: F8 on the ideal of this norm and root, with the box's stream named by `label`."""
    prime = prime_of(name)
    u, v, form = terminal_pair(prime, norm, lifted)
    source = Bytes([Stream("box", name, *label).octets(EQUIVALENT_BYTES)])
    drawn, refused, coefficients, value, found, element, reduced = small_prime_equivalent(
        prime, norm, u, v, form, bound_bits_of(name), source)
    # P-b and P-d again at this size, the image as a product of lattices.
    assert stage2.inner(prime, element, element) == 4 * norm * value
    image = stage2.columns((2 * value, 0, 0, 0), (found[0], found[1], 1, 0))
    assert same_lattice(image, right_multiple(prime, norm, stage2.columns(u, v), element)), (name, label)
    used = source.data[:source.used]
    line = ["equivalent", name, show(norm), show(lifted[0]), show(lifted[1]), show_bytes([used]), "=",
            str(drawn), *(str(refused[kind]) for kind in REFUSALS),
            *(show(part) for part in (*coefficients, value, *found, *element, *reduced[0], *reduced[1],
                                      *reduced[2]))]
    return line, refused


# How far inside the guard the least norm of the admitted class is taken,
# as a shift of `√p/1024`: 2⁻¹⁹ of it is enough (see `class_ideal`).
INSIDE_SHIFT = 18
REFUSED_CANDIDATES = 2048


def class_ideal(name, inside):
    """An ideal of odd prime norm in a class at the edge of the guard: just inside it, or just outside.

    Admission asks `N4(V)² ≤ p·(1024·N)²` of the terminal pair (A11), and
    `N4(V) = 4·N·F22` with `F22` the second entry of the reduced form,
    which every ideal of the class shares (`check_candidates`). So
    admission refuses a class whole or not at all. `F22` lies in
    `[p/(4n), p/(4n) + n/2]` for the least norm `n`: a class with `n`
    below `√p/1024` is refused, and one with `n` above
    `(√p/1024)·(1 + 2⁻¹⁹)` is not. No sampled key is near either.

    A prime `N₀` on the side asked, 3 modulo 4; an ideal of that norm,
    sampled as F7 samples, which is the shortest of its class; then an
    equivalent ideal of some odd prime norm `T`, found as F8 finds one but
    with no bound and no admission.
    """
    limbs, exponent, _, _ = SETS[name]
    prime = prime_of(name)
    edge = isqrt(prime) // GUARD
    small, step = (edge + (edge >> INSIDE_SHIFT) + 1, 1) if inside else (edge - 1, -1)
    while small % 4 != 3 or not is_prime(small):
        small += step
    label = "inside" if inside else "outside"
    root = sample_root(small, prime, Bytes(stream_bytes(small, name, "edge class", label, attempts=64)), limbs)
    u, v, form = terminal_pair(prime, small, lift(root, small, prime))
    assert form[0] == small and u == (2 * small, 0, 0, 0), name
    assert guarded(prime, form) == inside, name
    stream = Stream("edge class", name, label, "equivalent")
    # Any odd prime the generic class takes: below 2^(B + 2e − 5) (3.5.1).
    limit = bound_bits_of(name) + 2 * exponent - 5
    while True:
        coefficients = tuple(stream.below(2 * BOX + 1) - BOX for _ in range(4))
        try:
            norm, found, _ = candidate(prime, small, u, v, form, limit, coefficients)
        except Refused as refusal:
            assert refusal.args[0] in REFUSALS, refusal.args
            continue
        return norm, found


def refused_lines(name):
    """F8 on an ideal of a class outside the guard: refused as `class`, with no byte drawn.

    The oracle also walks `REFUSED_CANDIDATES` candidates of that ideal
    without the test: every one that is offered is refused by admission,
    which is why the class is refused before the first draw.

    The lines after it are inputs the test of the input refuses, each
    with no byte drawn. The same ideal with `V` moved by `U`: a true pair
    and its true form, not terminal, and its second diagonal is outside
    the guard, so the test of the input comes before the test of the
    class. And the terminal pair with the second diagonal of its form
    replaced by 1, which would pass the guard and is not the pair's.

    The last line is an input every test of F8 takes and admission
    refuses: a terminal pair and form of an ideal of norm `D` for another
    prime, the largest below the set's that is 3 modulo 4, given with
    that prime. The first candidate offered is no ideal for the set's
    prime, and that is the invariant.
    """
    prime = prime_of(name)
    norm, lifted = class_ideal(name, inside=False)
    u, v, form = terminal_pair(prime, norm, lifted)
    stream = Stream("box", name, "outside").octets(EQUIVALENT_BYTES)
    source = Bytes([stream])
    try:
        small_prime_equivalent(prime, norm, u, v, form, bound_bits_of(name), source)
        raise AssertionError(name)
    except Refused as refusal:
        assert refusal.args[0] == "class" and source.used == 0, (name, refusal.args)
    source = Bytes([stream])
    offered = 0
    for _ in range(REFUSED_CANDIDATES):
        coefficients = tuple(uniform(2 * BOX + 1, source) - BOX for _ in range(4))
        try:
            value, root, _ = candidate(prime, norm, u, v, form, bound_bits_of(name), coefficients)
        except Refused as refusal:
            assert refusal.args[0] in REFUSALS, refusal.args
            continue
        verdict, reduced = admitted(prime, value, root, bound_bits_of(name))
        assert not verdict and not guarded(prime, reduced[2]), name
        offered += 1
    assert offered, name
    first = ["equivalent-refused", name, show(norm), show(lifted[0]), show(lifted[1]), "=", "class"]
    lines = [first]
    n, second, g0, g1 = form
    shifted = tuple(x + y for x, y in zip(v, u, strict=True))
    wrong = [(u, shifted, (n, second + g0 + n, g0 + 2 * n, g1), "invariant:input-terminal"),
             (u, v, (n, 1, g0, g1), "invariant:input-form")]
    assert pair_form(prime, norm, u, shifted)[0] == wrong[0][2] and not guarded(prime, wrong[0][2]), name
    assert guarded(prime, wrong[1][2]), name
    for pair_u, pair_v, entries, outcome in wrong:
        source = Bytes([stream])
        try:
            small_prime_equivalent(prime, norm, pair_u, pair_v, entries, bound_bits_of(name), source)
            raise AssertionError(name)
        except Refused as refusal:
            assert refusal.args[0] == outcome and source.used == 0, (name, refusal.args)
        lines.append(["equivalent-input", name, show(norm)] + [show(value) for value in (*pair_u, *pair_v, *entries)]
                     + ["=", outcome])
    limbs, _, _, first_norm = SETS[name]
    other = prime - 4
    while not is_prime(other):
        other -= 4
    assert other % 4 == 3 and other.bit_length() == prime.bit_length(), name
    root = sample_root(first_norm, other, Bytes(stream_bytes(first_norm, name, "other prime", attempts=64)), limbs)
    u, v, form = terminal_pair(other, first_norm, lift(root, first_norm, other))
    octets = Stream("box", name, "other prime").octets(EQUIVALENT_BYTES)
    source = Bytes([octets])
    try:
        small_prime_equivalent(other, first_norm, u, v, form, bound_bits_of(name), source, set_prime=prime)
        raise AssertionError(name)
    except Refused as refusal:
        assert refusal.args[0] == "invariant:admission" and source.used, (name, refusal.args)
    # With its own prime in admission's place the same call returns.
    again = Bytes([octets])
    small_prime_equivalent(other, first_norm, u, v, form, bound_bits_of(name), again)
    assert again.used == source.used, name
    lines.append(["equivalent-moved", name, show(other), show(first_norm)] + [show(value) for value in (*u, *v, *form)]
                 + [show_bytes([octets[:source.used]]), "=", "invariant:admission"])
    return lines


def guard_lines():
    """The test of the class at its edge: `F22² ≤ 2¹⁶·p`, with equality taken.

    At each set the largest second diagonal the test takes and the one
    above it. No prime gives equality, since `2¹⁶·p` is no square; the
    toy lines give the function 9 and 25 in the prime's place, where
    `256·3` and `256·5` are equal to the bound and are taken.
    """
    lines = []
    for name, prime in [("toy", 9), ("toy", 25)] + [(name, prime_of(name)) for name in NAMES]:
        edge = isqrt(GUARD * GUARD * prime // 16)
        assert (16 * edge * edge == GUARD * GUARD * prime) == (name == "toy")
        for second in (edge, edge + 1):
            verdict = guarded(prime, (1, second, 0, 0))
            assert verdict == (second == edge)
            lines.append(["guard", name, show(prime), show(second), "=", "taken" if verdict else "refused"])
    return lines


def equivalent_lines(name):
    """F8 at a set, the stream cut to the bytes the call used, so the Rust must use exactly those.

    The ideal of norm `D` of each of the first `norm-d` roots; one ideal
    of a class just inside the guard; and one of a class just outside it,
    which is refused before a draw, and that ideal with a form moved
    inside it, which reaches the invariant.
    """
    limbs, _, _, fixed = SETS[name]
    prime = prime_of(name)
    lines = []
    for index in range(EQUIVALENT_ROOTS):
        root = sample_root(fixed, prime, Bytes(stream_bytes(fixed, name, "norm-d", index, attempts=64)), limbs)
        lines.append(equivalent_line(name, fixed, lift(root, fixed, prime), (index,))[0])
    lines.append(equivalent_line(name, *class_ideal(name, inside=True), ("inside",))[0])
    lines += refused_lines(name)
    return lines


def largest_line(name):
    """The largest candidate the width table of 3.7 allows at a set, for the Rust's width test.

    A prime of the set's length, `2^L − 1`, and the ideal `O0·t` with
    `t²` of the length of `D`: its pair is `(2t, 0, 0, 0)`, `(0, −t, t, 0)`
    and its form `(1, (p + 1)/4, 0, −1)`, so `N4(V) = (p + 1)·t²`, at the
    table's bound. With no bound on `N'`, the first coefficients at the
    corner of the box whose candidate is offered: `N'` is then at
    least 10 bits longer than `p`. Nothing here is a field prime or a key.
    """
    length = prime_of(name).bit_length()
    norm_bits = SETS[name][3].bit_length()
    prime = (1 << length) - 1
    scale = 1 << ((norm_bits - 1) // 2)
    norm = scale * scale
    assert norm.bit_length() == norm_bits
    u, v, form = (2 * scale, 0, 0, 0), (0, -scale, scale, 0), (1, (prime + 1) // 4, 0, -1)
    for first, second in itertools.product(range(BOX, 0, -1), repeat=2):
        coefficients = (first, 1 - BOX, second, BOX)
        try:
            value, root, element = candidate(prime, norm, u, v, form, length + 14, coefficients)
        except Refused as refusal:
            assert refusal.args[0] in REFUSALS, refusal.args
            continue
        assert value.bit_length() >= length + 10
        return ["largest", name, str(length), str(norm_bits), *(show(part) for part in coefficients), "=",
                *(show(part) for part in (value, *root, *element))]
    raise AssertionError(name)


def lines_for(name):
    return (root_lines(name) + challenge_lines(name) + norm_d_lines(name) + shortest_lines(name)
            + equivalent_lines(name) + [largest_line(name)])


def selfcheck():
    """What the section claims, checked on the oracle itself."""
    # D is 3 modulo 4 and not p at every set (3.4), so F7 takes it.
    for name in NAMES:
        assert SETS[name][3] % 4 == 3 and SETS[name][3] != prime_of(name)
    # O-3.9, the independent half. At two norms, every sublattice of O0 of
    # index ℓ² is tried: the closed ones are ℓ + 1 and each contains ℓ·O0,
    # so they are the planes the enumeration at the other norms walks.
    for prime in TOY_PRIMES[:2]:
        for modulus in FULL_ENUMERATION:
            if modulus == prime:
                continue
            closed = closed_sublattices(prime, modulus * modulus)
            assert len(closed) == modulus + 1, (prime, modulus, len(closed))
            scaled = [tuple(modulus * value for value in column) for column in ((1, 0, 0, 0), (0, 1, 0, 0),
                                                                                (0, 0, 1, 0), (0, 0, 0, 1))]
            assert all(hnf_contains(basis, column) for basis in closed for column in scaled)
            by_lattice = sorted(root for basis in closed
                                for root in roots_of(prime, modulus,
                                                     lambda vector, basis=basis: hnf_contains(basis, vector)))
            assert by_lattice == ideal_roots(prime, modulus), (prime, modulus)
    # O-3.9, the sampler's half: on every pair (y, σ), each ideal's root is
    # produced exactly once and the other ℓ − 1 pairs fail.
    for prime in TOY_PRIMES:
        for modulus in toy_norms(prime):
            produced, failed = every_pair(prime, modulus)
            assert sorted(produced) == ideal_roots(prime, modulus), (prime, modulus)
            assert failed == modulus - 1, (prime, modulus, failed)
    # F9: D19's checks and the two lemmas of 3.5 (O-3.8), and the controls.
    # F8: the completion of step 3.
    return check_shortest(), check_controls(), check_complete(), check_candidates()


def text():
    lines = ["# Written by scripts/stage3c_oracle.py. Do not edit: run it, or run it with --check."]
    lines += ["\t".join(fields) for fields in root_lines_small() + ideals_lines() + toy_shortest_lines()
              + complete_lines() + candidate_lines() + turned_lines() + guard_lines()]
    for name in NAMES:
        lines += ["\t".join(fields) for fields in lines_for(name)]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    relative = os.path.join("prism-norm-equation", "tests", "data", "ideal.tsv")
    path = os.path.join(root, relative)
    shortest, controls, completion, candidates = selfcheck()
    print("F9, every toy ideal: " + ", ".join(f"{key} {value}" for key, value in shortest.items()))
    print("F9, the controls: " + ", ".join(f"{key} {value}" for key, value in controls.items()))
    print("F8, the completion: " + ", ".join(f"{key} {value}" for key, value in completion.items()))
    print("F8, toy candidates: " + ", ".join(f"{key} {value}" for key, value in candidates.items()))
    made = text()
    if args.check:
        with open(path) as handle:
            if handle.read() != made:
                print(f"{relative} is not what scripts/stage3c_oracle.py writes", file=sys.stderr)
                return 1
        print("ideal.tsv: %d lines, as generated" % (made.count("\n") - 1))
        return 0
    with open(path, "w") as handle:
        handle.write(made)
    print("wrote %d lines" % (made.count("\n") - 1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
