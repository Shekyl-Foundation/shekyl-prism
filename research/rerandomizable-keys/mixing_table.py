# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Mixing table for SPEC.md section C, at the five Shekyl primes.

Standard library only. Run it with no arguments:

    python3 mixing_table.py

It prints four Markdown tables.

1. The bound of Theorem 1 of ePrint 2026/1169 at l = 2,

       TV <= (1/4) * sqrt((p - 1) / 2^k) * (k + 1/3),

   for the two-hop walk, k = 2e, as bits (-log2 of the bound), beside
   what Proposition 6's rounded condition k >= log2(p) + 2*lambda +
   log2(k) gives when it is solved for lambda at the same k.
2. The least k at which each of the two reaches 128, 192 and 256 bits.
3. The bias of the hop-1 direction selector of SPEC.md B.4 (e + 1 bits
   reduced modulo 3) beside the bound of table 1.
4. The constants of SPEC.md B.3 and B.6: the stream's field width and
   length, and `b0`, the least positive integer with `1 + b0^2` a
   non-square modulo p.

Bits are rounded down to two decimals, so that no printed figure
overstates a bound. The logarithms are computed from exact integers:
`log2_int` is exact to a double's precision for an integer of any size.
"""

import math
import sys

# (name, f, e): p = f * 2^e - 1. The five primes of docs/PARAMETER_SETS.md.
SETS = (
    ("p248", 5, 248),
    ("p324", 3, 324),
    ("p376", 65, 376),
    ("p500", 27, 500),
    ("p664", 17, 664),
)

TARGETS = (128, 192, 256)


def log2_int(n):
    """log2 of a positive integer of any size."""
    assert n > 0
    shift = max(n.bit_length() - 64, 0)
    return shift + math.log2(n >> shift) if shift else math.log2(n)


def floor2(x):
    """x rounded down to two decimals."""
    return math.floor(x * 100) / 100


def theorem1_bits(p, k):
    """-log2 of (1/4) * sqrt((p-1)/2^k) * (k + 1/3)."""
    log_tv = -2 + (log2_int(p - 1) - k) / 2 + math.log2(k + 1 / 3)
    return -log_tv


def proposition6_bits(p, k):
    """lambda solving k = log2(p) + 2*lambda + log2(k)."""
    return (k - log2_int(p) - math.log2(k)) / 2


def least_k(bits_at, p, target):
    k = 2
    while bits_at(p, k) < target:
        k += 1
    return k


def selector_bias_bits(e):
    """-log2 of the distance from uniform of (r mod 3), r uniform on e+1 bits.

    2^(e+1) = 3m + c with c in {1, 2}. The three residues have
    probabilities m/2^(e+1) or (m+1)/2^(e+1), and the total variation
    distance from uniform is exactly (2/3) / 2^(e+1) in both cases.
    """
    n = 1 << (e + 1)
    m, c = divmod(n, 3)
    assert c in (1, 2)
    counts = [m + 1] * c + [m] * (3 - c)
    # Exact: sum |3*count - n| / (2 * 3 * n) = 4 / (6 n) = (2/3)/n.
    assert sum(abs(3 * count - n) for count in counts) == 4
    return (e + 1) - math.log2(2 / 3)


def is_probable_prime(n):
    """Miller-Rabin on fixed bases; a guard against a mistyped prime."""
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = pow(x, 2, n)
            if x == n - 1:
                break
        else:
            return False
    return True


def main():
    rows = []
    for name, f, e in SETS:
        p = f * (1 << e) - 1
        assert is_probable_prime(p), name
        assert p % 4 == 3, name
        rows.append((name, f, e, p))

    print("Table 1. Two hops, k = 2e.")
    print()
    print(
        "| Set | `p` | `log2 p` | `k = 2e` | Theorem 1, bits | "
        "Proposition 6 solved for `lambda`, bits | Difference |"
    )
    print("| --- | --- | ---: | ---: | ---: | ---: | ---: |")
    for name, f, e, p in rows:
        k = 2 * e
        t1 = theorem1_bits(p, k)
        p6 = proposition6_bits(p, k)
        print(
            f"| `{name}` | `{f}*2^{e} - 1` | {log2_int(p):.2f} | {k} | "
            f"{floor2(t1):.2f} | {floor2(p6):.2f} | {p6 - t1:.2f} |"
        )
    print()

    print("Table 2. Least k reaching a target, and one hop.")
    print()
    head = "| Set | `k = 2e` |"
    rule = "| --- | ---: |"
    for target in TARGETS:
        head += f" Theorem 1 >= {target} | Proposition 6 >= {target} |"
        rule += " ---: | ---: |"
    head += " Theorem 1 at one hop, `k = e`, bits |"
    rule += " ---: |"
    print(head)
    print(rule)
    for name, f, e, p in rows:
        line = f"| `{name}` | {2 * e} |"
        for target in TARGETS:
            k1 = least_k(theorem1_bits, p, target)
            k6 = least_k(proposition6_bits, p, target)
            line += f" {k1} | {k6} |"
        one = theorem1_bits(p, e)
        line += f" {floor2(one):.2f} |"
        print(line)
    print()

    print("Table 3. The hop-1 direction selector against the mixing bound.")
    print()
    print(
        "| Set | Selector width `e + 1` | Selector bias, bits | "
        "Theorem 1 at `k = 2e`, bits | Bias below the bound by, bits |"
    )
    print("| --- | ---: | ---: | ---: | ---: |")
    for name, f, e, p in rows:
        bias = selector_bias_bits(e)
        t1 = theorem1_bits(p, 2 * e)
        assert bias > t1, name
        print(
            f"| `{name}` | {e + 1} | {floor2(bias):.2f} | {floor2(t1):.2f} | "
            f"{floor2(bias - t1):.2f} |"
        )
    print()

    print("Table 4. Constants of the stream (B.3) and of the second point (B.6).")
    print()
    print(
        "| Set | `e` | `f` | Field width `W`, bytes | Stream length `3W`, bytes | "
        "`b0` |"
    )
    print("| --- | ---: | ---: | ---: | ---: | ---: |")
    for name, f, e, p in rows:
        width = (e + 1 + 7) // 8
        b0 = 1
        while pow((b0 * b0 + 1) % p, (p - 1) // 2, p) != p - 1:
            b0 += 1
        print(f"| `{name}` | {e} | {f} | {width} | {3 * width} | {b0} |")
    return 0


if __name__ == "__main__":
    sys.exit(main())
