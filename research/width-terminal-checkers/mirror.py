#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
# All rights reserved.
# BSD-3-Clause
"""Instrumented integer mirror of GuardedIdeal::admit and ::intersection.

Research only (exp/width-terminal-checkers). The functions follow
shekyl-prism/src/ideal/{mod,geometry}.rs at dev fcca2ea operation by
operation, in sign-and-magnitude integers of a stated limb count, and
record the magnitude of every value an operation produces under a site
name. A value at or above 2^(64*limbs) is an overflow, as prism-int's
mark. `mul_low` results are reduced by design and are recorded as
modular sites.
"""
from math import isqrt

# name: (e, f, W). W is IdealSet<W, 2W> of shekyl-prism/src/ideal/mod.rs.
# e and f are read from dev's prism-vectors/data/signer/<set>.txt by load().
WIDTH = {"p248": 11, "p324": 14, "p376": 16, "p500": 21, "p664": 27}
SETS = {}


def load(dev):
    for name, w in WIDTH.items():
        row = {}
        for line in (dev / "prism-vectors/data/signer" / f"{name}.txt").read_text().splitlines():
            f = line.split()
            if len(f) == 2 and f[0] in ("e", "f"):
                row[f[0]] = int(f[1])
        SETS[name] = (row["e"], row["f"], w)
    # The section 2.1.2 bit lengths L of p, as a cross-check of the files.
    assert [((f << e) - 1).bit_length() for e, f, _ in SETS.values()] == [251, 326, 383, 505, 669]
ORDER_DENOMINATOR_BITS = 1
DENOMINATOR_SQUARE_BITS = 2
GUARD_BITS = 8
Q4_SLACK_BITS = 32


def params(name):
    e, f, w = SETS[name]
    p = (f << e) - 1
    b = (p.bit_length() + 1) // 2 + Q4_SLACK_BITS
    return e, p, w, b


class Trace:
    """Largest magnitude per site, with the container it lives in."""

    def __init__(self):
        self.sites = {}   # site -> [max_abs, limbs, kind]
        self.overflow = False

    def rec(self, site, value, limbs, kind="ordinary"):
        mag = abs(value)
        if kind == "ordinary" and mag >> (64 * limbs):
            self.overflow = True
        slot = self.sites.get(site)
        if slot is None:
            self.sites[site] = [mag, limbs, kind]
        else:
            assert slot[1] == limbs and slot[2] == kind, site
            if mag > slot[0]:
                slot[0] = mag
        return value


def low(value, limbs):
    return abs(value) % (1 << (64 * limbs))


# ---------------------------------------------------------------- admit
def product(t, site, lim, x, y):
    a, b = x
    c, d = y
    ac = t.rec(site + ".mul", a * c, lim)
    bd = t.rec(site + ".mul", b * d, lim)
    ad = t.rec(site + ".mul", a * d, lim)
    bc = t.rec(site + ".mul", b * c, lim)
    return [t.rec(site + ".sum", ac - bd, lim), t.rec(site + ".sum", ad + bc, lim)]


def cross(t, site, lim, u, v):
    a, b, c, d = u
    e, f, g, h = v
    x = product(t, site, lim, (a, b), (g, h))
    y = product(t, site, lim, (e, f), (c, d))
    return [t.rec(site, x[0] - y[0], lim), t.rec(site, x[1] - y[1], lim)]


def rotate(v):
    return [-v[1], v[0], -v[3], v[2]]


def inverse_odd(t, site, x, lim):
    """geometry::inverse_odd: Newton modulo 2^(64*lim), fixed count."""
    mod = 1 << (64 * lim)
    mx = mod - 1
    y = 1
    for _ in range(((lim * 64) - 1).bit_length()):   # log2(next_pow2(64*lim))
        # Part of the modular category: 2 minus a low product, and its
        # complement modulo 2^(64*lim). For odd x the low product is odd, so
        # |diff| >= 1 and the complement is at most 2^(64*lim) - 1: it fits.
        diff = t.rec(site + ".diff", 2 - low(x * y, lim), lim, "modular")
        comp = t.rec(site + ".complement", mx - abs(diff) + 1, lim, "modular")
        assert x % 2 == 0 or (abs(diff) < mod and comp < mod)
        sel = comp if diff < 0 else diff
        y = t.rec(site + ".x", low(y * sel, lim), lim, "modular")
    return y


def contains(t, site, D, span, w):
    u, v, conj, n2, inv = span
    ok = n2 & 1 == 1
    for num in (cross(t, site + ".cross", D, w, v), cross(t, site + ".cross", D, u, w)):
        for z in product(t, site + ".dividend", D, num, conj):
            mag = abs(z) >> DENOMINATOR_SQUARE_BITS
            q = t.rec(site + ".quotient", low(mag * inv, D), D, "modular")
            back = t.rec(site + ".multiply_back", q * n2, D)
            ok = ok and (abs(z) & 3) == 0 and back == mag
    return ok


