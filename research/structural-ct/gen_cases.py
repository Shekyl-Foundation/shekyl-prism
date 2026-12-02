#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Case files for the structural-ct probe (standard library only).

For each set writes, into OUT:
  corpus_<set>.tsv  the 56 committed intersection rows of dev fcca2ea, as is
                    (each row with its own public challenge scalar).
  public_<set>.pre.tsv  one fixed key under four public scalars.
  trace_<set>.tsv   one public scalar s0 (the scalar of the first `ok`
                    corpus row) for every row, and secrets that vary: the
                    corpus `ok` and `reject-admission` keys, RANDOM fresh
                    random keys (u, v left as `-` for the probe's `expand`
                    mode), a fresh random valid challenge root mod q0 per
                    row, and INVALID rows whose root breaks r·r̄ + p ≡ 0
                    (the `marked` path).
Usage: gen_cases.py DEV_CHECKOUT OUT SEED RANDOM INVALID
"""
import random
import sys
from pathlib import Path

dev, out, seed, n_random, n_invalid = sys.argv[1], Path(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
sys.path.insert(0, str(Path(dev) / "scripts"))
from stage2c_oracle import signer_parameters  # noqa: E402

SETS = ["p248", "p324", "p376", "p500", "p664"]
rng = random.Random(seed)


def is_prime(n):
    if n < 2:
        return False
    for small in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % small == 0:
            return n == small
    d, s = n - 1, 0
    while d % 2 == 0:
        d, s = d // 2, s + 1
    for _ in range(40):
        x = pow(rng.randrange(2, n - 1), d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def sqrt_mod(a, n):
    """Tonelli–Shanks for prime n; None if a is not a square."""
    a %= n
    if a == 0:
        return 0
    if pow(a, (n - 1) // 2, n) != 1:
        return None
    if n % 4 == 3:
        return pow(a, (n + 1) // 4, n)
    q, s = n - 1, 0
    while q % 2 == 0:
        q, s = q // 2, s + 1
    z = 2
    while pow(z, (n - 1) // 2, n) != n - 1:
        z += 1
    m, c, t, r = s, pow(z, q, n), pow(a, q, n), pow(a, (q + 1) // 2, n)
    while t != 1:
        i, t2 = 0, t
        while t2 != 1:
            t2, i = t2 * t2 % n, i + 1
        b = pow(c, 1 << (m - i - 1), n)
        m, c, t, r = i, b * b % n, t * b * b % n, r * b % n
    return r


def lift(x, y, m):
    """x even, y odd, both in [0, 2m): the convention of the corpus."""
    return x + (x % 2) * m, y + (1 - y % 2) * m


def gaussian_root(p, m):
    while True:
        y = rng.randrange(m)
        x = sqrt_mod(-p - y * y, m)
        if x is not None:
            x, y = lift(x, y, m)
            assert (x * x + y * y + p) % (4 * m) == 0
            return x, y


def h(v):
    return ("-" if v < 0 else "") + format(abs(v), "x")


def main():
    global rng
    out.mkdir(parents=True, exist_ok=True)
    public_rows = []
    for name in SETS:
        e, p, _ = signer_parameters(name)
        rows = (Path(dev) / f"prism-vectors/data/signer/intersection/{name}.tsv").read_text().splitlines()
        corpus = [r.split("\t")[:3] for r in rows]
        (out / f"corpus_{name}.tsv").write_text("".join(f"{a}\t{b}\t{c}\n" for a, b, c in corpus))
        ok = [c for c in corpus if c[1] == "ok"]
        s0 = int(ok[0][2].split()[11], 16)
        q0 = (1 << (2 * e - 5)) - s0 * s0
        assert q0 % 4 == 3 and is_prime(q0)
        lines = []
        for cname, verdict, inputs in corpus:
            if verdict not in ("ok", "reject-admission"):
                continue
            f = inputs.split()
            xq, yq = gaussian_root(p, q0)
            lines.append((f"corpus:{cname}", verdict, f[:11] + [h(s0), h(xq), h(yq)]))
        bits = sorted({int(c[2].split()[0], 16).bit_length() for c in ok if c[0].startswith("rand")})
        for i in range(n_random + n_invalid):
            while True:
                b = rng.choice(bits)
                n = rng.randrange(1 << (b - 1), 1 << b) | 1
                if is_prime(n):
                    break
            xn, yn = gaussian_root(p, n)
            if i < n_random:
                xq, yq = gaussian_root(p, q0)
                lines.append((f"random{i}", "ok", [h(n), h(xn), h(yn)] + ["-"] * 8 + [h(s0), h(xq), h(yq)]))
            else:
                while True:
                    xq, yq = lift(rng.randrange(q0), rng.randrange(q0), q0)
                    if (xq * xq + yq * yq + p) % q0:
                        break
                lines.append((f"invalid{i}", "marked", [h(n), h(xn), h(yn)] + ["-"] * 8 + [h(s0), h(xq), h(yq)]))
        (out / f"trace_{name}.pre.tsv").write_text("".join(f"{a}\t{b}\t{' '.join(c)}\n" for a, b, c in lines))
        public_rows.append((name, p, e, ok, lines))
        print(name, "s0 bits", s0.bit_length(), "q0 bits", q0.bit_length(), "rows", len(lines))
    # Public-variance file: one fixed key (the first random key of the
    # trace file) under four different public scalars (corpus `ok` rows 0..3),
    # each with a fresh root mod its own q. A separate generator, so the
    # files above do not depend on it.
    rng = random.Random(seed + 1)
    for name, p, e, ok, lines in public_rows:
        key = next(c for n_, v, c in lines if n_.startswith("random"))
        rows = []
        for j, (_, _, inputs) in enumerate(ok[:4]):
            s = int(inputs.split()[11], 16)
            q = (1 << (2 * e - 5)) - s * s
            xq, yq = gaussian_root(p, q)
            rows.append((f"public{j}", "ok", key[:11] + [h(s), h(xq), h(yq)]))
        (out / f"public_{name}.pre.tsv").write_text("".join(f"{a}\t{b}\t{' '.join(c)}\n" for a, b, c in rows))


main()
