#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""A third implementation of the rerandomizable-keys public walk.

Written by the reviewer of shekyl-prism pull request #87 (Claude,
claude-fable-5-2, 2026-12-25) from `research/rerandomizable-keys/SPEC.md`
at `3d18735`, sections B.1 to B.7, and from the "Canonical public-key
basis" section of `docs/VERIFIER_SPEC.md`. It was written before its
author read `sage/` or `rust/` beyond their file and function names.
Its purpose is the check part 2's report says one author cannot supply:
a second reader of the specification arriving at the same bytes.

It shares no code with the other two. It uses plain integers, full
affine points for every choice between two points, and abscissas only
inside an isogeny chain, where a chain of single steps of degree 2 is
taken one at a time with no strategy. cSHAKE256 is pycryptodome's, which
is neither the repository's Python Keccak nor the `sha3` crate.

What it covers: the stream and its three fields (B.3); `P` and `R` by a
plain reading of the index search, and the walk's `Q` (B.2); hop 1 in
all three directions (B.4); the intermediate model (B.5); the second
point, `D2` and the kernel of hop 2 (B.6); the endpoint, its
`j`-invariant and the least of six coefficients (B.7); refusal rows 1
to 10 (B.1).

What it does not cover: row 11, the basis test on the derived key. It
is variable time, slow, and not for use.

    third_walk.py compare SET WALKS.tsv         recompute every column of a walks file
    third_walk.py emit SET IN.tsv OUT.tsv       write walks for `set<TAB>key<TAB>tweak` lines
    third_walk.py refusals REFUSALS.tsv         recompute both verdicts of a refusals file

