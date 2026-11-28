#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
# All rights reserved.
# BSD-3-Clause
"""D16 / O39: widths of GuardedIdeal::admit and ::intersection at all five sets.

Research only (exp/width-terminal-checkers). Three columns per site:

  proven   an upper bound from the admitted-input hypotheses (A1-A11) and
           the geometry of N4, derived in REPORT.md section 2 and computed
           here in exact integers;
  attained the largest magnitude the instrumented mirror (mirror.py) saw over
           the committed corpus plus an adversarial boundary search;
  capacity 64 * limbs of the container the code uses (W or 2W limbs).

The mirror is first checked against dev's committed ideals and guarded
fixtures (admission verdicts, all nine intersection outputs, the admission
boundary shear). Exit status 1 if any proven bound reaches its capacity, if
an attained value exceeds its proven bound, or if the mirror disagrees with
a fixture.

Usage: widths.py --dev DEV_CHECKOUT [--seed S] [--roots K] [--quick] [--sets a,b] [--slack BITS] [--out DIR]
"""
import argparse
import json
import random
import sys
from math import isqrt
from pathlib import Path

import mirror as M

# ------------------------------------------------------------ arithmetic
def is_prime(n, rounds=40):
    if n < 2:
        return False
    for sp in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % sp == 0:
            return n == sp
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    rng = random.Random(n)
    for _ in range(rounds):
        a = rng.randrange(2, n - 1)
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def sqrt_mod(a, p):
    """Tonelli-Shanks; None for a non-residue."""
    a %= p
    if a == 0:
        return 0
    if pow(a, (p - 1) // 2, p) != 1:
        return None
    if p % 4 == 3:
        return pow(a, (p + 1) // 4, p)
    q, s = p - 1, 0
    while q % 2 == 0:
        q //= 2
        s += 1
    z = 2
    while pow(z, (p - 1) // 2, p) != p - 1:
        z += 1
    m, c, t, r = s, pow(z, q, p), pow(a, q, p), pow(a, (q + 1) // 2, p)
    while t != 1:
        i, tt = 0, t
        while tt != 1:
            tt = tt * tt % p
            i += 1
        b = pow(c, 1 << (m - i - 1), p)
        m, c, t, r = i, b * b % p, t * b * b % p, r * b % p
    return r


def bits(x):
    return abs(x).bit_length()


def isqrt_ceil(x):
    r = isqrt(x)
    return r if r * r == x else r + 1


# ----------------------------------------------------- Gaussian lattice
def gmul(a, b):
    return (a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0])


def gscale(k, w):
    """k * w for a Gaussian k = (k0, k1): k0*w + k1*J(w)."""
    jw = M.rotate(w)
    return [k[0] * x + k[1] * y for x, y in zip(w, jw)]


def vadd(a, b):
    return [x + y for x, y in zip(a, b)]


def reduce_exact(p, u, v):
    """Exact Gaussian Lagrange (stage2c_oracle semantics, half-up)."""
    if M.n4(p, v) < M.n4(p, u):
        u, v = v, u
    while True:
        a = M.n4(p, u)
        ju = M.rotate(u)
        h0 = sum(x * y for x, y in zip(v[:2], u[:2])) + p * sum(x * y for x, y in zip(v[2:], u[2:]))
        h1 = sum(x * y for x, y in zip(v[:2], ju[:2])) + p * sum(x * y for x, y in zip(v[2:], ju[2:]))
        m0 = (2 * h0 + a) // (2 * a)
        m1 = (2 * h1 + a) // (2 * a)
        v = [x - m0 * y - m1 * z for x, y, z in zip(v, u, ju)]
        if M.n4(p, v) < a:
            u, v = v, u
        elif m0 == 0 and m1 == 0:
            return u, v


# ------------------------------------------------------------- corpus
def read_corpus(dev, name):
    """Dev's committed ideals and the guarded fixtures they must produce."""
    h = lambda s: -int(s[1:], 16) if s.startswith("-") else int(s, 16)
    ideals = [[h(f) for f in line.split()] for line in
              (dev / "shekyl-prism/examples/stage2c/ideals" / f"{name}.txt").read_text().splitlines()]
    guarded = []
    for line in (dev / "shekyl-prism/examples/stage2c/vectors" / f"{name}.txt").read_text().splitlines():
        tok, *rest = line.split()
        if tok == "prered-guard256":
            vals = [h(f) for f in rest]
            guarded.append((vals[0], vals[1:5], vals[5:9]))
    bound = {}
    for line in (dev / "shekyl-prism/examples/stage2c/admission-boundaries.txt").read_text().splitlines():
        n, shear, s, factor = line.split()
        bound[n] = int(shear)
    return ideals, guarded, bound[name]


def validate(dev, name, log):
    e, p, W, B = M.params(name)
    ideals, guarded, shear = read_corpus(dev, name)
    assert len(ideals) == len(guarded) == 6
    traces = []
    for row, (t_exp, u_exp, v_exp) in zip(ideals, guarded):
        n, x, y, *rest = row
        u, v, s, xq, yq = rest[:4], rest[4:8], rest[8], rest[9], rest[10]
        hnf = M.generic_hnf(n, x, y)
        ok, ta = M.admit(name, n, hnf, u, v)
        if not ok:
            raise SystemExit(f"{name}: mirror refuses a committed ideal")
        ok, (tn, first, second), ti = M.intersection(name, n, u, v, s, [xq, yq])
        if not ok or (tn, first, second) != (t_exp, u_exp, v_exp):
            raise SystemExit(f"{name}: mirror intersection differs from the guarded fixture")
        traces += [ta, ti]
        # Negative controls: the mirror must refuse what admission refuses.
        assert not M.admit(name, n, hnf, [3 * c for c in u], [3 * c for c in v])[0]
        bad = [c[:] for c in hnf]
        bad[2][0] += 1
        assert not M.admit(name, n, bad, u, v)[0]
        assert not M.admit(name, n, hnf, u, u)[0]
        assert not M.admit(name, -n, hnf, u, v)[0]
        assert not M.intersection(name, n, u, v, s, [0, 0])[0]
    # The committed admission boundary: last shear inside the guard admits.
    n, x, y, *rest = ideals[0]
    u, v = rest[:4], rest[4:8]
    hnf = M.generic_hnf(n, x, y)
    inside = [b + (shear - 1) * a for a, b in zip(u, v)]
    outside = [b + shear * a for a, b in zip(u, v)]
    assert M.admit(name, n, hnf, u, inside)[0] and not M.admit(name, n, hnf, u, outside)[0]
    log(f"{name}: mirror agrees with dev's 6 ideals, 6 guarded fixtures, 5 controls each, "
        f"and the boundary shear {shear}")
    return traces


# ---------------------------------------------------- proven bounds
def proven(name):
    """Upper bound on |value| at each site, for an admitted input.

    REPORT.md section 2 derives each line. G bounds N4(u) <= N4(v); r1 and
    r2 bound |z1| and |z2| of a pair vector."""
    e, p, W, B = M.params(name)
    nmax = (1 << B) - 1
    q = (1 << (2 * e - 5)) - 1            # q < 2^(2e-5)
    R = 1 << (64 * W)
    G = isqrt(p * (1024 * nmax) ** 2)     # N4(v)^2 <= p (1024 N)^2
    r1 = isqrt(G)                         # |z1(x)|^2 <= N4(x)
    r2 = isqrt(G // p)                    # p |z2(x)|^2 <= N4(x)
    P = 2 * nmax                          # every pivot divides 2N; entries < pivot
    hz = isqrt_ceil(2 * P * P)            # |z1|, |z2| of an HNF column (entries <= 2N)
    GH = (p + 1) * G // 4 + 1             # N4(H x) = (p+1) N4(x) / 4
    h1, h2 = isqrt_ceil(GH), isqrt_ceil(GH // p + 1)
    m = (p >> 1) + 1
    det_uv = isqrt_ceil(G * G // p + 1)   # |z1 X||z2 Y| + |z1 Y||z2 X| <= sqrt(N4X N4Y / p)
    cross_hnf = hz * (r1 + r2)            # |z1 w||z2 v| + |z1 v||z2 w|, w a column
    cross_h = isqrt_ceil(GH * G // p + 1)
    d = 2 * nmax                          # |det(u, v)| = 2N
    gam = (q - 1) // 2
    b = {
        "admit.input": max(P, r1),
        "admit.n2": nmax ** 2,
        "admit.det.mul": det_uv, "admit.det.sum": det_uv, "admit.det": det_uv,
        "admit.index": 4 * nmax ** 2, "admit.det.abs2": 4 * nmax ** 2,
        "admit.hnf_index": 4 * nmax ** 2,
        "admit.member.hnf.cross.mul": cross_hnf, "admit.member.hnf.cross.sum": cross_hnf,
        "admit.member.hnf.cross": cross_hnf,
        "admit.member.hnf.dividend.mul": cross_hnf * d, "admit.member.hnf.dividend.sum": cross_hnf * d,
        "admit.member.hnf.multiply_back": cross_hnf * d // 4,
        "admit.H.m": m, "admit.H.twice": r1 + r2, "admit.H.m_times": m * r2,
        "admit.H.image": h1,
        "admit.member.H.cross.mul": cross_h, "admit.member.H.cross.sum": cross_h,
        "admit.member.H.cross": cross_h,
        "admit.member.H.dividend.mul": cross_h * d, "admit.member.H.dividend.sum": cross_h * d,
        "admit.member.H.multiply_back": cross_h * d // 4,
        "admit.N4.mul": G, "admit.N4.sum": G, "admit.N4.times_p": G, "admit.N4": G,
        "admit.guard.cap": nmax << 10, "admit.guard.cap2": (nmax << 10) ** 2,
        "admit.guard.rhs": p * (nmax << 10) ** 2, "admit.guard.lhs": p * (nmax << 10) ** 2,
        "isect.setup.r2": 2 * q,
        "isect.mont.product": q * q, "isect.mont.q_lo": q * (R - 1),
        "isect.mont.difference": q * (R - 1), "isect.mont.reduced": 2 * q,
        "isect.ring.add": 2 * q, "isect.ring.sub": 2 * q, "isect.centered": q,
        "isect.gamma": gam, "isect.gamma_times_coordinate": gam * r1,
        "isect.second.partial": r1 + gam * r1,
        "isect.second": r1 + isqrt_ceil(2 * gam * gam) * r1,
        "isect.first": q * r1, "isect.norm": nmax * q,
    }
    # Fallback without the normal-form theorem (pivots only bounded by 4N^2).
    P4 = 4 * nmax ** 2
    hz4 = isqrt_ceil(2 * P4 * P4)
    fallback = {"admit.member.hnf.dividend.sum": hz4 * (r1 + r2) * d,
                "admit.input": max(P4, r1)}
    return b, fallback


# ------------------------------------------------------- adversary
def next_prime_below(x):
    n = x - 1 if x % 2 == 0 else x - 2
    while not is_prime(n):
        n -= 2
    return n


def roots_of_norm(rng, p, n, count, prefer_large_x):
    """(x, y) with x even, y odd in [0, 2n) and x^2 + y^2 + p = 0 mod 4n (n prime)."""
    out = []
    while len(out) < count:
        x = (2 * n - 2 - 2 * rng.randrange(0, 1 << 12)) if prefer_large_x else 2 * rng.randrange(0, n)
        y = sqrt_mod(-p - x * x, n)
        if y is None:
            continue
        for yy in (y, n - y):
            yy = yy if yy % 2 else yy + n   # odd lift into [0, 2n)
            if 0 < yy < 2 * n and (x * x + yy * yy + p) % (4 * n) == 0:
                out.append((x, yy))
    return out


def guard_scale(p, n, b1, b2, direction):
    """Largest t with N4(b2 + round(t*direction) * b1) inside the guard."""
    def vec(t):
        k = (round(t * direction[0]), round(t * direction[1]))
        return vadd(b2, gscale(k, b1)), k
    lo, hi = 0.0, 1.0
    while M.guard_ok(p, n, vec(hi)[0]):
        lo, hi = hi, hi * 2
        if hi > 2.0 ** 400:
            break
    for _ in range(200):
        mid = (lo + hi) / 2
        if M.guard_ok(p, n, vec(mid)[0]):
            lo = mid
        else:
            hi = mid
    return vec(lo)


def candidates(name, rng, n, x, y, ndir):
    """Admitted pairs of one ideal at the guard boundary."""
    e, p, W, B = M.params(name)
    u0, v0 = reduce_exact(p, [2 * n, 0, 0, 0], [x, y, 1, 0])
    units = [(1, 0), (0, 1), (-1, 0), (0, -1)]
    small = [(a, b) for a in range(-2, 3) for b in range(-2, 3)]
    out = [(u0, v0)]
    bases = [(u0, v0), (v0, u0)]
    for k in rng.sample(small, 6):
        bases.append((vadd(u0, gscale(k, v0)), v0))
        bases.append((vadd(v0, gscale(k, u0)), u0))
    import math
    for b1, b2 in bases:
        for _ in range(ndir):
            th = rng.uniform(0, 2 * math.pi)
            v, k = guard_scale(p, n, b1, b2, (math.cos(th), math.sin(th)))
            if M.n4(p, b1) <= M.n4(p, v):
                out.append((b1, v))
            for eps in units:      # both vectors at the boundary: u = v - eps*b1
                w = vadd(v, [-c for c in gscale(eps, b1)])
                if 0 < M.n4(p, w) <= M.n4(p, v):
                    out.append((w, v))
    return out


def merge(acc, trace, tag):
    for site, (mag, limbs, kind) in trace.sites.items():
        slot = acc.get(site)
        if slot is None or mag > slot[0]:
            acc[site] = [mag, limbs, kind, tag]


def search(name, rng, quick, nroots, log):
    e, p, W, B = M.params(name)
    acc = {}
    norms = [next_prime_below(1 << B)]
    norms.append(next_prime_below(norms[0]))
    nideal = 2 if quick else 6
    ndir = 3 if quick else 12
    admitted = 0
    pool = []
    for n in norms:
        for j, (x, y) in enumerate(roots_of_norm(rng, p, n, nideal, prefer_large_x=True)
                                   + roots_of_norm(rng, p, n, nideal, prefer_large_x=False)):
            hnf = M.generic_hnf(n, x, y)
            for u, v in candidates(name, rng, n, x, y, ndir):
                ok, t = M.admit(name, n, hnf, u, v)
                if not ok:
                    continue
                admitted += 1
                merge(acc, t, f"N={bits(n)}b root#{j}")
                pool.append((max(abs(c) for c in u + v), n, u, v))
    log(f"{name}: {admitted} admitted adversarial inputs at N = 2^{B} - small")
    # Intersection: the widest admitted pairs, the largest prime degrees, and the
    # roots that push |gamma| and |second| furthest.
    pool.sort(key=lambda r: -r[0])
    qs = []
    s = 1
    while len(qs) < (1 if quick else 2):
        q = M.degree(name, s)
        if q.bit_length() == 2 * e - 5 and is_prime(q):
            qs.append((s, q))
        s += 2
    runs = 0
    for _, n, u, v in pool[: (2 if quick else 6)]:
        for s, q in qs:
            best = {}
            tried = 0
            while tried < nroots:
                r0 = rng.randrange(q)
                r1 = sqrt_mod(-p - r0 * r0, q)
                if r1 is None:
                    continue
                tried += 1
                ru = ((u[0] - u[2] * r0 + u[3] * r1) % q, (u[1] - u[2] * r1 - u[3] * r0) % q)
                rv = ((v[0] - v[2] * r0 + v[3] * r1) % q, (v[1] - v[2] * r1 - v[3] * r0) % q)
                inv = pow(rv[0] ** 2 + rv[1] ** 2, -1, q)
                g = [(-(ru[0] * rv[0] + ru[1] * rv[1]) * inv) % q, (-(ru[1] * rv[0] - ru[0] * rv[1]) * inv) % q]
                g = [x - q if x > q // 2 else x for x in g]
                sec = max(abs(u[k] + g[0] * v[k] + g[1] * M.rotate(v)[k]) for k in range(4))
                for key, val in (("g0", abs(g[0])), ("g1", abs(g[1])), ("sec", sec)):
                    if val > best.get(key, (0,))[0]:
                        best[key] = (val, [r0, r1])
            for key, (_, root) in best.items():
                ok, _, t = M.intersection(name, n, u, v, s, root)
                assert ok, "an admitted key with a true root must intersect"
                runs += 1
                merge(acc, t, f"s={s} best-{key}")
    log(f"{name}: {runs} adversarial intersections ({nroots} roots sampled per key and degree)")
    return acc


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--dev", type=Path, required=True)
    ap.add_argument("--seed", type=int, default=20261128)
    ap.add_argument("--roots", type=int, default=4000)
    ap.add_argument("--quick", action="store_true")
    ap.add_argument("--sets", default=",".join(M.WIDTH))
    ap.add_argument("--out", type=Path)
    ap.add_argument("--slack", type=int, default=0,
                    help="require this many spare bits under each capacity (a sensitivity control)")
    a = ap.parse_args()
    M.load(a.dev)
    lines = []
    log = lambda s: (print(s, flush=True), lines.append(s))
    failures = []
    rows = []
    summary = {}
    for name in a.sets.split(","):
        rng = random.Random(f"{a.seed}-{name}")
        e, p, W, B = M.params(name)
        acc = {}
        for t in validate(a.dev, name, log):
            merge(acc, t, "corpus")
        corpus = {k: v[0] for k, v in acc.items()}
        for k, v in search(name, rng, a.quick, a.roots, log).items():
            if k not in acc or v[0] > acc[k][0]:
                acc[k] = v
        bound, fallback = proven(name)
        L = p.bit_length()
        for site in sorted(acc):
            mag, limbs, kind, tag = acc[site]
            cap = 64 * limbs
            pb = bound.get(site)
            if kind == "ordinary" and pb is None:
                failures.append(f"{name} {site}: no proven bound")
            if pb is not None and mag > pb:
                failures.append(f"{name} {site}: attained {bits(mag)} b above proven {bits(pb)} b")
            if pb is not None and kind == "ordinary" and bits(pb) + a.slack > cap:
                failures.append(f"{name} {site}: proven {bits(pb)} b + slack {a.slack} exceeds {cap} b")
            rows.append([name, site, kind, limbs, cap, bits(corpus.get(site, 0)), bits(mag),
                         bits(pb) if pb is not None else "", (cap - bits(pb)) if pb is not None else "", tag])
        for site, fb in fallback.items():
            if bits(fb) > 64 * (2 * W if site != "admit.input" else W):
                failures.append(f"{name} {site}: fallback bound {bits(fb)} b exceeds its container")
        summary[name] = {"L": L, "B": B, "W": W, "2.5L+79": int(2.5 * L + 79),
                         "fallback": {k: bits(v) for k, v in fallback.items()}}
    head = ["set", "site", "kind", "limbs", "capacity_bits", "corpus_bits", "attained_bits",
            "proven_bits", "margin_bits", "attained_at"]
    if a.out:
        a.out.mkdir(parents=True, exist_ok=True)
        with open(a.out / "widths.tsv", "w") as f:
            f.write("\t".join(head) + "\n")
            for r in rows:
                f.write("\t".join(map(str, r)) + "\n")
        (a.out / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")
        (a.out / "widths.log").write_text("\n".join(lines) + "\n" + "\n".join(failures) + "\n")
    for r in rows:
        print("\t".join(map(str, r)))
    for f in failures:
        print("FAIL", f)
    print("verdict:", "FAIL" if failures else "PASS", f"({len(rows)} site rows)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
