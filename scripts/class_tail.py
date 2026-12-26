#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Count the ideal classes admission's guard refuses, at a prime small enough to count them.

A measurement, not a check (SIGNER_SPEC 3.2, the cap `box`; ledger O45).
The guard A11 refuses a class whose reduced form has `F22 > 256·√p`,
which is a least norm `n = F00` below `√p/1024` (3.5.2). At a set's
prime that is too rare to meet: this draws ideals of a prime norm by the
sampler's rule (3.4) at a prime of 61 bits, reduces each by the oracle's
exact step, and counts those with `n < √p/2^k` for each `k` up to 10,
and those the guard refuses.

Usage: class_tail.py IDEALS LABEL
The stream is the oracle's, named by LABEL; runs with different labels
are independent and their counts add.
"""
import sys

import stage3c_oracle as oracle

PRIME_BITS = 61
NORM_BITS = 128
SHIFTS = 10


def next_prime(value):
    """The least prime that is 3 modulo 4 at or above `value`."""
    value |= 3
    while not oracle.is_prime(value):
        value += 4
    return value


def main():
    ideals, label = int(sys.argv[1]), sys.argv[2]
    prime = next_prime(1 << (PRIME_BITS - 1))
    norm = next_prime(1 << (NORM_BITS - 1))
    stream = oracle.Stream("class-tail", label)
    below = [0] * (SHIFTS + 1)
    refused = drawn = 0
    while drawn < ideals:
        y = stream.below(norm)
        root = oracle.sqrt_mod((-prime - y * y) % norm, norm, 8)
        if root is None:
            continue
        x = (norm - root) % norm if stream.bits(1) else root
        form = oracle.terminal_pair(prime, norm, oracle.lift((x, y), norm, prime))[2]
        assert 4 * form[0] * form[1] - form[2] ** 2 - form[3] ** 2 == prime
        drawn += 1
        refused += not oracle.guarded(prime, form)
        for shift in range(SHIFTS + 1):
            below[shift] += form[0] * form[0] << (2 * shift) < prime
    print(f"prime\t{prime}\tnorm\t{norm}\tideals\t{drawn}\trefused\t{refused}")
    for shift, count in enumerate(below):
        print(f"below\t{shift}\t{count}")


if __name__ == "__main__":
    main()
