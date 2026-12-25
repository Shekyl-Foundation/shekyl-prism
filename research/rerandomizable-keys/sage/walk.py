# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The Sage reference of `check_public` and `rerandomize_public`.

Written from `../SPEC.md` alone (sections B.1 to B.7, as amended on
2026-12-24). It is a reference for bytes and refusals and nothing else:
variable time, slow, and not for use.

It works with full points `(x, y)` on Sage's own curve objects. Every
choice between two points is made from the points: no abscissa-only
formula, no projective coordinate and no ladder appears here.

Three helpers are copied from `scripts/sage/s5_model.sage` at `85316eb`
(blob `8359e88e`), as the brief for part 2 allows: `basis_index`,
`montgomery_coefficients` and `ext_less`, with the small functions they
call. That file cannot be imported here: it loads packages from two
submodules and creates a directory in the vectors crate.

cSHAKE256 is `scripts/challenge_scalar.py`'s, which carries its own
Keccak; the Sage image has none.

Run with `sage -python`, from any directory.
"""
import importlib.util
from pathlib import Path

from sage.all import GF, ZZ, EllipticCurve

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]

_spec = importlib.util.spec_from_file_location(
    "challenge_scalar", ROOT / "scripts" / "challenge_scalar.py"
)
_challenge_scalar = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_challenge_scalar)
cshake256 = _challenge_scalar.cshake256

DOMAIN = b"shekyl-prism-rerand-walk-v1"
SECOND_POINT_BOUND = 128

# (e, f) of docs/PARAMETER_SETS.md.
SETS = {
    "p248": (248, 5),
    "p324": (324, 3),
    "p376": (376, 65),
    "p500": (500, 27),
    "p664": (664, 17),
}

# B.1's rows, in order. The number is the row.
REFUSALS = {
    1: "Length",
    2: "Canonical",
    3: "Origin",
    4: "Singular",
    5: "Model",
    6: "Basis",
    7: "Length",
    8: "Intermediate",
    9: "SecondPoint",
    10: "Endpoint",
    11: "Basis",
}


class Refusal(Exception):
    """A refusal of B.1: its row and its name."""

    def __init__(self, row, detail=""):
        super().__init__(f"{REFUSALS[row]} (row {row}) {detail}".strip())
        self.row = row
        self.name = REFUSALS[row]
        # What the walk had computed when it refused. Tests read it;
        # the function of the bytes does not.
        self.trace = None


class Params:
    """One prime `p = f * 2^e - 1` and what B derives from it."""

    def __init__(self, e, f, name=None):
        self.e = ZZ(e)
        self.f = ZZ(f)
        self.p = self.f * 2**self.e - 1
        assert self.p.is_prime(), "f * 2^e - 1 is not prime"
        assert self.f % 2 == 1
        self.name = name or f"toy-{f}x2^{e}-1"
        self.Fp = GF(self.p)
        self.Fp2 = GF(self.p**2, name="i", modulus=[1, 0, 1])
        self.i = self.Fp2.gen()
        assert self.i**2 == -1
        self.fp_len = (self.p.nbits() + 7) // 8
        self.key_len = 2 * self.fp_len
        # The search bound: e rounded up to a multiple of 128.
        self.bound = 128 * ((self.e + 127) // 128)
        self.W = (self.e + 1 + 7) // 8
        self.set_id = int(self.e).to_bytes(2, "little") + int(self.f).to_bytes(2, "little")
        b0 = 1
        while self.Fp(1 + b0 * b0).is_square():
            b0 += 1
        self.b0 = ZZ(b0)
        self.u = 1 + self.b0 * self.i

    def encode(self, z):
        re, im = parts(z)
        return int(re).to_bytes(self.fp_len, "little") + int(im).to_bytes(self.fp_len, "little")

    def decode(self, raw):
        """An element from its encoding, or None when a component is not in [0, p)."""
        assert len(raw) == self.key_len
        re = int.from_bytes(raw[: self.fp_len], "little")
        im = int.from_bytes(raw[self.fp_len :], "little")
        if re >= self.p or im >= self.p:
            return None
        return self.Fp2([re, im])


def params(name):
    e, f = SETS[name]
    return Params(e, f, name)


# --- copied from scripts/sage/s5_model.sage at 85316eb -------------------


def parts(z):
    coeffs = list(z.polynomial())
    re = ZZ(coeffs[0]) if coeffs else ZZ(0)
    im = ZZ(coeffs[1]) if len(coeffs) > 1 else ZZ(0)
    return re, im


def ext_less(left, right):
    left_re, left_im = parts(left)
    right_re, right_im = parts(right)
    if left_re != right_re:
        return left_re < right_re
    return left_im < right_im


def montgomery(A):
    return EllipticCurve(A.parent(), [0, A, 0, 1, 0])


def rhs_square(A, x):
    return (x**3 + A * x**2 + x).is_square()


def basis_index(A, e, odd, lam):
    """The verifier's index search.

    `1 + b^2` is tested in `F_p`. Testing it as an integer square accepts
    an index whose abscissa lies on the quadratic twist.
    """
    bound = 2 * lam
    prime = A.parent().characteristic()
    base = GF(prime)
    square = A.is_square()
    Fp2 = A.parent()
    i = Fp2.gen()
    assert i**2 == -1
    if square:
        for b in range(1, bound + 1):
            if base(1 + b * b).is_square():
                continue
            z = 1 + i * ZZ(b)
            # A^2 (z-1) - z^2 non-square
            if not ((A * A) * (z - 1) - z * z).is_square():
                return ZZ(b), True
    else:
        x = A
        for n in range(1, bound + 1):
            if rhs_square(A, x):
                return ZZ(n), False
            x = x + A
    raise ValueError("basis index search failed")


def abscissa(A, index, square):
    Fp2 = A.parent()
    i = Fp2.gen()
    if square:
        z = 1 + i * ZZ(index)
        return -A / z
    return A * ZZ(index)


def montgomery_coefficients(A):
    """The Montgomery coefficients of A's isomorphism class that the
    exporter enumerates: ±A, and ± the two moves of a rational 2-torsion
    point to (0, 0)."""
    found = [A, -A]
    disc = A**2 - 4
    if not disc.is_square():
        return found
    root = disc.sqrt()
    for alpha in ((-A + root) / 2, (-A - root) / 2):
        lam2 = alpha**2 - 1
        if lam2 == 0 or not lam2.is_square():
            continue
        lam = lam2.sqrt()
        moved = (3 * alpha + A) / lam
        found.append(moved)
        found.append(-moved)
    return found


# --- end of the copied helpers --------------------------------------------


def fast_sqrt(z):
    """A square root in `F_p[i]`, `p = 3 (mod 4)`, or None; by two roots in `F_p`.

    Sage's own `sqrt` in the quadratic field takes about 20 ms at `p248`,
    and the chain takes one a step. Which of the two roots comes back is
    not specified, and no caller depends on it. The result is checked.
    """
    Fp2 = z.parent()
    p = Fp2.characteristic()
    Fp = GF(p)
    re, im = parts(z)
    a, b = Fp(re), Fp(im)
    if b == 0:
        if a.is_square():
            root = Fp2(a.sqrt())
        else:
            root = Fp2.gen() * Fp2((-a).sqrt())
    else:
        norm = a * a + b * b
        if not norm.is_square():
            return None
        s = norm.sqrt()
        half = (a + s) / 2
        if not half.is_square():
            half = (a - s) / 2
        x = half.sqrt()
        y = b / (2 * x)
        root = Fp2([x, y])
    assert root * root == z
    return root


def least(values):
    best = values[0]
    for value in values[1:]:
        if ext_less(value, best):
            best = value
    return best


def excluded_class(A):
    """`j` is 0 or 1728: `A = 0`, `A^2 = 3` or `2 A^2 = 9`."""
    return A == 0 or A * A == 3 or 2 * A * A == 9


def j_invariant(A):
    return 256 * (A * A - 3) ** 3 / (A * A - 4)


def is_zero_zero(point):
    return (not point.is_zero()) and point[0] == 0 and point[1] == 0


def top(point, e):
    """`[2^(e-1)]X` for a point `X` of order `2^e`."""
    return 2 ** (e - 1) * point


# --- isomorphisms and the 2-isogeny, on full points -----------------------


def move_root_to_zero(A, alpha, points):
    """The model of `E_A` in which `(alpha, 0)` is `(0,0)`, and the points in it.

    `x -> (x - alpha)/lam` with `lam^2 = alpha^2 - 1`; the coefficient is
    `(3 alpha + A)/lam` (B.2). The ordinates are divided by `lam^(3/2)`.
    The two choices of `lam` give the two signs of the coefficient; this
    function takes whichever square root Sage returns, and its callers
    never depend on which.
    """
    assert alpha != 0 and alpha * alpha + A * alpha + 1 == 0
    lam2 = alpha * alpha - 1
    if not lam2.is_square():
        raise ArithmeticError("alpha^2 - 1 is not a square: no rational model")
    lam = fast_sqrt(lam2)
    lam_root = fast_sqrt(lam)
    if lam_root is None:
        # The model would be the quadratic twist. With E[8] rational this
        # cannot happen; a toy prime with e < 3 could reach it.
        raise ArithmeticError("lam is not a square: the model is a twist")
    scale = lam * lam_root
    new_A = (3 * alpha + A) / lam
    new_E = montgomery(new_A)
    moved = []
    for point in points:
        if point.is_zero():
            moved.append(new_E(0))
        else:
            moved.append(new_E((point[0] - alpha) / lam, point[1] / scale))
    return new_A, moved


def negate_model(A, points):
    """`E_A -> E_{-A}`, `x -> -x`, `y -> i y`."""
    i = A.parent().gen()
    new_E = montgomery(-A)
    moved = []
    for point in points:
        if point.is_zero():
            moved.append(new_E(0))
        else:
            moved.append(new_E(-point[0], i * point[1]))
    return -A, moved


def two_isogeny(A, kernel, points):
    """The isogeny with kernel `<(alpha, 0)>`, `alpha != 0` (B.5).

    `x -> x (alpha x - 1)/(x - alpha)`, codomain coefficient
    `2 (1 - 2 alpha^2)`. The ordinate's factor `sqrt(alpha)` puts the
    image on `y^2 = x^3 + A' x^2 + x`; Sage refuses a point that is not
    on the curve, so a wrong formula cannot pass silently.
    """
    alpha = kernel[0]
    assert kernel[1] == 0 and alpha != 0, "the kernel point is (0,0) or not of order 2"
    new_A = 2 * (1 - 2 * alpha * alpha)
    new_E = montgomery(new_A)
    root = fast_sqrt(alpha)
    assert root is not None, "alpha is not a square"
    images = []
    for point in points:
        if point.is_zero() or (point[0] == alpha and point[1] == 0):
            images.append(new_E(0))
            continue
        x, y = point[0], point[1]
        denominator = x - alpha
        new_x = x * (alpha * x - 1) / denominator
        new_y = root * y * (alpha * x * x - 2 * alpha * alpha * x + alpha) / denominator**2
        images.append(new_E(new_x, new_y))
    return new_A, images


def chain(A, kernel, n, points):
    """The isogeny with kernel `<K>`, `K` of order `2^n`, as `n` steps of degree 2.

    A balanced strategy. No step's kernel is `(0,0)`: the caller sees to
    the first, and after any step `(0,0)` is the dual's kernel, which a
    cyclic chain never takes.
    """
    if n == 1:
        return two_isogeny(A, kernel, points)
    low = n // 2
    first_kernel = 2 ** (n - low) * kernel
    A, images = chain(A, first_kernel, low, [kernel] + points)
    return chain(A, images[0], n - low, images[1:])


def isogeny(A, kernel, e, points):
    """`E_A -> E_A / <K>` for `K` of order `2^e`, with the images of `points`.

    The codomain's model is whatever the steps give. The caller applies
    the rule that pins a model (B.5, B.7) from the curve and its points.
    """
    if is_zero_zero(top(kernel, e)):
        # Start from a model in which the kernel's top is not (0,0).
        disc = fast_sqrt(A * A - 4)
        alpha = (-A + disc) / 2
        A, moved = move_root_to_zero(A, alpha, [kernel] + points)
        kernel, points = moved[0], moved[1:]
        assert not is_zero_zero(top(kernel, e))
    return chain(A, kernel, e, points)


# --- B.1, B.2: check_public -------------------------------------------------


class CheckedKey:
    """A key that passed `check_public`, with the walk's pair."""

    def __init__(self, par, key_bytes, A, P, Q, R, index, square):
        self.par = par
        self.key_bytes = bytes(key_bytes)
        self.A = A
        self.E = montgomery(A)
        self.P = P
        self.Q = Q
        self.R = R
        self.index = index
        self.square = square


