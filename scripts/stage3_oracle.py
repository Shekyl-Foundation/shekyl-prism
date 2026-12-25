#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The oracle of signer stage 3, and the committed vectors it writes.

    python3 scripts/stage3_oracle.py            writes prism-norm-equation/tests/data/number.tsv
    python3 scripts/stage3_oracle.py --check    fails if the committed file differs

Written from docs/SIGNER_SPEC.md section 3 and not from the Rust: each
function below is the section's statement of it, in Python's unbounded
integers. The crate `prism-norm-equation` is tested against the file this
writes (`tests/vectors.rs`), at one and two limbs and at the general width
of each of the five parameter sets (26, 33, 38, 49 and 65 limbs, 2.1.2).

The oracle and the crate have one author and one source, the section. So
each function here is committed before the Rust it checks, and a
disagreement found between the two is recorded in docs/lab/NOTEBOOK.md with
the side that was wrong (3.8).

A line is the function's name, the number of limbs, the operands, `=`, the
results, separated by tabs. An integer is `0x…` in hexadecimal, after `-`
when negative. A byte stream is its pieces joined by `+`, `-` when it is
empty: a piece is hexadecimal without a prefix, or one byte and a count,
`ff*128`, for that byte repeated. A result that is an error is the error's name: `exhausted:` and the
cap, `source`, `invariant`, or the integer layer's `modulus`.

Part 3b: F1 (`uniform`, `symmetric`), F2 (`sqrt`; `none` is a non-residue),
F3 (`prime`, with the width of the test in bits; 1 is prime, 0 is not),
F4 (`cornacchia`: `x`, `y`, or `none`),
F5 (`extended`, with the width of the test: `x`, `y`, or `none`),
F6 (`lattice`: `n`, `x`, then the two vectors of the reduced basis; `close`: `n`, `x`, a
basis and the target `τ`, then the vector).

Standard library only.
"""

import argparse
import functools
import hashlib
import math
import os
import sys

WIDTHS = (1, 2, 26, 33, 38, 49, 65)
LABEL = b"shekyl-prism stage 3 oracle"
# The caps of 3.2 that part 3b reaches.
CAP_UNIFORM = 128


class Stream:
    """A fixed stream of integers, from SHA-256 in counter mode."""

    def __init__(self, *parts):
        self.key = LABEL + b"|" + "|".join(str(part) for part in parts).encode()
        self.counter = 0

    def bits(self, count):
        """An integer below 2^count."""
        out = b""
        while 8 * len(out) < count:
            out += hashlib.sha256(self.key + b"|%d" % self.counter).digest()
            self.counter += 1
        return int.from_bytes(out, "big") >> (8 * len(out) - count) if count else 0

    def below(self, bound):
        """An integer in [0, bound)."""
        return self.bits(bound.bit_length() + 64) % bound

    def exact(self, count):
        """An integer of exactly `count` bits."""
        return 0 if count == 0 else (1 << (count - 1)) | self.bits(count - 1)

    def octets(self, count):
        return self.bits(8 * count).to_bytes(count, "big")


def show(value):
    return ("-" if value < 0 else "") + hex(abs(value))


def repeat(byte, count):
    """A piece of a stream: one byte, `count` times."""
    return (byte, count)


def show_bytes(pieces):
    """The stream's field. `pieces` is bytes, or a list of bytes and repeats."""
    if isinstance(pieces, bytes):
        pieces = [pieces]
    shown = []
    for piece in pieces:
        if isinstance(piece, tuple):
            if piece[1]:
                shown.append("%02x*%d" % piece)
        elif piece:
            shown.append(piece.hex())
    return "+".join(shown) or "-"


def flat(pieces):
    if isinstance(pieces, bytes):
        return pieces
    return b"".join(bytes([piece[0]]) * piece[1] if isinstance(piece, tuple) else piece for piece in pieces)


class Refused(Exception):
    """A function of the stage returned an error. `args[0]` is its name in the file."""


class Bytes:
    """The injected source over recorded bytes. It refuses when they run out."""

    def __init__(self, data):
        self.data = flat(data)
        self.used = 0

    def fill(self, count):
        if self.used + count > len(self.data):
            raise Refused("source")
        out = self.data[self.used:self.used + count]
        self.used += count
        return out


# F1. A uniform integer in [0, m).


def uniform(bound, source):
    """3.3, F1: draw ⌈b(m − 1)/8⌉ bytes, little endian, clear the bits above b(m − 1), accept below m."""
    if bound < 1:
        raise Refused("modulus")
    bits = (bound - 1).bit_length()
    if bits == 0:
        return 0
    count = (bits + 7) // 8
    for _ in range(CAP_UNIFORM):
        value = int.from_bytes(source.fill(count), "little") & ((1 << bits) - 1)
        if value < bound:
            return value
    raise Refused("exhausted:uniform")


def symmetric(radius, source):
    """3.3, F1: the signed interval [−c, c] is [0, 2c + 1) less c."""
    if radius < 0:
        raise Refused("modulus")
    return uniform(2 * radius + 1, source) - radius


def outcome(function, *operands):
    """The result fields of a line: the value and the bytes used, or the error's name."""
    source = operands[-1]
    try:
        return [show(function(*operands)), str(source.used)]
    except Refused as refusal:
        return [refusal.args[0]]


