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

Standard library only.
"""

import argparse
import itertools
import os
import sys

import stage2c_oracle as stage2
from stage3_oracle import SETS, Bytes, Refused, Stream, is_prime, search_prime, show, show_bytes, sqrt_mod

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


def lines_for(name):
    return root_lines(name) + challenge_lines(name) + norm_d_lines(name)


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


def text():
    lines = ["# Written by scripts/stage3c_oracle.py. Do not edit: run it, or run it with --check."]
    lines += ["\t".join(fields) for fields in root_lines_small() + ideals_lines()]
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
    selfcheck()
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
