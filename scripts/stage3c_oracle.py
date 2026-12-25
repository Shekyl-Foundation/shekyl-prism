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

`norm-d`: O-3.2 (3.5.1). A root's lift `x`, `y` for the set's norm `D`;
then the terminal pair `U`, `V` Stage 2's exact reduction reaches from the
generic pair `(2D, 0, 0, 0)`, `(x, y, 1, 0)`, and the form entries
`F00`, `F22`, `F20`, `F21` of 2.4.3.

Standard library only.
"""

import argparse
import os
import sys

import stage2c_oracle as stage2
from stage3_oracle import SETS, Bytes, Refused, Stream, show, show_bytes, sqrt_mod

NAMES = tuple(SETS)
# The cap of 3.2 on F7's attempts.
CAP_ROOT = 256
# Roots of norm D reduced at each set, for O-3.2.
NORM_D_ROOTS = 48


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


def stream_bytes(modulus, *label):
    """Enough of a fixed stream for a call to succeed, short of the cap."""
    count = ((modulus - 1).bit_length() + 7) // 8 + 1
    return Stream("root", *label).octets(64 * count)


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
        root = sample_root(norm, prime, Bytes(stream_bytes(norm, name, "norm-d", index)), limbs)
        lifted = lift(root, norm, prime)
        u, v, form = terminal_pair(prime, norm, lifted)
        lines.append(["norm-d", name, show(lifted[0]), show(lifted[1]), "="]
                     + [show(value) for value in (*u, *v, *form)])
    return lines


def lines_for(name):
    return norm_d_lines(name)


def selfcheck():
    """What the section claims, checked on the oracle itself."""
    # D is 3 modulo 4 and not p at every set (3.4), so F7 takes it.
    for name in NAMES:
        assert SETS[name][3] % 4 == 3 and SETS[name][3] != prime_of(name)


def text():
    lines = ["# Written by scripts/stage3c_oracle.py. Do not edit: run it, or run it with --check."]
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