def uniform_bounds(limbs):
    top = 1 << (64 * limbs)
    bounds = [1, 2, 3, 4, 5, 128, 129, 255, 256, 257, (1 << 18) + 1, (1 << 63) + 1]
    bounds += [top - 1, top >> 1, (top >> 1) + 1, (top >> 3) * 5]
    stream = Stream("uniform bounds", limbs)
    bounds += [stream.exact(size) for size in (9, 17, 33, 64 * limbs - 7, 64 * limbs - 1)]
    return sorted({bound for bound in bounds if 1 <= bound < top})


def uniform_lines(limbs):
    lines = []
    stream = Stream("uniform", limbs)
    for bound in uniform_bounds(limbs):
        count = ((bound - 1).bit_length() + 7) // 8
        streams = [stream.octets(3 * count + 1) for _ in range(2)]
        # Every draw rejected, where a draw can be: the cap, then the same
        # cut one byte short, which is the source's refusal and not the cap's.
        if bound & (bound - 1):
            streams += [[repeat(0xFF, CAP_UNIFORM * count)], [repeat(0xFF, CAP_UNIFORM * count - 1)]]
            # The last allowed draw is the one accepted.
            streams.append([repeat(0xFF, (CAP_UNIFORM - 1) * count), repeat(0, count)])
        streams.append(b"")
        for data in streams:
            lines.append(["uniform", str(limbs), show(bound), show_bytes(data), "="]
                         + outcome(uniform, bound, Bytes(data)))
    for bound in (0, -5):
        data = bytes(8)
        lines.append(["uniform", str(limbs), show(bound), show_bytes(data), "="]
                     + outcome(uniform, bound, Bytes(data)))
    top = 1 << (64 * limbs)
    for radius in (0, 1, 64, 1 << 17, (top - 2) // 2):
        if 2 * radius + 1 >= top:
            continue
        count = ((2 * radius).bit_length() + 7) // 8
        for data in (stream.octets(3 * count + 1), stream.octets(3 * count + 1), b""):
            lines.append(["symmetric", str(limbs), show(radius), show_bytes(data), "="]
                         + outcome(symmetric, radius, Bytes(data)))
    lines.append(["symmetric", str(limbs), show(-1), "-", "="] + outcome(symmetric, -1, Bytes(b"")))
    return lines


# The parameter sets, read from the committed constants.


def parameter_sets():
    """`name → (limbs, e, f, D)`: the general width of 2.1.2, and the set's constants (1.7 for `D`)."""
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    sets = {}
    for name, limbs in zip(("p248", "p324", "p376", "p500", "p664"), WIDTHS[2:]):
        fields = {}
        with open(os.path.join(root, "prism-vectors", "data", "signer", name + ".txt")) as handle:
            for line in handle:
                key, _, value = line.strip().partition(" ")
                fields[key] = value
        norm = int.from_bytes(bytes.fromhex(fields["secret_norm"]), "little")
        sets[name] = (limbs, int(fields["e"]), int(fields["f"]), norm)
    return sets


SETS = parameter_sets()
BY_LIMBS = {limbs: (name, e, f, norm) for name, (limbs, e, f, norm) in SETS.items()}


# Primality, for the operands and for F3: Baillie–PSW as docs/VERIFIER_SPEC.md
# states it, written here from that statement.

TRIAL_PRIMES = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97)


def jacobi(a, n):
    """The Jacobi symbol, for `n` odd and positive."""
    assert n > 0 and n % 2 == 1
    a %= n
    symbol = 1
    while a:
        while a % 2 == 0:
            a //= 2
            if n % 8 in (3, 5):
                symbol = -symbol
        a, n = n, a
        if a % 4 == 3 and n % 4 == 3:
            symbol = -symbol
        a %= n
    return symbol if n == 1 else 0


def isqrt_exact(value):
    root = math.isqrt(value) if value >= 0 else -1
    return root if root >= 0 and root * root == value else None


def strong_base_2(n):
    odd, twos = n - 1, 0
    while odd % 2 == 0:
        odd //= 2
        twos += 1
    power = pow(2, odd, n)
    if power in (1, n - 1):
        return True
    for _ in range(twos - 1):
        power = power * power % n
        if power == n - 1:
            return True
    return False


def strong_lucas_selfridge(n):
    if isqrt_exact(n) is not None:
        return False
    discriminant = 5
    while jacobi(discriminant, n) != -1:
        discriminant = -discriminant - 2 if discriminant > 0 else -discriminant + 2
    p, q = 1, (1 - discriminant) // 4
    odd, twos = n + 1, 0
    while odd % 2 == 0:
        odd //= 2
        twos += 1
    half = (n + 1) // 2
    u, v, q_power = 1, p, q % n
    for bit in bin(odd)[3:]:
        u, v = u * v % n, (v * v - 2 * q_power) % n
        q_power = q_power * q_power % n
        if bit == "1":
            u, v = (p * u + v) * half % n, (discriminant * u + p * v) * half % n
            q_power = q_power * q % n
    if u == 0 or v == 0:
        return True
    for _ in range(twos - 1):
        v = (v * v - 2 * q_power) % n
        q_power = q_power * q_power % n
        if v == 0:
            return True
    return False


def is_prime(n):
    if n < 2:
        return False
    for prime in TRIAL_PRIMES:
        if n == prime:
            return True
        if n % prime == 0:
            return False
    return strong_base_2(n) and strong_lucas_selfridge(n)


# F2. A square root modulo an odd prime.

CAP_NONRESIDUE_LAST = 1024


