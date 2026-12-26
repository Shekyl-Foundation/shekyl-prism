# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Reviewer's checks of part 3, the positive control (../SPEC.md, section F).

Written for the review of pull request 94. It shares no code with
sage/control.py or with rust/tests/part3.rs. Its point arithmetic is
third_walk.py's (this folder). Its only judge is the library's verifier,
asked through rust/src/bin/judge.rs.

    control_check.py derived
    control_check.py family

derived: the derived key of each line of ../vectors/control.tsv, by the
third implementation of the walk, against the line's own.

family: every change of a signature's two points (U, V) that leaves all
their multiples by 4 alone,

    U' = U + x11*U4 + x12*V4,    V' = V + x21*U4 + x22*V4,
    U4 = [2^(e-2)]U,  V4 = [2^(e-2)]V,

for each of the 255 matrices X = (x11 x12; x21 x22) over Z/4 other than
zero, with the sign rule applied again. The fifteen with every entry even
are the fifteen pairs of points of order 2 of section F.3, verdict 4. Each
is put to the verifier twice over:

  - the committed signature, changed, under its own key: verify;
  - the moved signature, changed, under its derived key: verify_scalar
    at the old scalar.

Expected, and asserted:

  - none accepted;
  - Pairing exactly when x11 + x22 is not 0 mod 4. The pairing of the
    changed pair is the pairing of (U, V) to the power det(1 + 2^(e-2) X),
    which is 1 + 2^(e-2) (x11 + x22) mod 2^e;
  - Image at X = (2 0; 0 2) alone: both points multiplied by 1 + 2^(e-1);
  - Codomain at the other 62.

