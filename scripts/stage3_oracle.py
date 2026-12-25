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

Part 3b: F1 (`uniform`, `symmetric`).

Standard library only.
"""

import argparse
import hashlib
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


def lines_for(limbs):
    return uniform_lines(limbs)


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


def text():
    lines = ["# Written by scripts/stage3_oracle.py. Do not edit: run it, or run it with --check."]
    for limbs in WIDTHS:
        lines += ["\t".join(fields) for fields in lines_for(limbs)]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    relative = os.path.join("prism-norm-equation", "tests", "data", "number.tsv")
    path = os.path.join(root, relative)
    selfcheck()
    made = text()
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