Needs Python 3 and `pip install pycryptodome`.
"""
import sys

from Crypto.Hash import cSHAKE256

SETS = {"p248": (248, 5), "p324": (324, 3), "p376": (376, 65), "p500": (500, 27), "p664": (664, 17)}
DOMAIN = b"shekyl-prism-rerand-walk-v1"
ZERO, ONE = (0, 0), (1, 0)
NAMES = {1: "Length", 2: "Canonical", 3: "Origin", 4: "Singular", 5: "Model", 6: "Basis",
         7: "Length", 8: "Intermediate", 9: "SecondPoint", 10: "Endpoint"}


class Refused(Exception):
    def __init__(self, row):
        super().__init__(f"{row}:{NAMES[row]}")
        self.verdict = f"{row}:{NAMES[row]}"


class Walk:
    """One parameter set: the field, the curve arithmetic and the walk."""

    def __init__(self, name):
        self.name = name
        self.e, self.f = SETS[name]
        self.p = self.f * 2**self.e - 1
        self.nb = (self.p.bit_length() + 7) // 8
        self.W = -(-(self.e + 1) // 8)
        self.bound = 128 * -(-self.e // 128)          # the set's search bound (docs/PARAMETER_SETS.md)
        self.set_id = self.e.to_bytes(2, "little") + self.f.to_bytes(2, "little")
        b0 = 1
        while self.qr(1 + b0 * b0):
            b0 += 1
        self.u = (1, b0)                              # B.6: u = 1 + b0·i

    # ---- F_p^2 = F_p[i], i^2 = -1 ------------------------------------------------------
    def add(self, x, y): return ((x[0] + y[0]) % self.p, (x[1] + y[1]) % self.p)
    def sub(self, x, y): return ((x[0] - y[0]) % self.p, (x[1] - y[1]) % self.p)
    def neg(self, x): return ((-x[0]) % self.p, (-x[1]) % self.p)
    def mul(self, x, y): return ((x[0]*y[0] - x[1]*y[1]) % self.p, (x[0]*y[1] + x[1]*y[0]) % self.p)
    def sqr(self, x): return ((x[0]*x[0] - x[1]*x[1]) % self.p, (2*x[0]*x[1]) % self.p)
    def sc(self, k, x): return ((k*x[0]) % self.p, (k*x[1]) % self.p)

    def inv(self, x):
        n = pow(x[0]*x[0] + x[1]*x[1], self.p - 2, self.p)
        return ((x[0]*n) % self.p, (-x[1]*n) % self.p)

    def qr(self, v):
        """A square of F_p; zero is one."""
        return v % self.p == 0 or pow(v, (self.p - 1)//2, self.p) == 1

    def is_square(self, x):
        """A square of F_p^2; zero is one (SPEC.md, Notation, P7)."""
        return x == ZERO or self.qr(x[0]*x[0] + x[1]*x[1])

    def sqrt(self, x):
        """Some square root, or None. No caller depends on which."""
        p = self.p
        if x == ZERO:
            return ZERO
        a, b = x
        if b == 0:
            r = (pow(a, (p + 1)//4, p), 0) if self.qr(a) else (0, pow(-a % p, (p + 1)//4, p))
        else:
            n = (a*a + b*b) % p
            if not self.qr(n):
                return None
            s = pow(n, (p + 1)//4, p)
            half = pow(2, p - 2, p)
            t = (a + s) * half % p
            if not self.qr(t):
                t = (a - s) * half % p
            x0 = pow(t, (p + 1)//4, p)
            r = (x0, b * pow(2*x0, p - 2, p) % p)
        return r if self.sqr(r) == x else None

    @staticmethod
    def less(x, y):
        """The fp2 order: real components first, then imaginary."""
        return (x[0], x[1]) < (y[0], y[1])

    def lesser(self, x, y): return x if self.less(x, y) else y
    def enc(self, x): return x[0].to_bytes(self.nb, "little") + x[1].to_bytes(self.nb, "little")

    # ---- full points on y^2 = x^3 + A x^2 + x; None is the point at infinity -----------
    def test_value(self, A, x): return self.add(self.add(self.sqr(x), self.mul(A, x)), ONE)

    def lift(self, A, x):
        y = self.sqrt(self.mul(x, self.test_value(A, x)))
        assert y is not None, "an abscissa that is not on the curve"
        return (x, y)

    def padd(self, A, P, Q):
        if P is None: return Q
        if Q is None: return P
        if P[0] == Q[0]:
            if self.add(P[1], Q[1]) == ZERO:
                return None
            num = self.add(self.add(self.sc(3, self.sqr(P[0])), self.sc(2, self.mul(A, P[0]))), ONE)
            lam = self.mul(num, self.inv(self.sc(2, P[1])))
        else:
            lam = self.mul(self.sub(Q[1], P[1]), self.inv(self.sub(Q[0], P[0])))
        x3 = self.sub(self.sub(self.sub(self.sqr(lam), A), P[0]), Q[0])
        return (x3, self.sub(self.mul(lam, self.sub(P[0], x3)), P[1]))

    def pneg(self, P): return None if P is None else (P[0], self.neg(P[1]))

    def smul(self, A, k, P):
        R = None
        while k:
            if k & 1:
                R = self.padd(A, R, P)
            P = self.padd(A, P, P)
            k >>= 1
        return R

    # ---- abscissas, inside a chain only --------------------------------------------------
    def xdbl(self, A, X, Z):
        XX, ZZ, XZ = self.sqr(X), self.sqr(Z), self.mul(X, Z)
        return (self.sqr(self.sub(XX, ZZ)),
                self.mul(self.sc(4, XZ), self.add(self.add(XX, self.mul(A, XZ)), ZZ)))

    def top_is_zero_zero(self, A, x):
        X, Z = x, ONE
        for _ in range(self.e - 1):
            X, Z = self.xdbl(A, X, Z)
        return X == ZERO and Z != ZERO

    def chain(self, A, xK, carried):
        """The quotient by the subgroup generated by a point of abscissa `xK` and order 2^e,
        as e single steps x -> x(ax - 1)/(x - a) with codomain 2(1 - 2a^2) (B.5)."""
        K = (xK, ONE)
        points = [(c, ONE) for c in carried]
        for i in range(self.e):
            X, Z = K
            for _ in range(self.e - 1 - i):
                X, Z = self.xdbl(A, X, Z)
            assert Z != ZERO, "the kernel point has too small an order"
            a = self.mul(X, self.inv(Z))
            assert a != ZERO, "a step's kernel is (0,0)"
            def step(P, a=a):
                return (self.mul(P[0], self.sub(self.mul(a, P[0]), P[1])),
                        self.mul(P[1], self.sub(P[0], self.mul(a, P[1]))))
            K = step(K)
            points = [step(P) for P in points]
            A = self.sc(2, self.sub(ONE, self.sc(2, self.sqr(a))))
        return A, [self.mul(P[0], self.inv(P[1])) for P in points]

    # ---- classes and models ----------------------------------------------------------------
    def excluded(self, A):
        return A == ZERO or self.sqr(A) == (3, 0) or self.sc(2, self.sqr(A)) == (9, 0)

    def j_invariant(self, A):
        A2 = self.sqr(A)
        t = self.sub(A2, (3, 0))
        return self.mul(self.sc(256, self.mul(t, self.sqr(t))), self.inv(self.sub(A2, (4, 0))))

    def roots_of_order_2(self, A):
        d = self.sqrt(self.sub(self.sqr(A), (4, 0)))
        if d is None:
            return None
        half = self.inv((2, 0))
        return [self.mul(self.add(self.neg(A), d), half), self.mul(self.sub(self.neg(A), d), half)]

    def class_coefficients(self, A):
        """B.2: ±A, and ±(3a + A)/l for the roots a with l^2 = a^2 - 1 in the field."""
        out = [A, self.neg(A)]
        for al in self.roots_of_order_2(A):
            lam = self.sqrt(self.sub(self.sqr(al), ONE))
            if lam is None or lam == ZERO:
                continue
            c = self.mul(self.add(self.sc(3, al), A), self.inv(lam))
            out += [c, self.neg(c)]
        return out

    def least(self, values):
        best = values[0]
        for v in values[1:]:
            if self.less(v, best):
                best = v
        return best

    # ---- B.1 rows 1 to 6 -------------------------------------------------------------------
    def index_abscissa(self, A):
        """The uncleared abscissa of `P`, by a plain reading of the index search: the least
        b with 1 + b^2 a non-square of F_p and the test value a non-square at -A/(1 + i b)
        when A is a square; the least n with the test value a non-square at n A when not."""
        if self.is_square(A):
            for b in range(1, self.bound + 1):
                if self.qr(1 + b*b):
                    continue
                x = self.neg(self.mul(A, self.inv((1, b))))
                if not self.is_square(self.test_value(A, x)):
                    return x
        else:
            for n in range(1, self.bound + 1):
                x = self.sc(n, A)
                if not self.is_square(self.test_value(A, x)):
                    return x
        return None

    def exact_order(self, A, P):
        T = self.smul(A, 2**(self.e - 1), P)
        return T is not None and self.padd(A, T, T) is None

    def check_public(self, key):
        """The key's coefficient with the walk's pair, or `Refused` with rows 1 to 6."""
        if len(key) != 2 * self.nb:
            raise Refused(1)
        A = (int.from_bytes(key[:self.nb], "little"), int.from_bytes(key[self.nb:], "little"))
        if A[0] >= self.p or A[1] >= self.p:
            raise Refused(2)
        if A == ZERO:
            raise Refused(3)
        if self.sqr(A) == (4, 0):
            raise Refused(4)
        if self.roots_of_order_2(A) is None or self.excluded(A) or self.least(self.class_coefficients(A)) != A:
            raise Refused(5)
        x0 = self.index_abscissa(A)
        if x0 is None:
            raise Refused(6)
        P = self.smul(A, self.f, self.lift(A, x0))
        R = self.smul(A, self.f, self.lift(A, self.sub(self.neg(x0), A)))
        minus, plus = self.padd(A, P, self.pneg(R)), self.padd(A, P, R)
        if P is None or R is None or minus is None or plus is None:
            raise Refused(6)
        Q = minus if self.less(minus[0], plus[0]) else plus      # A1: the lesser abscissa
        if not (self.exact_order(A, P) and self.exact_order(A, Q)):
            raise Refused(6)
        if self.smul(A, 2**(self.e - 1), P) == self.smul(A, 2**(self.e - 1), Q):
            raise Refused(6)
        assert self.padd(A, P, self.pneg(Q))[0] == R[0]
        return A, P, Q, R

    # ---- B.3 to B.7 ------------------------------------------------------------------------
    def stream(self, key, tweak):
        return cSHAKE256.new(data=self.set_id + key + tweak, custom=DOMAIN).read(3 * self.W)

    def rerandomize_public(self, key, tweak):
        """Every value of the walk, as the columns of a walks file; or `Refused`."""
        e, f = self.e, self.f
        A, P, Q, R = self.check_public(key)
        if len(tweak) != 32:
            raise Refused(7)
        col = {}
        stream = self.stream(key, tweak)
        F = [int.from_bytes(stream[j*self.W:(j + 1)*self.W], "little") for j in range(3)]
        k1 = F[0] % 2**(e - 1)
        d = (F[1] % 2**(e + 1)) % 3
        k2 = F[2] % 2**e
        col.update(stream=stream.hex(), k1=format(k1, "x"), d=format(d, "x"), k2=format(k2, "x"),
                   xP=self.enc(P[0]).hex(), xR=self.enc(R[0]).hex(), xQ=self.enc(Q[0]).hex())
        # B.4
        if d == 0:
            K1, C = self.padd(A, P, self.smul(A, 2*k1, Q)), Q
        elif d == 1:
            K1, C = self.padd(A, P, self.smul(A, 2*k1 + 1, Q)), Q
        else:
            K1, C = self.padd(A, self.smul(A, 2*k1, P), Q), P
        col["xK1"] = self.enc(K1[0]).hex()
        # Hop 1. A kernel above (0,0) is first moved to a model in which it is not:
        # x -> (x - a)/l for another point (a, 0) of order 2, with l^2 = a^2 - 1 (B.2).
        Am, xK, xC = A, K1[0], C[0]
        above = self.top_is_zero_zero(A, K1[0])
        assert above == (d == 2), "B.4: only the third direction is above (0,0)"
        if above:
            al = self.roots_of_order_2(A)[0]
            li = self.inv(self.sqrt(self.sub(self.sqr(al), ONE)))
            Am = self.mul(self.add(self.sc(3, al), A), li)
            xK, xC = self.mul(self.sub(xK, al), li), self.mul(self.sub(xC, al), li)
        An, (xQ2,) = self.chain(Am, xK, [xC])
        if self.excluded(An):
            raise Refused(8)
        assert self.top_is_zero_zero(An, xQ2), "B.5: the image of C is not above (0,0)"
        A1 = self.lesser(An, self.neg(An))
        if A1 != An:
            xQ2 = self.neg(xQ2)
        col.update(A1=self.enc(A1).hex(), xQ2=self.enc(xQ2).hex())
        # B.6
        n = next((m for m in range(1, 129)
                  if not self.is_square(self.test_value(A1, self.sc(m, self.u)))), None)
        if n is None:
            raise Refused(9)
        P2 = self.smul(A1, f, self.lift(A1, self.sc(n, self.u)))
        assert self.exact_order(A1, P2) and not self.top_is_zero_zero(A1, P2[0])
        Q2 = self.lift(A1, xQ2)
        plus, minus = self.padd(A1, P2, Q2), self.padd(A1, P2, self.pneg(Q2))
        D2 = self.lesser(plus[0], minus[0])
        Q2p = Q2 if minus[0] == D2 else self.pneg(Q2)             # x(P2 - Q2') = D2
        K2 = self.padd(A1, P2, self.smul(A1, k2, Q2p))
        assert not self.top_is_zero_zero(A1, K2[0]), "hop 2 backtracks"
        col.update(n=format(n, "x"), xP2=self.enc(P2[0]).hex(), D2=self.enc(D2).hex(),
                   xK2=self.enc(K2[0]).hex())
        # Hop 2 and B.7
        Ae, _ = self.chain(A1, K2[0], [])
        if self.excluded(Ae):
            raise Refused(10)
        six = self.class_coefficients(Ae)
        assert len(set(six)) == 6, "B.7: six coefficients"
        derived = self.least(six)
        assert self.j_invariant(derived) == self.j_invariant(Ae)
        col.update(jE=self.enc(self.j_invariant(Ae)).hex(), derived=self.enc(derived).hex(), refusal="-")
        return col


COLUMNS = ("stream", "k1", "d", "k2", "xP", "xR", "xQ", "xK1", "A1", "xQ2", "n", "xP2",
           "D2", "xK2", "jE", "derived", "refusal")


def data_lines(path):
    return [l.rstrip("\n").split("\t") for l in open(path) if l.strip() and not l.startswith("#")]


def compare(name, path):
    w = Walk(name)
    rows = data_lines(path)
    directions = [0, 0, 0]
    for index, row in enumerate(rows):
        key, tweak = bytes.fromhex(row[1]), bytes.fromhex(row[2])
        mine = w.rerandomize_public(key, tweak)
        for column, theirs in zip(COLUMNS, row[3:]):
            if mine[column] != theirs:
                print(f"{name}: walk {index} differs at {column}\n  mine   {mine[column]}\n  theirs {theirs}")
                return False
        directions[int(mine["d"])] += 1
    print(f"{name}: {len(rows)} walks, every column equal; d = {directions}")
    return True


def emit(name, source, target):
    w = Walk(name)
    lines = ["# walks written by third_walk.py", "# set\tkey\ttweak\t" + "\t".join(COLUMNS)]
    for row in data_lines(source):
        mine = w.rerandomize_public(bytes.fromhex(row[1]), bytes.fromhex(row[2]))
        lines.append("\t".join([name, row[1], row[2]] + [mine[c] for c in COLUMNS]))
    open(target, "w").write("\n".join(lines) + "\n")
    print(f"{name}: wrote {len(lines) - 2} walks to {target}")
    return True


def refusals(path):
    walks = {}
    wrong = 0
    rows = data_lines(path)
    for row in rows:
        name, case, key_hex, tweak_hex, check, rerandomize = row
        w = walks.setdefault(name, Walk(name))
        unhex = lambda text: b"" if text == "-" else bytes.fromhex(text)     # `-` is the empty string
        key, tweak = unhex(key_hex), unhex(tweak_hex)
        try:
            w.check_public(key)
            mine_check = "-"
        except Refused as r:
            mine_check = r.verdict
        if mine_check != "-":
            mine_rerandomize = mine_check
        elif len(tweak) != 32:
            mine_rerandomize = "7:Length"
        else:
            try:
                w.rerandomize_public(key, tweak)
                mine_rerandomize = "-"
            except Refused as r:
                mine_rerandomize = r.verdict
        if (mine_check, mine_rerandomize) != (check, rerandomize):
            wrong += 1
            print(f"{name} {case}: mine {mine_check} / {mine_rerandomize}, theirs {check} / {rerandomize}")
    print(f"refusals: {len(rows) - wrong} of {len(rows)} cases, both verdicts equal")
    return wrong == 0


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "compare" and len(sys.argv) == 4:
        ok = compare(sys.argv[2], sys.argv[3])
    elif mode == "emit" and len(sys.argv) == 5:
        ok = emit(sys.argv[2], sys.argv[3], sys.argv[4])
    elif mode == "refusals" and len(sys.argv) == 3:
        ok = refusals(sys.argv[2])
    else:
        sys.exit(__doc__)
    sys.exit(0 if ok else 1)