def left_half_i_plus_j(t, D, col, m):
    a, b, c, d = col
    tr = t.rec("admit.H.twice", a - d, D)
    ti = t.rec("admit.H.twice", b - c, D)
    integral = tr & 1 == 0 and ti & 1 == 0
    sgn = lambda x: -1 if x < 0 else 1
    real = sgn(tr) * (abs(tr) >> 1)
    imag = -(sgn(ti) * (abs(ti) >> 1))
    mc = t.rec("admit.H.m_times", m * c, D)
    md = t.rec("admit.H.m_times", m * d, D)
    image = [t.rec("admit.H.image", imag - mc, D), t.rec("admit.H.image", real + md, D), real, imag]
    return image, integral


def hermitian(t, site, D, x, y, p):
    def pair(i):
        a, b, c, d = x[i], x[i + 1], y[i], y[i + 1]
        ac = t.rec(site + ".mul", a * c, D)
        bd = t.rec(site + ".mul", b * d, D)
        bc = t.rec(site + ".mul", b * c, D)
        ad = t.rec(site + ".mul", a * d, D)
        return t.rec(site + ".sum", ac + bd, D), t.rec(site + ".sum", bc - ad, D)
    r, i = pair(0)
    s, j = pair(2)
    sp = t.rec(site + ".times_p", s * p, D)
    jp = t.rec(site + ".times_p", j * p, D)
    return t.rec(site, r + sp, D), t.rec(site, i + jp, D)


def admit(name, norm, hnf, u, v, t=None):
    """Returns (admitted, trace). hnf is four columns, each a 4-list."""
    t = t or Trace()
    e, p, W, B = params(name)
    D = 2 * W
    for x in [norm, *u, *v, *(y for c in hnf for y in c)]:
        t.rec("admit.input", x, W)
    limit = 1 << B
    n = norm
    n2 = t.rec("admit.n2", n * n, D)
    det = cross(t, "admit.det", D, u, v)
    index = t.rec("admit.index", n2 << DENOMINATOR_SQUARE_BITS, D)
    d0 = t.rec("admit.det.abs2", det[0] * det[0], D)
    d1 = t.rec("admit.det.abs2", det[1] * det[1], D)
    abs2 = t.rec("admit.det.abs2", d0 + d1, D)
    ok = norm & 1 == 1 and norm >= 0 and norm < limit and abs2 == index
    inv = inverse_odd(t, "admit.inverse", n2, D)
    span = (u, v, [det[0], -det[1]], n2, inv)
    hnf_index = 1
    for j, col in enumerate(hnf):
        ok = ok and 0 < col[j]
        hnf_index = t.rec("admit.hnf_index", hnf_index * col[j], D)
        for i, x in enumerate(col):
            if i < j:
                ok = ok and x >= 0 and x < hnf[i][i]
            if i > j:
                ok = ok and x == 0
        ok = contains(t, "admit.member.hnf", D, span, col) and ok
    ok = ok and hnf_index == index
    m = t.rec("admit.H.m", (p >> 1) + 1, D)
    for w in (u, v):
        for col in (w, rotate(w)):
            image, integral = left_half_i_plus_j(t, D, col, m)
            ok = contains(t, "admit.member.H", D, span, image) and integral and ok
    a = hermitian(t, "admit.N4", D, u, u, p)[0]
    c = hermitian(t, "admit.N4", D, v, v, p)[0]
    cap = t.rec("admit.guard.cap", n << (DENOMINATOR_SQUARE_BITS + GUARD_BITS), D)
    cap2 = t.rec("admit.guard.cap2", cap * cap, D)
    rhs = t.rec("admit.guard.rhs", p * cap2, D)
    lhs = t.rec("admit.guard.lhs", c * c, D)
    ok = ok and 0 < a and not (c < a) and not (rhs < lhs)
    return (ok and not t.overflow), t