def least_nonresidue(modulus):
    """The least `z` from 2 with `(z / ℓ) = −1`, of the candidates 2 to 1,024 (3.2, the cap `nonresidue`)."""
    for candidate in range(2, CAP_NONRESIDUE_LAST + 1):
        symbol = jacobi(candidate, modulus)
        if symbol == -1:
            return candidate
        if symbol == 0 and candidate % modulus:
            raise Refused("invariant")
    raise Refused("exhausted:nonresidue")


def sqrt_mod(a, modulus, limbs):
    """3.3, F2. `None` for a non-residue.

    Which root, by the residue of `ℓ` (2.1.4): 3 modulo 4, `a^((ℓ+1)/4)`;
    5 modulo 8, `a^((ℓ+3)/8)` when `a^((ℓ−1)/4)` is 1 and
    `2a·(4a)^((ℓ−5)/8)` otherwise; 1 modulo 8, with `ℓ − 1 = Q·2^S`, `z`
    the least non-residue and `c = z^Q`, the root `a^((Q+1)/2)·c^k` for
    the one `k` in `[0, 2^(S−1))` with `c^(2k)·a^Q = 1`. Tonelli–Shanks
    finds that `k` from its high bits; here it is found from its low
    bits, which is another computation of the same number.
    """
    if modulus < 3 or modulus % 2 == 0 or modulus.bit_length() > 32 * limbs:
        raise Refused("modulus")
    a %= modulus
    if a == 0:
        return 0
    symbol = jacobi(a, modulus)
    if symbol == -1:
        return None
    if symbol == 0:
        raise Refused("invariant")
    if modulus % 4 == 3:
        root = pow(a, (modulus + 1) // 4, modulus)
    elif modulus % 8 == 5:
        if pow(a, (modulus - 1) // 4, modulus) == 1:
            root = pow(a, (modulus + 3) // 8, modulus)
        else:
            root = 2 * a * pow(4 * a, (modulus - 5) // 8, modulus) % modulus
    else:
        z = least_nonresidue(modulus)
        odd, twos = modulus - 1, 0
        while odd % 2 == 0:
            odd //= 2
            twos += 1
        c, t = pow(z, odd, modulus), pow(a, odd, modulus)
        k = 0
        for bit in range(twos - 1):
            probe = pow(pow(c, 2 * k, modulus) * t % modulus, 1 << (twos - 2 - bit), modulus)
            if probe == modulus - 1:
                k |= 1 << bit
            elif probe != 1:
                raise Refused("invariant")
        root = pow(a, (odd + 1) // 2, modulus) * pow(c, k, modulus) % modulus
    if root * root % modulus != a:
        raise Refused("invariant")
    return root


SIEVE = [n for n in range(3, 4000, 2) if all(n % d for d in range(3, int(n ** 0.5) + 1, 2))]


def search_prime(n):
    """`is_prime`, after a longer trial division: for the searches that write this file, where most candidates fall to it."""
    return all(n % prime or n == prime for prime in SIEVE) and is_prime(n)


def value_or_refusal(function, *operands):
    """The result fields of a line without a stream: the values, `none`, or the error's name."""
    try:
        got = function(*operands)
    except Refused as refusal:
        return [refusal.args[0]]
    if got is None:
        return ["none"]
    return [show(part) for part in (got if isinstance(got, tuple) else (got,))]


def prime_from(stream, bits, residue, modulus):
    """A prime of exactly `bits` bits that is `residue` modulo `modulus`, the first at or above a drawn start."""
    start = stream.exact(bits)
    candidate = start - start % modulus + residue
    while not (candidate.bit_length() == bits and search_prime(candidate)):
        candidate += modulus
        assert candidate.bit_length() <= bits
    return candidate


def high_nonresidue_prime():
    """A prime 1 modulo 8 whose least non-residue is above 61: `1 + k·8·∏(odd primes ≤ 61)`.

    It is 1 modulo each odd prime up to 61 and 1 modulo 4, so by
    reciprocity each of them is a residue modulo it; 2 is, modulo a prime
    that is 1 modulo 8. So is every product of them, which is every
    integer below 67.
    """
    product = 8
    for prime in TRIAL_PRIMES[1:18]:
        product *= prime
    assert TRIAL_PRIMES[17] == 61
    k = 1
    while not is_prime(1 + k * product):
        k += 1
    prime = 1 + k * product
    assert all(jacobi(z, prime) == 1 for z in range(2, 67))
    return prime


HIGH_NONRESIDUE = high_nonresidue_prime()
# 1031 is the least prime above the last candidate, so no candidate shares a
# factor with its square, and every candidate is a residue modulo a square.
SQUARE_MODULUS = 1031 * 1031


@functools.lru_cache(maxsize=None)
def sqrt_moduli(limbs):
    """`(ℓ, exhaustive)`: the moduli of the lines at this width, and whether every residue is taken."""
    stream = Stream("sqrt moduli", limbs)
    moduli = []
    if limbs <= 2:
        # Every residue of every odd prime below 200 at one limb: each class modulo 8, many times.
        last = 200 if limbs == 1 else 20
        moduli += [(prime, True) for prime in range(3, last) if is_prime(prime)]
        sizes = (31, 32) if limbs == 1 else (61, 64)
    else:
        name, e, _, norm = BY_LIMBS[limbs]
        assert norm % 4 == 3 and is_prime(norm), name
        moduli.append((norm, False))
        # A challenge degree of the set: q = 2^(2e−5) − s² for an odd s (2.4.1).
        while True:
            s = stream.exact(e - 3) | 1
            q = (1 << (2 * e - 5)) - s * s
            if search_prime(q):
                break
        assert q % 8 == 7
        moduli.append((q, False))
        moduli.append((HIGH_NONRESIDUE, False))
        # The size of a cofactor of the norm equation's target (3.7).
        sizes = (e + 2, 32 * limbs)
    for size in sizes:
        moduli.append((prime_from(stream, size, 3, 4), False))
        moduli.append((prime_from(stream, size, 9, 16), False))
        # The longest modulus the width takes is searched for in two classes only:
        # the search is the cost of writing this file.
        if size == 32 * limbs and limbs > 2:
            continue
        moduli.append((prime_from(stream, size, 5, 8), False))
        moduli.append((prime_from(stream, size, 1, 8), False))
        # A long chain of squarings in the last branch: ℓ ≡ 1 modulo 2^20.
        moduli.append((prime_from(stream, size, 1, 1 << 20), False))
    return moduli


def sqrt_lines(limbs):
    lines = []
    stream = Stream("sqrt", limbs)

    def line(a, modulus):
        lines.append(["sqrt", str(limbs), show(a), show(modulus), "="] + value_or_refusal(sqrt_mod, a, modulus, limbs))

    for modulus, exhaustive in sqrt_moduli(limbs):
        if exhaustive:
            residues = list(range(modulus))
        else:
            residues = [0, 1, 2, 3, 4, modulus - 1, modulus - 2]
            for _ in range(6):
                drawn = stream.below(modulus)
                residues += [drawn, drawn * drawn % modulus]
        for a in residues:
            line(a, modulus)
        # An operand outside [0, ℓ) is reduced first.
        fits = 1 << (64 * limbs)
        if modulus * 3 + 2 < fits:
            line(modulus * 3 + 2, modulus)
        line(-4, modulus)
        line(-stream.below(modulus), modulus)
    # Not a modulus: below three, even, negative, or too long for a product of residues to fit.
    for modulus in (0, 1, 2, 4, 10, -7, (1 << (32 * limbs)) + 1):
        line(1, modulus)
    # Composite moduli. Only the outcomes that do not depend on how the root is searched for:
    # an operand sharing a factor; an operand of Jacobi symbol 1 that is no square; and a
    # square modulus, modulo which no candidate is a non-residue, so the cap is reached.
    if limbs <= 2:
        for a, modulus in ((3, 21), (7, 21), (5, 21), (2, 15), (8, 15), (3, 35), (5, 9), (2, 9)):
            line(a, modulus)
    for a in (1, 2, 4, 1030, SQUARE_MODULUS - 1):
        line(a, SQUARE_MODULUS)
    return lines


# F3. A probable-prime test.

# The widths the test is compiled at (prism-field), in bits.
PRIME_WIDTHS = (64, 128, 1024, 1344)


def probable_prime(n, width):
    """3.3, F3: Baillie–PSW's verdict. An operand longer than the width is an error, not a verdict."""
    if n.bit_length() > width:
        raise Refused("overflow")
    return 1 if is_prime(n) else 0


# Composites a weaker test accepts: strong pseudoprimes to base 2, Carmichael
# numbers, strong Lucas pseudoprimes for Selfridge's parameters, and squares.
PSEUDOPRIMES = (2047, 3277, 4033, 4681, 8321, 561, 1105, 1729, 2465, 6601, 5459, 5777, 10877, 16109,
                18971, 22499, 24569, 25199, 40309, 58519, 75077, 97439, 25, 49, 121, 169, 1194649, 12327121)


def prime_lines(limbs):
    lines = []
    stream = Stream("prime", limbs)
    top = 1 << (64 * limbs)

    def line(n, width):
        lines.append(["prime", str(limbs), str(width), show(n), "="] + value_or_refusal(probable_prime, n, width))

    width = max(candidate for candidate in PRIME_WIDTHS if candidate <= 64 * limbs or candidate == 64)
    operands = [-7, -1, 0, 1, 2, 3, 4, 5, 9, 97, 100, 101, 7919, 7917] + list(PSEUDOPRIMES)
    operands += [(1 << 61) - 1, (1 << 61) + 1, (1 << 64) - 59, (1 << 64) - 57]
    if limbs > 2:
        name, e, f, norm = BY_LIMBS[limbs]
        prime = f * (1 << e) - 1
        operands += [norm, norm + 2, norm * 3, prime, prime - 2, HIGH_NONRESIDUE, HIGH_NONRESIDUE * HIGH_NONRESIDUE]
        # The sizes stage 3 tests at: a candidate secret norm (below 2^B) and a
        # cofactor of the norm equation's target (below 2^(e+2)).
        bound = ((f << e).bit_length() + 1) // 2 + 32
        for size in (bound, e + 2):
            found = prime_from(stream, size, 1, 2)
            operands += [found, found + 2, found * 3 if (found * 3).bit_length() <= width else found - 2]
            operands += [stream.exact(size) | 1 for _ in range(4)]
            # A product of two primes of half the size: no small factor.
            half = prime_from(stream, size // 2, 1, 2)
            operands.append(half * prime_from(stream, size - size // 2, 1, 2))
    for n in operands:
        if abs(n) < top:
            line(n, width)
    # Longer than the width of the test and inside the integer's: an error.
    if 64 * limbs > width:
        line(1 << width, width)
        line((1 << width) + 1, width)
    if limbs == 2:
        line(1 << 64, 64)
        line(97, 64)
    return lines


# F4. Cornacchia for a prime.


def cap_euclid(limbs):
    """The cap `euclid` of 3.2: two division steps for each bit of the width."""
    return 2 * 64 * limbs


def cornacchia_prime(c, limbs):
    """3.3, F4: `(x, y)` with `x² + y² = c` and `x ≥ y ≥ 0`, or `None`."""
    if c <= 1:
        return None
    if c == 2:
        return (1, 1)
    if c % 4 != 1:
        return None
    root = sqrt_mod(c - 1, c, limbs)
    if root is None:
        return None
    a, b = c, root
    steps = 0
    while b * b >= c:
        if steps == cap_euclid(limbs):
            raise Refused("exhausted:euclid")
        a, b = b, a % b
        steps += 1
    y = isqrt_exact(c - b * b)
    if y is None:
        return None
    x, y = max(b, y), min(b, y)
    if x * x + y * y != c:
        raise Refused("invariant")
    return (x, y)


def cornacchia_lines(limbs):
    lines = []
    stream = Stream("cornacchia", limbs)
    top = 1 << (64 * limbs)

    def line(c):
        lines.append(["cornacchia", str(limbs), show(c), "="] + value_or_refusal(cornacchia_prime, c, limbs))

    operands = [-5, -1, 0, 1, 2, 3, 4, 6, 8]
    if limbs <= 2:
        # Every odd integer below 400: the primes of each class, and composites whose
        # outcome does not depend on how a root is searched for, which are those
        # with no square root of −1 (a factor that is 3 modulo 4).
        for c in range(3, 400, 2):
            if is_prime(c) or any(c % q == 0 for q in range(3, c, 4) if is_prime(q)):
                operands.append(c)
        sizes = (31, 32) if limbs == 1 else (61, 64)
    else:
        name, e, f, norm = BY_LIMBS[limbs]
        operands += [norm, f * (1 << e) - 1, HIGH_NONRESIDUE]
        sizes = (e + 2, 32 * limbs)
    # The primes F2's lines were written for, in every class modulo 8 and at both sizes.
    operands += [modulus for modulus, exhaustive in sqrt_moduli(limbs) if not exhaustive]
    size = sizes[0]
    for _ in range(2):
        operands.append(prime_from(stream, size, 5, 8))
        operands.append(prime_from(stream, size, 1, 8))
    # A product of two primes that are 3 modulo 4: 1 modulo 4, and no root of −1.
    half = prime_from(stream, size // 2, 3, 4)
    operands.append(half * prime_from(stream, size - size // 2, 3, 4))
    # No candidate is a non-residue modulo a square: the cap of F2, returned as it is.
    operands += [SQUARE_MODULUS, top - 1, (1 << (32 * limbs)) + 1]
    for c in operands:
        if abs(c) < top:
            line(c)
    return lines


# F5. The extended form.


def small_primes():
    """Item 17 of 1.3: 2 and the first 100 primes that are 1 modulo 4, as defined and as committed."""
    listed = [2]
    candidate = 5
    while len(listed) < 101:
        if is_prime(candidate):
            listed.append(candidate)
        candidate += 4
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    with open(os.path.join(root, "prism-vectors", "data", "signer", "shared.txt")) as handle:
        for line in handle:
            if line.startswith("small_primes "):
                assert [int(word) for word in line.split()[1:]] == listed
                return tuple(listed)
    raise AssertionError("shared.txt has no small_primes")


SMALL_PRIMES = small_primes()


def cap_valuation(limbs):
    """The cap `valuation` of 3.2: a value of 64·G bits has no larger valuation."""
    return 64 * limbs


def cornacchia_extended(target, limbs, width):
    """3.3, F5: `(x, y)` with `x² + y² = M`, or `None`. The signs are what the products give."""
    if target < 1:
        return None
    cofactor = target
    valuations = []
    for prime in SMALL_PRIMES:
        valuation = 0
        while cofactor % prime == 0:
            if valuation == cap_valuation(limbs):
                raise Refused("exhausted:valuation")
            cofactor //= prime
            valuation += 1
        valuations.append(valuation)
    if cofactor == 1:
        x, y = 1, 0
    else:
        if not probable_prime(cofactor, width):
            return None
        pair = cornacchia_prime(cofactor, limbs)
        if pair is None:
            return None
        x, y = pair
    # In Z[i]: the cofactor's x + y·i, times (1 + i)^a, times (x_ℓ + y_ℓ·i)^v for each listed prime.
    for prime, valuation in zip(SMALL_PRIMES, valuations):
        if valuation == 0:
            continue
        factor = cornacchia_prime(prime, limbs)
        for _ in range(valuation):
            x, y = x * factor[0] - y * factor[1], x * factor[1] + y * factor[0]
    if x * x + y * y != target:
        raise Refused("invariant")
    return (x, y)


def extended_lines(limbs):
    lines = []
    stream = Stream("extended", limbs)
    top = 1 << (64 * limbs)
    width = max(candidate for candidate in PRIME_WIDTHS if candidate <= 64 * limbs or candidate == 64)

    def line(target):
        if abs(target) < top:
            lines.append(["extended", str(limbs), str(width), show(target), "="]
                         + value_or_refusal(cornacchia_extended, target, limbs, width))

    def smooth(bits):
        """A product of listed primes of about `bits` bits, with repeats."""
        product = 1
        while product.bit_length() < bits:
            product *= SMALL_PRIMES[stream.below(len(SMALL_PRIMES))] ** (1 + stream.below(3))
        return product

    for target in (-5, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 25, 65, 325, 1105, 1237, 1237 * 1237, 1249, 2 * 1249):
        line(target)
    if limbs == 1:
        for target in range(11, 600):
            line(target)
    # Powers: of two alone, of one listed prime alone, and the longest that fits.
    for power in (1, 2, 3, 31, 62, 64 * limbs - 2, 64 * limbs - 1):
        line(1 << power)
    line(5 ** (64 * limbs * 100 // 233))
    line(1237 ** (64 * limbs // 11))
    if limbs <= 2:
        sizes = (40, 60) if limbs == 1 else (90, 120)
        cofactors = (31, 61)
    else:
        name, e, f, norm = BY_LIMBS[limbs]
        # The size of the norm equation's target (3.7).
        sizes = (e + 2,)
        cofactors = (64, e // 2, e - 20)
    for size in sizes:
        for bits in cofactors:
            if bits >= size:
                continue
            part = smooth(size - bits)
            line(part)
            for residue, modulus in ((5, 8), (1, 8), (3, 4)):
                line(part * prime_from(stream, bits, residue, modulus))
            # A cofactor that is composite: two primes that are 1 modulo 4. It has pairs, and F3 refuses it.
            half = prime_from(stream, bits // 2, 1, 4)
            line(part * half * prime_from(stream, bits - bits // 2, 1, 4))
            # A factor 3, which is not listed and has no pair; and 9, which has one, (3, 0), that this
            # method does not find.
            line(part * 3)
            line(part * 9)
    if limbs > 2:
        # A cofactor longer than the width of the test is an error and not a refusal.
        long_prime = prime_from(stream, 1345, 1, 4) if 64 * limbs > 1345 + 8 else None
        if long_prime:
            line(5 * long_prime)
    return lines


# F6. Dimension 2.


def sign(value):
    return (value > 0) - (value < 0)


def div_round(a, b):
    """The nearest integer to `a/b`, a tie going toward zero (2.1.4)."""
    quotient = sign(a) * sign(b) * (abs(a) // abs(b))
    if 2 * abs(a - quotient * b) > abs(b):
        quotient += sign(a) * sign(b)
    return quotient


def dot(u, v):
    return u[0] * v[0] + u[1] * v[1]


def in_lattice(n, x, vector):
    """Λ = {(A, B) : A + x·B ≡ 0 modulo n}."""
    return (vector[0] + x * vector[1]) % n == 0


def fits(limbs, *values):
    """The integer layer's refusal of a value that does not fit the width."""
    if any(abs(value) >> (64 * limbs) for value in values):
        raise Refused("overflow")


def reduce_lattice(n, x, limbs):
    """3.3, F6 (a): a Lagrange-reduced basis of Λ, from (n, 0) and (−x, 1), by nearest-integer steps."""
    if n < 1 or not 0 <= x < n:
        raise Refused("invariant")
    first, second = (n, 0), (-x, 1)
    steps = 0
    while True:
        fits(limbs, dot(first, first), dot(second, second))
        if dot(second, second) < dot(first, first):
            first, second = second, first
        quotient = div_round(dot(first, second), dot(first, first))
        if quotient == 0:
            break
        if steps == cap_euclid(limbs):
            raise Refused("exhausted:euclid")
        second = (second[0] - quotient * first[0], second[1] - quotient * first[1])
        steps += 1
    determinant = first[0] * second[1] - first[1] * second[0]
    if not (in_lattice(n, x, first) and in_lattice(n, x, second) and abs(determinant) == n
            and dot(first, first) <= dot(second, second) and 2 * abs(dot(first, second)) <= dot(first, first)):
        raise Refused("invariant")
    return first + second


def close_vector(n, x, basis, target, limbs):
    """3.3, F6 (b): Babai's rounding of the target (τ, 0) in a basis of Λ."""
    first, second = basis[:2], basis[2:]
    if n < 1 or not 0 <= x < n:
        raise Refused("invariant")
    determinant = first[0] * second[1] - first[1] * second[0]
    if not (in_lattice(n, x, first) and in_lattice(n, x, second) and abs(determinant) == n):
        raise Refused("invariant")
    # (τ, 0) = c₁·b₁ + c₂·b₂ with c₁ = τ·b₂[1]/det and c₂ = −τ·b₁[1]/det.
    numerators = (target * second[1], -target * first[1])
    fits(limbs, *numerators)
    c1, c2 = (div_round(numerator, determinant) for numerator in numerators)
    vector = (c1 * first[0] + c2 * second[0], c1 * first[1] + c2 * second[1])
    fits(limbs, *vector)
    if not in_lattice(n, x, vector):
        raise Refused("invariant")
    for numerator, coefficient in zip(numerators, (c1, c2)):
        if 2 * abs(numerator - coefficient * determinant) > abs(determinant):
            raise Refused("invariant")
    return vector


def lattice_lines(limbs):
    lines = []
    stream = Stream("lattice", limbs)
    half = 1 << (32 * limbs)

    def line(n, x, targets=()):
        result = value_or_refusal(reduce_lattice, n, x, limbs)
        lines.append(["lattice", str(limbs), show(n), show(x), "="] + result)
        if len(result) != 4:
            return
        basis = reduce_lattice(n, x, limbs)
        for target in targets:
            lines.append(["close", str(limbs), show(n), show(x)] + [show(part) for part in basis]
                         + [show(target), "="] + value_or_refusal(close_vector, n, x, basis, target, limbs))

    def targets_for(n):
        return [0, 1, -1, n // 2, n - 1, n, -n, 3 * n + 1, stream.below(n), -stream.below(n), stream.below(n)]

    if limbs == 1:
        # Every lattice of determinant up to 40; up to 9, with every target of two periods.
        for n in range(1, 41):
            for x in range(n):
                line(n, x, range(-n - 1, n + 2) if n <= 9 else (0, 1, n // 2, n - 1, -n - 1))
    cases = [(1, 0), (2, 1), (3, 1)]
    # Neighbours of the Fibonacci sequence: the slowest operands of a Euclidean reduction.
    a, b = 1, 1
    while b.bit_length() < 32 * limbs - 2:
        a, b = b, a + b
    cases += [(b, a), (b, b - a)]
    if limbs <= 2:
        sizes = (20, 30) if limbs == 1 else (50, 62)
    else:
        name, e, f, norm = BY_LIMBS[limbs]
        # The size of the norm of the shortest equivalent ideal (3.7), and the longest a square fits.
        sizes = (((f << e).bit_length() + 1) // 2, 32 * limbs - 2)
    for size in sizes:
        for _ in range(6):
            n = stream.exact(size)
            cases += [(n, stream.below(n))]
        n = prime_from(stream, min(size, 200), 1, 4)
        cases += [(n, 0), (n, 1), (n, n - 1), (n, n // 2), (n, sqrt_mod(n - 1, n, limbs))]
        # A square determinant with a root of it: the lattice of a scaled square.
        root = stream.exact(size // 2)
        cases += [(root * root, root), (root * root, 0)]
    for n, x in cases:
        line(n, x, targets_for(n))
    # Outside the contract: no lattice, or an x outside [0, n).
    for n, x in ((0, 0), (-5, 1), (7, 7), (7, -1), (7, 12)):
        line(n, x)
    # A determinant whose square does not fit is the integer layer's refusal.
    line(half, 1)
    line(half + 12345, half // 3)
    # A basis that is not one of the lattice, for (b): a vector outside it, and a sublattice.
    for n, x, basis in ((7, 3, (7, 0, 1, 1)), (7, 3, (14, 0, -3, 1)), (7, 3, (4, 1, 1, 2)), (7, 9, (7, 0, -3, 1))):
        lines.append(["close", str(limbs), show(n), show(x)] + [show(part) for part in basis] + [show(5), "="]
                     + value_or_refusal(close_vector, n, x, basis, 5, limbs))
    # A basis of the lattice that is not reduced is still taken: (b) asks for a basis.
    lines.append(["close", str(limbs), show(7), show(3), show(7), show(0), show(-3), show(1), show(5), "="]
                 + value_or_refusal(close_vector, 7, 3, (7, 0, -3, 1), 5, limbs))
    # A target so long that a product does not fit.
    n, x = cases[-1]
    basis = reduce_lattice(n, x, limbs)
    long_target = (1 << (64 * limbs)) - 1
    lines.append(["close", str(limbs), show(n), show(x)] + [show(part) for part in basis] + [show(long_target), "="]
                 + value_or_refusal(close_vector, n, x, basis, long_target, limbs))
    return lines


def lines_for(limbs):
    return (uniform_lines(limbs) + sqrt_lines(limbs) + prime_lines(limbs) + cornacchia_lines(limbs)
            + extended_lines(limbs) + lattice_lines(limbs))


def selfcheck():
    """What the section claims of each function, checked on the oracle itself."""
    # F1 is exactly uniform: over every byte string of the length it draws,
    # each value of [0, m) is accepted at the first draw equally often.
    for bound in list(range(1, 300)) + [511, 512, 513, 1000, 65535, 65536]:
        bits = (bound - 1).bit_length()
        count = (bits + 7) // 8
        seen = [0] * bound
        for word in range(1 << (8 * count)):
            value = word & ((1 << bits) - 1)
            if value < bound:
                seen[value] += 1
        assert set(seen) == {1 << (8 * count - bits)}, bound
    # F2 returns a root of every residue and `None` for every non-residue,
    # at each prime below 400; and the oracle's primality test is right there.
    for modulus in range(3, 400, 2):
        prime = all(modulus % d for d in range(3, modulus, 2))
        assert is_prime(modulus) == prime, modulus
        if prime:
            squares = {x * x % modulus for x in range(modulus)}
            for a in range(modulus):
                root = sqrt_mod(a, modulus, 1)
                assert (root is None) == (a not in squares) and (root is None or root * root % modulus == a)
    # F4 returns the one representation of a prime that is 2 or 1 modulo 4, found here by search,
    # and `None` for every other prime.
    for c in range(2, 2000):
        if is_prime(c):
            pairs = [(x, y) for x in range(45) for y in range(x + 1) if x * x + y * y == c]
            assert cornacchia_prime(c, 1) == (pairs[0] if pairs else None) and len(pairs) <= 1, c
    # F5 returns a pair for exactly the targets it can: a product of listed primes times 1 or
    # one prime that is 1 modulo 4. Every pair it returns satisfies the equation.
    for target in range(1, 3000):
        cofactor = target
        for prime in SMALL_PRIMES:
            while cofactor % prime == 0:
                cofactor //= prime
        expected = cofactor == 1 or (is_prime(cofactor) and cofactor % 4 == 1)
        pair = cornacchia_extended(target, 1, 64)
        assert (pair is not None) == expected, target
        assert pair is None or pair[0] ** 2 + pair[1] ** 2 == target
    # F6: the first vector of the reduced basis is a shortest non-zero vector of the lattice, and the
    # second a shortest among those independent of it, found here by search over a box.
    for n in range(1, 60):
        for x in range(n):
            basis = reduce_lattice(n, x, 1)
            first, second = basis[:2], basis[2:]
            reach = math.isqrt(dot(second, second)) + 1
            points = [(a, b) for a in range(-reach, reach + 1) for b in range(-reach, reach + 1)
                      if (a, b) != (0, 0) and in_lattice(n, x, (a, b))]
            assert dot(first, first) == min(dot(point, point) for point in points), (n, x)
            independent = [point for point in points if point[0] * first[1] != point[1] * first[0]]
            assert dot(second, second) == min(dot(point, point) for point in independent), (n, x)


def text():
    lines = ["# Written by scripts/stage3_oracle.py. Do not edit: run it, or run it with --check."]
    for limbs in WIDTHS:
        lines += ["\t".join(fields) for fields in lines_for(limbs)]
    return "\n".join(lines) + "\n"


def measure(made):
    """3.10's row for part 3b, over the lines of the file: what each function did, by width and kind.

    The widths are those of the file: one and two limbs, which hold the
    small and exhaustive cases, and the general width of each parameter set.
    """
    counts = {}
    draws = {}
    limbs = None

    def count(function, kind):
        counts[(limbs, function, kind)] = counts.get((limbs, function, kind), 0) + 1

    for line in made.splitlines()[1:]:
        fields = line.split("\t")
        limbs = int(fields[1])
        name, operands, result = fields[0], fields[2:fields.index("=")], fields[fields.index("=") + 1:]
        refusal = result[0] if not result[0].lstrip("-").startswith("0x") else None
        if name in ("uniform", "symmetric"):
            if refusal:
                count(name, refusal)
            else:
                # The bytes used, in draws of ⌈b(m − 1)/8⌉ bytes. A bound of one draws nothing.
                bound = int(operands[0], 16) if name == "uniform" else 2 * int(operands[0], 16) + 1
                each = ((bound - 1).bit_length() + 7) // 8
                draws.setdefault((limbs, name), []).append(int(result[1]) // each if each else 0)
        elif name == "sqrt":
            a, modulus = (int(operand, 16) for operand in operands)
            if refusal in ("modulus", "invariant", "exhausted:nonresidue"):
                count(name, refusal)
            elif a % modulus == 0:
                count(name, "the residue zero")
            elif refusal == "none":
                count(name, "no root")
            elif modulus % 4 == 3:
                count(name, "a root, modulus 3 modulo 4")
            elif modulus % 8 == 5:
                first = pow(a, (modulus - 1) // 4, modulus) == 1
                count(name, "a root, modulus 5 modulo 8, " + ("first case" if first else "second case"))
            else:
                count(name, "a root, modulus 1 modulo 8")
        elif name == "cornacchia":
            c = int(operands[0], 16)
            if refusal is None:
                count(name, "a pair")
            elif refusal != "none":
                count(name, refusal)
            elif c < 2:
                count(name, "none: below two")
            elif c % 4 != 1:
                count(name, "none: not 1 modulo 4")
            elif not is_prime(c):
                count(name, "none: composite")
            else:
                count(name, "none: a prime, which cannot be")
        elif name == "extended":
            target = int(operands[1], 16)
            cofactor = target
            for prime in SMALL_PRIMES:
                while target > 0 and cofactor % prime == 0:
                    cofactor //= prime
            if refusal is None:
                count(name, "a pair, cofactor one" if cofactor == 1 else "a pair, cofactor a prime")
            elif refusal != "none":
                count(name, refusal)
            elif target < 1:
                count(name, "none: below one")
            elif not is_prime(cofactor):
                count(name, "none: cofactor composite")
            elif cofactor % 4 == 3:
                count(name, "none: cofactor a prime that is 3 modulo 4")
            else:
                count(name, "none: a cofactor with a pair, which cannot be")
    sets = {limbs: name for name, limbs in zip(("p248", "p324", "p376", "p500", "p664"), WIDTHS[2:])}
    for width in WIDTHS:
        print("%d limbs%s" % (width, " (" + sets[width] + ")" if width in sets else ""))
        for (limbs, name), taken in sorted(draws.items()):
            if limbs == width:
                print("  %s: %d calls that returned, %d draws, %.3f a call, most %d, %d on the first draw, %d on none"
                      % (name, len(taken), sum(taken), sum(taken) / len(taken), max(taken), taken.count(1),
                         taken.count(0)))
        for (limbs, function, kind), number in sorted(counts.items()):
            if limbs == width:
                print("  %s: %s: %d" % (function, kind, number))
    return 1 if any("cannot be" in kind for _, _, kind in counts) else 0


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--measure", action="store_true")
    args = parser.parse_args()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    relative = os.path.join("prism-norm-equation", "tests", "data", "number.tsv")
    path = os.path.join(root, relative)
    selfcheck()
    made = text()
    if args.measure:
        return measure(made)
    if args.check:
        with open(path) as handle:
            if handle.read() != made:
                print(f"{relative} is not what scripts/stage3_oracle.py writes", file=sys.stderr)
                return 1
        print("number.tsv: %d lines, as generated" % (made.count("\n") - 1))
        return 0
    with open(path, "w") as handle:
        handle.write(made)
    print("wrote %d lines" % (made.count("\n") - 1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