def named_points(par, A):
    """`P` and `R` of B.2 as full points, or a `Basis` refusal (row 6)."""
    try:
        index, square = basis_index(A, par.e, par.f, par.bound // 2)
    except ValueError:
        raise Refusal(6, "no index within the bound")
    E = montgomery(A)
    x_p = abscissa(A, index, square)
    x_r = -x_p - A
    if not (rhs_square(A, x_p) and rhs_square(A, x_r)):
        raise Refusal(6, "a named abscissa is not on the curve")
    P = par.f * E.lift_x(x_p)
    R = par.f * E.lift_x(x_r)
    return E, P, R, index, square


def exact_order(point, e):
    return (not top(point, e).is_zero()) and (2 * top(point, e)).is_zero()


def basis_row(par, A):
    """Row 6 of `check_public`, and the walk's pair `(P, Q)` with `R` (A1)."""
    E, P, R, index, square = named_points(par, A)
    minus, plus = P - R, P + R
    if minus.is_zero() or plus.is_zero():
        raise Refusal(6, "P and R are not independent")
    # A1: the walk's Q is the candidate with the lesser abscissa.
    Q = minus if ext_less(minus[0], plus[0]) else plus
    if minus[0] == plus[0]:
        raise Refusal(6, "the two candidates share an abscissa")
    if not (exact_order(P, par.e) and exact_order(Q, par.e)):
        raise Refusal(6, "a basis point has not order 2^e")
    if top(P, par.e) == top(Q, par.e):
        raise Refusal(6, "the two points are dependent")
    return E, P, Q, R, index, square


def check_public(par, key_bytes):
    """B.1: a checked key, or the first refusal of rows 1 to 6."""
    if len(key_bytes) != par.key_len:
        raise Refusal(1)
    A = par.decode(key_bytes)
    if A is None:
        raise Refusal(2)
    if A == 0:
        raise Refusal(3)
    if A * A == 4:
        raise Refusal(4)
    if not (A * A - 4).is_square():
        raise Refusal(5, "A^2 - 4 is not a square")
    if A * A == 3 or 2 * A * A == 9:
        raise Refusal(5, "an excluded class")
    if least(montgomery_coefficients(A)) != A:
        raise Refusal(5, "not the least coefficient of its class")
    E, P, Q, R, index, square = basis_row(par, A)
    return CheckedKey(par, key_bytes, A, P, Q, R, index, square)


# --- B.3: the stream ---------------------------------------------------------


def stream_bytes(par, key_bytes, tweak):
    return cshake256(par.set_id + bytes(key_bytes) + bytes(tweak), 3 * int(par.W), DOMAIN)


def stream_fields(par, raw):
    """`(k1, d, k2)` from the `3 W` bytes of the stream."""
    W = int(par.W)
    assert len(raw) == 3 * W
    F1 = ZZ(int.from_bytes(raw[:W], "little"))
    F2 = ZZ(int.from_bytes(raw[W : 2 * W], "little"))
    F3 = ZZ(int.from_bytes(raw[2 * W :], "little"))
    k1 = F1 % 2 ** (par.e - 1)
    r = F2 % 2 ** (par.e + 1)
    d = r % 3
    k2 = F3 % 2**par.e
    return k1, d, k2


# --- B.4 to B.7: the walk ------------------------------------------------------


class Trace:
    """Every intermediate value of one walk, for `walk_vectors` and the tests."""

    FIELDS = (
        "k1", "d", "k2", "xP", "xR", "xQ", "xK1", "A1", "xQ2", "n", "xP2",
        "D2", "xK2", "jE", "derived",
    )

    def __init__(self):
        for field in self.FIELDS:
            setattr(self, field, None)
        # Checks made on full points, read by the tests.
        self.codomain_zero_is_dual = None
        self.p2_order_ok = None
        self.p2_top_not_zero = None
        self.k2_top = None
        self.E1 = None
        self.Q2 = None
        self.K1 = None
        self.K2 = None
        self.A_end = None


def hop1_kernel(key, d, k1):
    """B.4: the kernel generator and the complement point."""
    if d == 0:
        return key.P + (2 * k1) * key.Q, key.Q
    if d == 1:
        return key.P + (2 * k1 + 1) * key.Q, key.Q
    if d == 2:
        return (2 * k1) * key.P + key.Q, key.P
    raise ValueError("d is 0, 1 or 2")


def pin_intermediate(par, A, C_image, trace=None):
    """B.5: the model in which `psi1(C)` is above `(0,0)`, with the lesser sign.

    Condition 1 is applied from the point: if the top of `psi1(C)` is not
    `(0,0)` the model is moved until it is. B.5 derives that a chain of
    the steps above always lands there; `trace.codomain_zero_is_dual`
    records whether it did, and the tests require it.
    """
    summit = top(C_image, par.e)
    assert not summit.is_zero() and summit[1] == 0
    landed = is_zero_zero(summit)
    if trace is not None:
        trace.codomain_zero_is_dual = landed
    if not landed:
        A, moved = move_root_to_zero(A, summit[0], [C_image])
        C_image = moved[0]
        assert is_zero_zero(top(C_image, par.e))
    if ext_less(-A, A):
        A, moved = negate_model(A, [C_image])
        C_image = moved[0]
    return A, C_image


def second_point(par, A1, bound=SECOND_POINT_BOUND):
    """B.6: the least `n <= bound` with `x_n^2 + A1 x_n + 1` a non-square, and `x_n`."""
    for n in range(1, bound + 1):
        x = n * par.u
        if not (x * x + A1 * x + 1).is_square():
            return ZZ(n), x
    return None


def walk(key, d, k1, k2, trace=None):
    """B.4 to B.7 from the scalars: the derived key's bytes, or a refusal of rows 8 to 11."""
    par = key.par
    e = par.e
    if trace is None:
        trace = Trace()
    trace.k1, trace.d, trace.k2 = k1, d, k2
    trace.xP, trace.xR, trace.xQ = key.P[0], key.R[0], key.Q[0]

    def refuse(row, detail=""):
        refusal = Refusal(row, detail)
        refusal.trace = trace
        return refusal

    # Hop 1 (B.4).
    K1, C = hop1_kernel(key, d, k1)
    trace.K1 = K1
    trace.xK1 = K1[0]
    A1, images = isogeny(key.A, K1, e, [C])
    # The intermediate curve's model (B.5).
    A1, Q2 = pin_intermediate(par, A1, images[0], trace)
    if excluded_class(A1):
        raise refuse(8)
    E1 = montgomery(A1)
    trace.A1, trace.xQ2, trace.E1, trace.Q2 = A1, Q2[0], E1, Q2

    # Hop 2 (B.6).
    found = second_point(par, A1)
    if found is None:
        raise refuse(9)
    n, x_n = found
    P2 = par.f * E1.lift_x(x_n)
    trace.n, trace.xP2 = n, P2[0]
    trace.p2_order_ok = exact_order(P2, e)
    trace.p2_top_not_zero = not is_zero_zero(top(P2, e))
    minus, plus = P2 - Q2, P2 + Q2
    assert minus[0] != plus[0]
    if ext_less(minus[0], plus[0]):
        D2, Q2_signed = minus[0], Q2
    else:
        D2, Q2_signed = plus[0], -Q2
    assert (P2 - Q2_signed)[0] == D2
    trace.D2 = D2
    K2 = P2 + k2 * Q2_signed
    trace.K2 = K2
    trace.xK2 = K2[0]
    trace.k2_top = top(K2, e)
    A_end, _ = isogeny(A1, K2, e, [])
    trace.A_end = A_end

    # The derived key (B.7).
    if excluded_class(A_end):
        raise refuse(10)
    trace.jE = j_invariant(A_end)
    candidates = montgomery_coefficients(A_end)
    assert len(candidates) == 6, "a curve reached by the walk has six candidates"
    derived = least(candidates)
    trace.derived = derived
    try:
        basis_row(par, derived)
    except Refusal:
        raise refuse(11)
    return par.encode(derived)


def rerandomize_public(par, key_bytes, tweak, trace=None):
    """B.1: the derived key's bytes, or the first refusal of rows 1 to 11."""
    key = check_public(par, key_bytes)
    return rerandomize_checked(key, tweak, trace)


def rerandomize_checked(key, tweak, trace=None):
    """`rerandomize_public` for a caller that holds a checked key (B.1)."""
    if len(tweak) != 32:
        raise Refusal(7)
    k1, d, k2 = stream_fields(key.par, stream_bytes(key.par, key.key_bytes, tweak))
    return walk(key, d, k1, k2, trace)