# --------------------------------------------------------- intersection
class Ring:
    """Modulus<W, D> of mod.rs: Montgomery modulo the public q, R = 2^(64W)."""

    def __init__(self, t, q, W):
        self.t, self.q, self.W, self.D = t, q, W, 2 * W
        R = 1 << (64 * W)
        r = (1 << (64 * W - 1)) % q
        r = (r << 1) % q
        r2 = r
        for _ in range(64 * W):
            r2 = t.rec("isect.setup.r2", r2 << 1, W)   # public Int, unwrap
            if r2 >= q:
                r2 -= q
        self.inverse = inverse_odd(t, "isect.setup.inverse", q, W)
        assert self.inverse * q % R == 1
        self.one, self.r2, self.R = r, r2, R

    def mul(self, x, y):
        t, W, D = self.t, self.W, self.D
        tt = t.rec("isect.mont.product", x * y, D)
        lo = t.rec("isect.mont.lo", low(low(tt, W) * self.inverse, W), W, "modular")
        ql = t.rec("isect.mont.q_lo", self.q * lo, D)
        d = t.rec("isect.mont.difference", tt - ql, D)
        assert abs(d) % self.R == 0
        z = (abs(d) >> (64 * W)) * (-1 if d < 0 else 1)
        t.rec("isect.mont.reduced", z, W)
        zq = t.rec("isect.mont.reduced", z + self.q, W)
        return zq if z < 0 else z

    def add(self, x, y):
        z = self.t.rec("isect.ring.add", x + y, self.W)
        zq = self.t.rec("isect.ring.add", z - self.q, self.W)
        return z if z < self.q else zq

    def sub(self, x, y):
        z = self.t.rec("isect.ring.sub", x - y, self.W)
        zq = self.t.rec("isect.ring.sub", z + self.q, self.W)
        return zq if z < 0 else z

    def encode(self, x):
        r = 0
        mag = abs(x)
        for bit in reversed(range(64 * self.W)):
            r = self.add(r, r)
            r1 = self.add(r, 1)
            r = r1 if (mag >> bit) & 1 else r
        neg = self.sub(0, r)
        r = neg if x < 0 else r
        return self.mul(r, self.r2)

    def centered(self, r):
        x = self.mul(r, 1)
        xq = self.t.rec("isect.centered", x - self.q, self.W)
        return xq if (self.q >> 1) < x else x

    def residue(self, w, root):
        a, b, c, d = (self.encode(x) for x in w)
        return [self.add(self.sub(a, self.mul(c, root[0])), self.mul(d, root[1])),
                self.sub(self.sub(b, self.mul(c, root[1])), self.mul(d, root[0]))]


def degree(name, s):
    e = SETS[name][0]
    return (1 << (2 * e - 5)) - s * s


def intersection(name, norm, u, v, s, root, t=None):
    """Mirror of ::intersection after the public checks. Returns
    (ok, (T, first, second), trace). q must be prime with 2e-5 bits."""
    t = t or Trace()
    e, p, W, B = params(name)
    q = degree(name, s)
    assert q.bit_length() == 2 * e - 5
    ring = Ring(t, q, W)
    root = [ring.encode(x) for x in root]
    pe = ring.encode(p)
    ok = ring.add(pe, ring.add(ring.mul(root[0], root[0]), ring.mul(root[1], root[1]))) == 0
    ru = ring.residue(u, root)
    rv = ring.residue(v, root)
    nrm = ring.add(ring.mul(rv[0], rv[0]), ring.mul(rv[1], rv[1]))
    exponent = q - 2
    inv = ring.one
    for bit in reversed(range(exponent.bit_length())):
        inv = ring.mul(inv, inv)
        if (exponent >> bit) & 1:
            inv = ring.mul(inv, nrm)
    ok = ok and ring.mul(inv, nrm) == ring.one
    re = ring.add(ring.mul(ru[0], rv[0]), ring.mul(ru[1], rv[1]))
    im = ring.sub(ring.mul(ru[1], rv[0]), ring.mul(ru[0], rv[1]))
    gamma = [-ring.centered(ring.mul(x, inv)) for x in (re, im)]
    for g in gamma:
        t.rec("isect.gamma", g, W)
    jv = rotate(v)
    second = []
    for k in range(4):
        g0 = t.rec("isect.gamma_times_coordinate", gamma[0] * v[k], W)
        g1 = t.rec("isect.gamma_times_coordinate", gamma[1] * jv[k], W)
        part = t.rec("isect.second.partial", u[k] + g0, W)
        second.append(t.rec("isect.second", part + g1, W))
    first = [t.rec("isect.first", x * q, W) for x in v]
    tn = t.rec("isect.norm", norm * q, W)
    return (ok and not t.overflow), (tn, first, second), t


# --------------------------------------------------------------- helpers
def n4(p, x):
    return x[0] ** 2 + x[1] ** 2 + p * (x[2] ** 2 + x[3] ** 2)


def guard_ok(p, n, v):
    return n4(p, v) ** 2 <= p * (1024 * n) ** 2


def generic_hnf(n, x, y):
    P = 2 * n
    return [[P, 0, 0, 0], [0, P, 0, 0], [x, y, 1, 0], [P - y, x, 0, 1]]