Needs pycryptodome (for third_walk.py) and the judge built:
`cargo build --release` in ../rust. Plain python3; no Sage.
"""
import collections
import itertools
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from third_walk import Walk  # noqa: E402

LINE = HERE.parent
ACCEPT = LINE.parent.parent / "prism-vectors" / "data" / "verify" / "accept"
JUDGE = LINE / "rust" / "target" / "release" / "judge"
FIELDS = ("E", "Px", "Py", "Qx", "Qy", "salt")


def control_lines():
    header, lines = None, []
    for text in open(LINE / "vectors" / "control.tsv"):
        text = text.rstrip("\n")
        if text.startswith("# set\t"):
            header = text[2:].split("\t")
        elif text and not text.startswith("#"):
            lines.append(dict(zip(header, text.split("\t"))))
    assert header is not None and len(lines) == 24, "control.tsv: 24 lines under a header"
    return lines


def vector(name):
    pairs = (text.rstrip("\n").split(" ", 1) for text in open(ACCEPT / (name + ".txt")))
    return {pair[0]: pair[1] for pair in pairs if len(pair) == 2}


class Judge:
    def __init__(self, set_name):
        self.process = subprocess.Popen(
            [str(JUDGE), set_name], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
        )
        self.asked = 0

    def ask(self, *words):
        self.process.stdin.write(" ".join(words) + "\n")
        self.process.stdin.flush()
        self.asked += 1
        return self.process.stdout.readline().strip()


def derived(lines):
    walks, equal = {}, 0
    for line in lines:
        walk = walks.setdefault(line["set"], Walk(line["set"]))
        key = bytes.fromhex(vector(line["vector"])["A"])
        mine = walk.rerandomize_public(key, bytes.fromhex(line["tweak"]))["derived"]
        if mine == line["derived"]:
            equal += 1
        else:
            print("DIFFERS", line["set"], line["vector"], line["tweak"][:16])
    print("derived key by the third implementation: equal on %d of %d lines" % (equal, len(lines)))
    return equal == len(lines)


def expected(X):
    if (X[0] + X[3]) % 4 != 0:
        return "refused Pairing"
    if X == (2, 0, 0, 2):
        return "refused Image"
    return "refused Codomain"


def family(walk, signature, request):
    """The 255 changed signatures and their verdicts; the count that differ from `expected`."""
    width = 2 * walk.nb

    def element(index):
        chunk = signature[index * width:(index + 1) * width]
        return (int.from_bytes(chunk[:walk.nb], "little"), int.from_bytes(chunk[walk.nb:], "little"))

    E = element(0)
    U, V = (element(1), element(2)), (element(3), element(4))
    salt = signature[5 * width:]

    def encode(P, Q, negate):
        if negate:
            P, Q = walk.pneg(P), walk.pneg(Q)
        points = b"".join(walk.enc(c) for c in (P[0], P[1], Q[0], Q[1]))
        return (signature[:width] + points + salt).hex()

    assert encode(U, V, False) == signature.hex(), "this file's encoding is not the signature's"
    assert request(encode(U, V, False)) == "accepted", "the unchanged signature is not accepted"

    def add(P, Q):
        if P is None:
            return Q
        if Q is None:
            return P
        return walk.padd(E, P, Q)

    def multiples(P):
        double = walk.padd(E, P, P)
        return [None, P, double, walk.padd(E, double, P)]

    quarter = 2 ** (walk.e - 2)
    of_U, of_V = multiples(walk.smul(E, quarter, U)), multiples(walk.smul(E, quarter, V))
    names, wrong = collections.Counter(), 0
    for X in itertools.product(range(4), repeat=4):
        if not any(X):
            continue
        P = add(U, add(of_U[X[0]], of_V[X[1]]))
        Q = add(V, add(of_U[X[2]], of_V[X[3]]))
        first, second = request(encode(P, Q, False)), request(encode(P, Q, True))
        # Exactly one of the two joint signs satisfies the sign rule.
        assert (first == "refused Sign") != (second == "refused Sign"), (X, first, second)
        verdict = second if first == "refused Sign" else first
        order = "order 2" if all(x % 2 == 0 for x in X) else "order 4"
        names[(order, verdict)] += 1
        if verdict != expected(X):
            wrong += 1
            print("  UNEXPECTED at X = %s: %s, expected %s" % (X, verdict, expected(X)))
    return names, wrong


def families(lines):
    walks, judges, total, wrong_total, seen = {}, {}, collections.Counter(), 0, set()
    for line in lines:
        name = line["set"]
        walk = walks.setdefault(name, Walk(name))
        judge = judges.setdefault(name, Judge(name))
        fields = vector(line["vector"])
        cases = []
        if line["vector"] not in seen:
            seen.add(line["vector"])
            committed = b"".join(bytes.fromhex(fields[key]) for key in FIELDS)
            message = fields["message"].encode().hex()
            cases.append((
                "committed, own key, verify", committed,
                lambda text, f=fields, m=message, j=judge: j.ask("verify", f["A"], m, text),
            ))
        cases.append((
            "moved, derived key, verify_scalar at the old s", bytes.fromhex(line["moved"]),
            lambda text, l=line, j=judge: j.ask("scalar", l["derived"], text, l["scalar"]),
        ))
        for label, signature, request in cases:
            names, wrong = family(walk, signature, request)
            total.update(names)
            wrong_total += wrong
            tweak = int.from_bytes(bytes.fromhex(line["tweak"])[:8], "little")
            counts = "; ".join("%s %s x%d" % (k[0], k[1][8:], n) for k, n in sorted(names.items()))
            print("%s %s tweak %d: %s | %s" % (name, line["vector"], tweak, label, counts), flush=True)
    print("all: " + "; ".join("%s %s x%d" % (k[0], k[1], n) for k, n in sorted(total.items())))
    print("verifier calls: %d; verdicts not as expected: %d" % (
        sum(judge.asked for judge in judges.values()), wrong_total))
    return wrong_total == 0


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    lines = control_lines()
    if mode == "derived":
        ok = derived(lines)
    elif mode == "family":
        ok = families(lines)
    else:
        print(__doc__)
        return 2
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
