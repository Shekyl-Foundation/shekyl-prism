# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The mover of section F's positive control (`../SPEC.md`).

It carries a committed, accepted signature from its key to the derived
key of a tweak, one step of degree 2 at a time, on full points. At every
step it forms the four candidate signatures of F.2 and puts each to the
judge, which is the library's verifier (`../rust/src/bin/judge.rs`). The
mover decides nothing: it keeps the candidate the judge accepts. It
then carries the moved signature back along the dual walk, the same
way, and compares what it ends on with the committed signature's bytes
(the round trip, F.3's verdict 5).

    control.py run SET VECTOR TWEAK KIND DERIVED OUT TO_JUDGE FROM_JUDGE [STEPS]
    control.py collect PLAN RUNS OUT

`run` moves one signature. `TO_JUDGE` and `FROM_JUDGE` are the two ends
of a judge process, as named pipes or files; `run_control.sh` makes
them. `KIND` is `ordinary` or `prime` and `DERIVED` is the derived key
the Rust `rerandomize_public` returned; both come from the plan
(`../rust/src/bin/plan.rs`). `STEPS`, when given, stops the run after
that many steps: it is for building the mover up from one step, and
such a run writes no result. `collect` gathers the runs of a plan into
the committed files.

What the mover takes from the judge: a key's pair, as three abscissas,
and a verdict. What it shares with it: no code. It reuses the walk of
part 2 (`walk.py`) for the stream, the kernels and the model of B.5,
and checks the stepwise walk against that walk's own values.

Run with `sage -python`.
"""
import hashlib
import sys
import time
from pathlib import Path

from sage.all import ZZ

import walk as W

HERE = Path(__file__).resolve().parent
ACCEPT = W.ROOT / "prism-vectors" / "data" / "verify" / "accept"
LEVELS = {"NIST-I": "p248", "NIST-III": "p376", "NIST-V": "p500"}


class Finding(Exception):
    """Something F.4 names: the run stops and says what it saw."""


# --- the judge ---------------------------------------------------------------


class Judge:
    """One judge process, by its two pipes. Counts what it is asked."""

    def __init__(self, to_path, from_path):
        # The judge opens its input first and then its output; so here.
        self.out = open(to_path, "w")
        self.inp = open(from_path, "r")
        self.asked = {"pair": 0, "scalar": 0, "verify": 0}
        self.seconds = 0.0

    def ask(self, request, *values):
        self.asked[request] += 1
        started = time.time()
        self.out.write(" ".join([request] + [bytes(value).hex() or "-" for value in values]) + "\n")
        self.out.flush()
        answer = self.inp.readline().split()
        self.seconds += time.time() - started
        if not answer or answer[0] == "error":
            raise RuntimeError(f"the judge answered {answer} to a {request} request")
        return answer

    def pair(self, par, key_bytes):
        """`(x(P), x(Q), x(R))` of the verifier for a key, or the refusal's name."""
        answer = self.ask("pair", key_bytes)
        if answer[0] == "refused":
            return answer[1]
        assert answer[0] == "ok" and len(answer) == 4
        return tuple(par.decode(bytes.fromhex(word)) for word in answer[1:])

    def verdict(self, answer):
        if answer == ["accepted"]:
            return "accepted"
        assert answer[0] == "refused" and len(answer) == 2
        return answer[1]

    def scalar(self, key_bytes, signature, scalar):
        return self.verdict(self.ask("scalar", key_bytes, signature, scalar))

    def verify(self, key_bytes, message, signature):
        return self.verdict(self.ask("verify", key_bytes, message, signature))


# --- curves, models and points -----------------------------------------------


def lift(A, x):
    """A point of `E_A` with abscissa `x`; which of the two is not specified."""
    y = W.fast_sqrt(x**3 + A * x**2 + x)
    assert y is not None, "the abscissa is not on the curve"
    return W.montgomery(A)(x, y)


def lift_pair(A, x_p, x_q, x_r):
    """The verifier's pair as full points: `x(P − Q) = x(R)` fixes the relative sign."""
    P, Q = lift(A, x_p), lift(A, x_q)
    if (P - Q)[0] != x_r:
        Q = -Q
    assert (P - Q)[0] == x_r, "neither sign of Q gives x(P − Q) = x(R)"
    return P, Q


def order_two(A):
    """The three points of order 2: `(0,0)`, then the other two by the fp2 order."""
    root = W.fast_sqrt(A * A - 4)
    assert root is not None
    E = W.montgomery(A)
    roots = [(-A + root) / 2, (-A - root) / 2]
    if W.ext_less(roots[1], roots[0]):
        roots.reverse()
    return [E(0, 0), E(roots[0], 0), E(roots[1], 0)]


def least_model(A, points):
    """The least model of `E_A` (B.2) and the points in it.

    The six coefficients are those of `walk.montgomery_coefficients`,
    found here with `walk.fast_sqrt`. For `j` not 0 or 1728 the
    isomorphism between two models is unique up to sign, and no caller
    depends on the sign.
    """
    root = W.fast_sqrt(A * A - 4)
    assert root is not None, "A^2 - 4 is not a square"
    candidates = [(A, None), (-A, None)]
    for alpha in ((-A + root) / 2, (-A - root) / 2):
        lam = W.fast_sqrt(alpha * alpha - 1)
        if lam is None or lam == 0:
            continue
        moved = (3 * alpha + A) / lam
        candidates.append((moved, alpha))
        candidates.append((-moved, alpha))
    target = W.least([coefficient for coefficient, _ in candidates])
    alpha = next(alpha for coefficient, alpha in candidates if coefficient == target)
    if alpha is not None:
        A, points = W.move_root_to_zero(A, alpha, points)
    if A != target:
        A, points = W.negate_model(A, points)
    assert A == target
    return A, points


def step_isogeny(A, kernel, points):
    """The isogeny of degree 2 with kernel `<kernel>`, in whatever model it lands."""
    assert not kernel.is_zero() and (2 * kernel).is_zero()
    if W.is_zero_zero(kernel):
        # walk.two_isogeny wants a kernel other than (0,0): change model first.
        other = order_two(A)[1]
        A, moved = W.move_root_to_zero(A, other[0], [kernel] + points)
        kernel, points = moved[0], moved[1:]
    return W.two_isogeny(A, kernel, points)


def halve(A, point):
    """One point `Y` with `2 Y = point`, for a point of `2 E(F_p²)`.

    On `y² = (x − e₁)(x − e₂)(x − e₃)`, with `rₖ² = x₀ − eₖ`, the halves
    have abscissa `x₀ + r₁r₂ + r₁r₃ + r₂r₃`. The result is checked by
    doubling it.
    """
    E = W.montgomery(A)
    roots = [torsion[0] for torsion in order_two(A)]
    r = [W.fast_sqrt(point[0] - root) for root in roots]
    assert None not in r, "the point is not twice a rational point"
    for sign in (1, -1):
        r3 = sign * r[2]
        x = point[0] + r[0] * r[1] + r[0] * r3 + r[1] * r3
        y = W.fast_sqrt(x**3 + A * x**2 + x)
        if y is None:
            continue
        for candidate in (E(x, y), E(x, -y)):
            if 2 * candidate == point:
                return candidate
    raise AssertionError("no half found")


def two_power_log(value, base, e):
    """`a` in `[0, 2^e)` with `base^a = value`, for `base` of order `2^e`."""
    return _two_power_log(value, [base ** (2**k) for k in range(e)], 0, e)


def _two_power_log(value, powers, low, high):
    # `value` is in the group generated by `powers[low]`, of order 2^(high-low).
    if high - low == 1:
        if value == 1:
            return ZZ(0)
        assert value == powers[low], "not in the group of 2-power roots of unity"
        return ZZ(1)
    middle = (high - low) // 2
    # The low `middle` bits, from the image in the subgroup of order 2^middle.
    lower = _two_power_log(value ** (2 ** (high - low - middle)), powers, high - middle, high)
    rest = value / powers[low] ** lower
    # `rest` is a 2^middle-th power: its logarithm to powers[low + middle].
    upper = _two_power_log(rest, powers, low + middle, high)
    return lower + 2**middle * upper


class Basis:
    """A basis of `E[2^e]` with its Weil pairing, for discrete logarithms."""

    def __init__(self, par, B1, B2):
        self.par, self.B1, self.B2 = par, B1, B2
        self.n = 2**par.e
        zeta = B1.weil_pairing(B2, self.n)
        assert zeta ** (self.n // 2) != 1, "the two points are not a basis"
        self.powers = [zeta]
        for _ in range(par.e - 1):
            self.powers.append(self.powers[-1] ** 2)

    def coordinates(self, X):
        """`(a, b)` with `X = a·B1 + b·B2`, checked on the points."""
        e = self.par.e
        a = _two_power_log(X.weil_pairing(self.B2, self.n), self.powers, 0, e)
        b = _two_power_log(self.B1.weil_pairing(X, self.n), self.powers, 0, e)
        assert a * self.B1 + b * self.B2 == X, "a discrete logarithm is wrong"
        return a, b


# --- signatures --------------------------------------------------------------


def canonical_sign(y):
    """`0 < y < −y` in the fp2 order (`VERIFIER_SPEC.md`, "Normalization")."""
    return y != 0 and W.ext_less(y, -y)


def encode_signature(par, A_sig, U, V, salt):
    """The signature's bytes, with the sign rule applied to both points together."""
    if not canonical_sign(U[1]):
        U, V = -U, -V
    return b"".join(par.encode(z) for z in (A_sig, U[0], U[1], V[0], V[1])) + salt


def read_vector(name):
    fields = {}
    for line in (ACCEPT / f"{name}.txt").read_text().splitlines():
        key, _, value = line.partition(" ")
        fields[key] = value
    return fields


class Committed:
    """One committed accepted signature."""

    def __init__(self, name):
        fields = read_vector(name)
        self.name = name
        self.set = LEVELS[fields["level"]]
        self.par = W.params(self.set)
        par = self.par
        self.key_bytes = bytes.fromhex(fields["A"])
        self.message = fields["message"].encode()
        self.salt = bytes.fromhex(fields["salt"])
        self.s = ZZ(fields["s"])
        self.q = ZZ(fields["q"])
        assert self.q == 2 ** (2 * par.e - 5) - self.s**2
        self.scalar = int(self.s).to_bytes((int(par.e) - 3 + 7) // 8, "little")
        element = lambda key: par.decode(bytes.fromhex(fields[key]))
        self.A_sig = element("E")
        E_sig = W.montgomery(self.A_sig)
        self.U = E_sig(element("Px"), element("Py"))
        self.V = E_sig(element("Qx"), element("Qy"))
        self.signature = b"".join(
            bytes.fromhex(fields[key]) for key in ("E", "Px", "Py", "Qx", "Qy", "salt")
        )
        self.vk = tuple(element(key) for key in ("VkPx", "VkQx", "VkDx"))


# --- F.2: one step -----------------------------------------------------------


class State:
    """A curve in its least model with a signature under it.

    `G1, G2` is a basis of the curve's `2^e`-torsion and `I1, I2` are
    its images under `τ` on the response curve `A_sig`, in its least
    model. After a tested step the basis is the verifier's pair for the
    curve. `K` is what is left of the hop's kernel and `C` hop 1's
    complement point, carried along.
    """

    def __init__(self, A, G1, G2, A_sig, I1, I2, K, left, C):
        self.A, self.G1, self.G2 = A, G1, G2
        self.A_sig, self.I1, self.I2 = A_sig, I1, I2
        self.K, self.left, self.C = K, left, C


def candidates_of(par, state):
    """F.2, steps 1 to 4, from one state.

    Returns the next curve's least coefficient, what is carried on it,
    and the four candidate extensions of `τ₁` to the next curve's
    `2^e`-torsion: a basis `(B1, B2)` of it and, for each candidate, the
    image of `B1`; the image of `B2` is known. The candidates are in no
    particular order; `dual` is the point of order 2 on the next
    response curve that pairs trivially with the known images.
    """
    e = par.e
    T = 2 ** (state.left - 1) * state.K
    assert not T.is_zero() and (2 * T).is_zero()
    # A basis (X1, X2) of the 2^e-torsion with the kernel under X1.
    half = 2 ** (e - 1)
    if half * state.G1 == T:
        X1, X2, Y1, Y2 = state.G1, state.G2, state.I1, state.I2
    elif half * state.G2 == T:
        X1, X2, Y1, Y2 = state.G2, state.G1, state.I2, state.I1
    else:
        X1, X2, Y1, Y2 = state.G1 + state.G2, state.G1, state.I1 + state.I2, state.I1
        assert half * X1 == T
    # The step on the key's side, then its least model.
    carried = [state.K] + ([state.C] if state.C is not None else [])
    A1, images = step_isogeny(state.A, T, [X1, X2] + carried)
    A1, images = least_model(A1, images)
    phi_X1, B2, carried = images[0], images[1], images[2:]
    B1 = halve(A1, phi_X1)
    # The step on the response side (F.2, step 1), then its least model.
    T_sig = half * Y1
    A_sig1, images = step_isogeny(state.A_sig, T_sig, [Y1, Y2])
    untestable = W.excluded_class(A_sig1)
    if not untestable:
        A_sig1, images = least_model(A_sig1, images)
    known, image_B2 = images
    # The point of order 2 that pairs trivially with the known images:
    # the kernel of the dual of the response side's step.
    dual = half * image_B2
    assert not dual.is_zero() and (2 * dual).is_zero()
    first = halve(A_sig1, known)
    E_sig1 = W.montgomery(A_sig1)
    halves = [first] + [first + torsion for torsion in order_two(A_sig1)]
    assert all(2 * Y == known for Y in halves) and len({Y.xy() for Y in halves}) == 4
    del E_sig1
    return {
        "A": A1, "B1": B1, "B2": B2, "carried": carried,
        "A_sig": A_sig1, "image_B2": image_B2, "halves": halves, "dual": dual,
        "left": state.left - 1, "untestable": untestable,
    }


def step(par, judge, committed, states, record):
    """F.2: one step from every state carried; the states that pass.

    `record` gets, for the step: how many candidates were tested and
    passed, and the refusal names of the wrong ones, the one that
    differs from the passing candidate by `dual` first.
    """
    following = []
    tested = passed = 0
    names_dual, names_other, lines = [], [], []
    for state in states:
        new = candidates_of(par, state)
        key_bytes = par.encode(new["A"])
        pair = None if new["untestable"] else judge.pair(par, key_bytes)
        K = new["carried"][0]
        C = new["carried"][1] if len(new["carried"]) > 1 else None
        if pair is None or isinstance(pair, str):
            # F.2's third requirement: nothing is tested, every candidate is carried.
            record["untestable"].append(pair or "response curve in an excluded class")
            for Y in new["halves"]:
                following.append(
                    State(new["A"], new["B1"], new["B2"], new["A_sig"], Y, new["image_B2"],
                          K, new["left"], C)
                )
            continue
        P1, Q1 = lift_pair(new["A"], *pair)
        basis = Basis(par, new["B1"], new["B2"])
        a, b = basis.coordinates(P1)
        c, d = basis.coordinates(Q1)
        results = []
        for Y in new["halves"]:
            U = a * Y + b * new["image_B2"]
            V = c * Y + d * new["image_B2"]
            signature = encode_signature(par, new["A_sig"], U, V, committed.salt)
            verdict = judge.scalar(key_bytes, signature, committed.scalar)
            results.append((signature, verdict, Y, U, V))
        tested += 4
        accepted = [result for result in results if result[1] == "accepted"]
        passed += len(accepted)
        for signature, verdict, _, _, _ in sorted(results, key=lambda result: result[0]):
            lines.append(key_bytes.hex() + " " + signature.hex() + " " + verdict)
        for signature, _, Y, U, V in accepted:
            record["kept"].append((key_bytes, signature))
            following.append(State(new["A"], P1, Q1, new["A_sig"], U, V, K, new["left"], C))
            for _, verdict, other, _, _ in results:
                if other == Y:
                    continue
                (names_dual if other - Y == new["dual"] else names_other).append(verdict)
        if not accepted:
            record["no_pass"] = [verdict for _, verdict, _, _, _ in results]
    record["tested"], record["passed"] = tested, passed
    record["names"] = names_dual + sorted(names_other)
    record["lines"] = lines
    return following


# --- one run -----------------------------------------------------------------


def second_hop_kernel(par, A1, Q2):
    """B.6: `n`, `x(P₂)`, `D₂` and the kernel `K₂` of hop 2. The lines of `walk.walk`."""
    found = W.second_point(par, A1)
    assert found is not None
    n, x_n = found
    P2 = par.f * lift(A1, x_n)
    minus, plus = P2 - Q2, P2 + Q2
    assert minus[0] != plus[0]
    if W.ext_less(minus[0], plus[0]):
        D2, Q2_signed = minus[0], Q2
    else:
        D2, Q2_signed = plus[0], -Q2
    return n, P2, D2, Q2_signed


def flip(signature, par, element):
    """`signature` with bit 0 of byte 0 of one of its five field elements changed."""
    changed = bytearray(signature)
    changed[element * par.key_len] ^= 1
    return bytes(changed)


def add_order_two(par, committed, index_p, index_q, normalize):
    """The committed signature with points of order 2 added to its two points.

    Index 0 adds nothing; 1 to 3 are `order_two`'s. With `normalize` the
    sign rule is applied again to the pair; without it the ordinates are
    left as the addition gives them.
    """
    torsion = [W.montgomery(committed.A_sig)(0)] + order_two(committed.A_sig)
    U = committed.U + torsion[index_p]
    V = committed.V + torsion[index_q]
    if normalize:
        return encode_signature(par, committed.A_sig, U, V, committed.salt)
    return b"".join(par.encode(z) for z in (committed.A_sig, U[0], U[1], V[0], V[1])) + committed.salt


def run(arguments):
    set_name, vector, tweak_hex, kind, derived_hex, out, to_judge, from_judge = arguments[:8]
    limit = int(arguments[8]) if len(arguments) > 8 else None
    out = Path(out)
    started = time.time()
    committed = Committed(vector)
    assert committed.set == set_name
    par = committed.par
    e = int(par.e)
    tweak = bytes.fromhex(tweak_hex)
    derived_rust = bytes.fromhex(derived_hex)
    judge = Judge(to_judge, from_judge)
    say = lambda *words: print(*words, flush=True)
    result = {"set": set_name, "vector": vector, "kind": kind, "tweak": tweak_hex}

    # Verdict 0: the judge can say yes.
    key = W.check_public(par, committed.key_bytes)
    result["verify_committed"] = judge.verify(committed.key_bytes, committed.message, committed.signature)
    result["scalar_committed"] = judge.scalar(committed.key_bytes, committed.signature, committed.scalar)
    say("verdict 0:", result["verify_committed"], result["scalar_committed"])
    assert result["verify_committed"] == "accepted" and result["scalar_committed"] == "accepted"

    # The verifier's pair, from the judge, against the vector file; and the
    # identity move: the committed signature through this file's own
    # encoding gives its own bytes.
    pair = judge.pair(par, committed.key_bytes)
    assert pair == committed.vk, "the judge's pair is not the vector file's"
    P, Q = lift_pair(key.A, *pair)
    assert encode_signature(par, committed.A_sig, committed.U, committed.V, committed.salt) == committed.signature
    assert least_model(committed.A_sig, [])[0] == committed.A_sig
    assert least_model(key.A, [])[0] == key.A

    # The walk of part 2, for the scalars and the values to check against.
    trace = W.Trace()
    derived_sage = W.rerandomize_checked(key, tweak, trace)
    assert derived_sage == derived_rust, "Sage and Rust disagree on the derived key"
    k1, d, k2 = trace.k1, trace.d, trace.k2
    result["d"] = int(d)
    K1, C = W.hop1_kernel(key, d, k1)
    assert K1[0] == trace.xK1

    def walk_steps(states, count, way, at_join):
        """`count` steps of F.2 from `states`; `at_join` sets the second hop's kernel."""
        digest = hashlib.sha256()
        steps = []
        for index in range(count):
            if limit is not None and index >= limit:
                break
            if index == e:
                for state in states:
                    assert state.left == 0 and state.K.is_zero()
                    at_join(state)
            clock = time.time()
            record = {"untestable": [], "kept": []}
            states = step(par, judge, committed, states, record)
            for line in record["lines"]:
                digest.update(line.encode() + b"\n")
            steps.append(record)
            say(
                f"{way} step {index + 1}/{count}: tested {record['tested']}, passed {record['passed']},",
                " ".join(record["names"]) or "-",
                f"({time.time() - clock:.2f} s)",
            )
            if record["untestable"]:
                say("  untestable:", record["untestable"])
            if record["tested"] and record["passed"] != 1:
                say("FINDING: not exactly one candidate passed;", record.get("no_pass", ""))
                for line in record["lines"]:
                    say("  " + line)
                raise Finding(f"{way} step {index + 1}: {record['passed']} of {record['tested']} passed")
        return states, steps, digest.hexdigest()

    join = {}

    def forward_join(state):
        # Hop 2's kernel is defined in the model of B.5: build it there
        # and carry it to the least model. `Q₂` goes with it: it
        # generates the kernel of hop 1's dual, and its image under hop 2
        # the kernel of hop 2's dual, which the way back needs.
        A1, Q2 = W.pin_intermediate(par, state.A, state.C)
        assert A1 == trace.A1 and Q2[0] == trace.xQ2, "the stepwise hop 1 is not part 2's"
        n, P2, D2, Q2_signed = second_hop_kernel(par, A1, Q2)
        assert (n, P2[0], D2) == (trace.n, trace.xP2, trace.D2)
        K2 = P2 + k2 * Q2_signed
        assert K2[0] == trace.xK2
        back, moved = least_model(A1, [K2, Q2])
        assert back == state.A
        state.K, state.left, state.C = moved[0], e, moved[1]
        join["A"], join["Q2"] = state.A, moved[1]

    states = [State(key.A, P, Q, committed.A_sig, committed.U, committed.V, K1, e, C)]
    states, steps, forward_digest = walk_steps(states, 2 * e, "forward", forward_join)
    if limit is not None:
        say(f"stopped after {limit} steps, as asked; {time.time() - started:.0f} s")
        return

    # Verdict 2: the end curve is the derived key, and the relation holds.
    assert len(states) == 1, "candidates were still carried at the end"
    state = states[0]
    end_bytes = par.encode(state.A)
    result["end_is_derived"] = end_bytes == derived_rust
    moved = encode_signature(par, state.A_sig, state.I1, state.I2, committed.salt)
    result["moved"] = moved.hex()
    result["derived"] = end_bytes.hex()
    result["scalar_moved"] = judge.scalar(end_bytes, moved, committed.scalar)
    say("verdict 2:", result["end_is_derived"], result["scalar_moved"])

    # Verdict 3: the hash refuses it.
    result["verify_moved"] = judge.verify(end_bytes, committed.message, moved)
    s_new = ZZ(int.from_bytes(W._challenge_scalar.challenge(e, end_bytes, committed.salt, committed.message), "little"))
    q_new = 2 ** (2 * e - 5) - s_new**2
    result["degree_is_prime"] = bool(q_new.is_pseudoprime())
    result["verify_unmoved_derived"] = judge.verify(end_bytes, committed.message, committed.signature)
    say("verdict 3:", result["verify_moved"], "degree prime:", result["degree_is_prime"])

    # Verdict 4: the control's own controls.
    result["flips"] = [judge.scalar(end_bytes, flip(moved, par, element), committed.scalar) for element in (1, 2, 3, 4)]
    result["scalar_unmoved_derived"] = judge.scalar(end_bytes, committed.signature, committed.scalar)
    for normalize, name in ((True, "order_two_normalized"), (False, "order_two_as_added")):
        result[name] = [
            judge.verify(committed.key_bytes, committed.message,
                         add_order_two(par, committed, index_p, index_q, normalize))
            for index_p in range(4) for index_q in range(4) if (index_p, index_q) != (0, 0)
        ]
    say("verdict 4:", result["flips"], result["scalar_unmoved_derived"])
    say("  order 2, sign rule applied:", " ".join(result["order_two_normalized"]))
    say("  order 2, as added:", " ".join(result["order_two_as_added"]))

    result["steps"] = len(steps)
    result["trace_sha256"] = forward_digest

    # Verdict 5: the round trip. Back along the dual walk with the same
    # step procedure: `e` steps with kernel <psi2(Q2)> from the derived
    # key, then `e` steps with kernel <Q2> from the curve reached.
    def backward_join(state):
        assert state.A == join["A"], "the way back does not pass the forward walk's E1"
        state.K, state.left, state.C = join["Q2"], e, None

    assert not (2 ** (e - 1) * state.C).is_zero() and (2**e * state.C).is_zero()
    back = [State(state.A, state.G1, state.G2, state.A_sig, state.I1, state.I2, state.C, e, None)]
    back, back_steps, back_digest = walk_steps(back, 2 * e, "backward", backward_join)
    assert len(back) == 1
    end = back[0]
    end_signature = encode_signature(par, end.A_sig, end.I1, end.I2, committed.salt)
    result["back_end_is_master"] = par.encode(end.A) == committed.key_bytes
    result["back_signature_is_committed"] = end_signature == committed.signature
    # Step by step: the curve and the accepted signature of backward
    # step j against those of the forward walk at the same curve.
    forward_kept = [record["kept"] for record in steps]
    there = [[(committed.key_bytes, committed.signature)]] + forward_kept[:-1]
    same = sum(
        1 for j, record in enumerate(back_steps) if record["kept"] == there[2 * e - 1 - j]
    )
    result["back_same_as_forward"] = same
    result["back_steps"] = len(back_steps)
    result["back_trace_sha256"] = back_digest
    say("verdict 5:", result["back_end_is_master"], result["back_signature_is_committed"],
        f"{same} of {len(back_steps)} backward steps give the forward walk's curve and signature")
    result["scalar"] = committed.scalar.hex()
    result["message"] = committed.message.hex()
    result["judge"] = dict(judge.asked)
    result["seconds"] = round(time.time() - started)
    result["judge_seconds"] = round(judge.seconds)
    with open(out / "steps.tsv", "w") as handle:
        for way, records in (("forward", steps), ("backward", back_steps)):
            for index, record in enumerate(records):
                names = record["names"] + ["-"] * (3 - len(record["names"]))
                handle.write(
                    f"{way}\t{index + 1}\t{record['tested']}\t{record['passed']}\t"
                    + "\t".join(names) + "\n"
                )
    with open(out / "result.tsv", "w") as handle:
        for name, value in result.items():
            if isinstance(value, list):
                value = " ".join(str(item) for item in value)
            elif isinstance(value, dict):
                value = " ".join(f"{key}={count}" for key, count in value.items())
            handle.write(f"{name}\t{value}\n")
    say(f"done in {result['seconds']} s, {result['judge_seconds']} s of it in the judge; asked {result['judge']}")


# --- the committed files -------------------------------------------------------

VECTOR_COLUMNS = (
    "set", "vector", "kind", "tweak", "d", "derived", "scalar", "message", "moved",
    "verify_committed", "scalar_committed", "end_is_derived", "scalar_moved",
    "verify_moved", "degree_is_prime", "verify_unmoved_derived", "scalar_unmoved_derived",
    "flips", "order_two_normalized", "order_two_as_added", "steps", "trace_sha256",
    "back_end_is_master", "back_signature_is_committed", "back_same_as_forward",
    "back_steps", "back_trace_sha256",
)


def collect(arguments):
    plan, runs, out = (Path(argument) for argument in arguments[:3])
    vectors = [
        "# The positive control (SPEC.md, section F): one moved signature a line.",
        "# Written by sage/control.py collect from the runs of control_plan.tsv.",
        "# flips: verify_scalar on the moved signature with bit 0 of x(P), y(P), x(Q), y(Q) changed.",
        "# order_two_*: verify on the master key, the message and the committed signature with",
        "#   points of order 2 added, the pairs (T1, T2) in the order (0,1) (0,2) (0,3) (1,0) ... (3,3);",
        "#   0 adds nothing, 1 is (0,0), 2 and 3 the other two by the fp2 order of their abscissas.",
        "# back_*: the round trip. The moved signature carried back along the dual walk: whether it",
        "#   ends on the master key and on the committed signature's bytes, and at how many of the",
        "#   backward steps the curve and the accepted signature are the forward walk's at that curve.",
        "# " + "\t".join(VECTOR_COLUMNS),
    ]
    steps = [
        "# The positive control, a line a step, forward and then backward along the dual walk:",
        "# how many candidates were put to verify_scalar and",
        "# how many passed, then the refusal of each wrong one. The first name is the candidate that",
        "# differs from the passing one by the point of order 2 that pairs trivially with the known",
        "# images; the other two are in alphabetical order.",
        "# set\tvector\ttweak\tway\tstep\ttested\tpassed\tdual\tother\tother",
    ]
    for line in plan.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        set_name, vector, kind, tweak = line.split("\t")[:4]
        folder = runs / f"{vector}-{tweak[:8]}"
        result = dict(row.split("\t", 1) for row in (folder / "result.tsv").read_text().splitlines())
        assert (result["set"], result["vector"], result["kind"], result["tweak"]) == (set_name, vector, kind, tweak)
        vectors.append("\t".join(result[column] for column in VECTOR_COLUMNS))
        for row in (folder / "steps.tsv").read_text().splitlines():
            steps.append(f"{set_name}\t{vector}\t{tweak[:8]}\t{row}")
    (out / "control.tsv").write_text("\n".join(vectors) + "\n")
    (out / "control_steps.tsv").write_text("\n".join(steps) + "\n")
    headers = sum(1 for line in vectors if line.startswith("#")), sum(1 for line in steps if line.startswith("#"))
    print(f"{len(vectors) - headers[0]} runs, {len(steps) - headers[1]} steps")


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "run":
        run(sys.argv[2:])
    elif len(sys.argv) > 1 and sys.argv[1] == "collect":
        collect(sys.argv[2:])
    else:
        sys.exit(__doc__)
