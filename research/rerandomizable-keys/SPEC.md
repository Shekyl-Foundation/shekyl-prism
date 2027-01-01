# Rerandomizable keys: research specification

Part 1 of the rerandomizable-keys research line (ledger O52 on `dev`).
Written 2026-12-24, and amended the same day (below). Part 2
implemented sections B.1 to B.7 twice, in `sage/` and in `rust/`. Part
3 ran the positive control of section F, and its round trip. `REPORT.md` has what was run.
Nothing here is on `dev`.

Paths under `docs/` and crate paths are on `dev` at `27f8c2d` unless a
line says otherwise. The `research` branch does not carry the Round 0
note or the papers this document cites; they are read from `dev`.

## Amendments

**2026-12-24, with the brief for part 2 (Rick).** Made before any code
of part 2, from the review of part 1. Each names the sections it
changes.

- **A1. Hop 1's second point (B.2, B.4, D.2, G, H.13). Ruled by Rick.**
  Hop 1 no longer takes the verifier's `Q`. The verifier chooses `Q`
  between two candidates by the parity of a square root taken on the
  projective coordinates its ladder returns (ledger O21), so the derived
  key's bytes depended on a ladder's internal coordinates, and a second
  implementation could match only by copying that ladder operation for
  operation. The walk's `Q` is now the lesser of the two abscissas of
  `P ± R`, a function of the points.
- **A2. The key is not public for privacy (B.9).** `check_public`'s
  index search is variable-time in the recipient's key, which an
  observer of a payment must not learn. A row is added, with the method
  that costs nothing.
- **A3. What shekyl-core publishes, and when (B.9 row 8, E.2).** An
  output carries a hiding commitment and not a hash anyone can match;
  the key is revealed at the spend. Row 8 and its recommendation are
  restated in those terms, with a third option.
- **A4. Tests (G).** `walk_scale_free` is added to part 2, and
  `q_is_above_zero` covers both candidates. Part 3's
  `control_negatives` gains two signatures with a point of order 2
  added.
- **A5. Small (A, README).** The Robert PDF is on `dev`. The line has
  five parts, not four.

**2026-12-24, from part 2.** Found while writing the two
implementations. None changes a byte or a refusal of the function.

- **P1. An accepted key is supersingular (B.2).** Derived: a key that
  passes row 6 has `(p+1)²` points, at the five sets. So what section B
  derives from "Frobenius acts as `[−p]`" holds for every key
  `check_public` accepts and not only for an honest one.
- **P2. Two rows share a name twice (B.1).** Rows 1 and 7 are both
  `Length` and rows 6 and 11 both `Basis`. The vectors record the row
  with the name.
- **P3. `walk_agrees` read two ways (G).** "At least 1,000 tweaks a set
  … on at least 4 keys a set" is 1,000 tweaks in all, or 1,000 on each
  key. It is the second.
- **P4. `model_is_pinned` on abscissas (G).** An implementation that
  uses B.9 row 2 cannot start hop 1 from the two models in which the
  kernel is above `(0,0)`; it covers four of the six.
- **P5. `walk_vectors` has more columns (G).**
- **P6. Labels.** The two "Derived, spot-checked" statements and B.5's
  "reached for free" are now **Ran**, by committed tests.
- **P7. Zero is a square (Notation).** B.6 takes the least `n` with
  `x_n² + A₁·x_n + 1` a non-square, and that value is zero when `x_n` is
  the abscissa of a point of order 2. Part 1 did not say which way zero
  counts. It is a square, so such a candidate is passed over. **Ran**
  (`zero_is_a_square`, in both implementations): with
  `A₁ = −(u² + 1)/u` the search passes over `n = 1`. Both had it so
  before the test, each from its library's convention, and no walk of
  part 2 met the case (counted on the 20,000 of `walk_agrees`).
- **P8. The index search is stated (B.2). From the review of part 2,
  2026-12-25.** B.2 defined `P` by "the least index the search
  accepts", which pointed to `VERIFIER_SPEC.md` and from there to the C
  reference. Neither implementation of part 2 wrote the search from
  this document: the Rust calls the verifier's and the Sage copies
  `basis_index`. The reviewer's independent implementation used the
  plain statement now in B.2 and reproduced `P` and `R` on the 20 test
  keys.

- **P9. One value where the code and the statement of the index search
  differ (B.2). From the review of part 2; written in part 3.** In the
  second case the code accepts a candidate at which `x² + A·x + 1` is
  zero and the plain statement does not. The value needs `A²` in `F_p`,
  and then `A` is a square, so it cannot occur in that case.

**2026-12-25, from part 3.** What running section F corrected in it or
settled where it was silent. None changes a byte or a refusal of
section B.

- **C1. The inputs (F.1).** No signer is run and there is no step 0:
  sixteen committed accepted signatures are under a key already in its
  least model.
- **C2. Whose pair (F.1, F.2).** F.2 said "the canonical basis
  `(P₁, Q₁)`" and did not say that it is the verifier's and not the
  walk's (A1). A signature's points are images of the verifier's pair,
  which is defined by the verifier's ladder (ledger O21). The mover
  does not implement that ladder, so it asks the verifier for the pair
  of every curve.
- **C3. The point outside (F.2, step 3).** F.2 took `W` among the next
  curve's basis points. The mover takes a half of the image of the
  basis point above the kernel, which is outside `H` by construction,
  and writes the verifier's pair in the basis it gives. The four
  candidates are the same four homomorphisms.
- **C4. No pairing filter (F.2, step 4).** All four candidates are put
  to the verifier at every step, so the refusal of each wrong one is
  measured.
- **C5. Between the hops (F.2).** F.2 did not say in which model hop
  2's kernel is built when every curve is presented in its least model.
  It is built in B.5's and carried across.
- **C6. What refuses the wrong candidates (F.2). Ran.** `Codomain` for
  the one the pairing cannot tell from the right one, `Pairing` for the
  other two, at every step. Section F had named no refusal.
- **C7. Verdict 0 (F.3).** The judge is shown to accept before anything
  is moved.
- **C8. The prime-degree case (F.3, G).** F.3 said the two cases of
  verdict 3 are exhibited "by choosing messages". The message and the
  salt belong to the committed signature, so tweaks are chosen. The
  refusal there is `Image`, as F.3 expected by analogy; it is now
  **Ran**. Verdict 4's signatures with points of order 2 added are put
  to `verify` under the master key: under the derived key `verify`
  says `Composite` whatever is added. `verify_scalar` at the old scalar
  has no such stop, and C10 adds it.
- **C9. The status of two steps of the proof obligation (E.3).** Step 5
  was "Derived, not run" and is Ran on 24 instances. Step 2 gains the
  sentence that the forward move was exhibited. Neither is a written
  step of a proof, and E.3 says so.

**2026-12-25, from the review of part 3.** The reviewer's findings F1
to F4 on pull request 94.

- **C10. A negative that reaches the relation on a moved signature
  (F.3, G).** The fifteen pairs of points of order 2 are also added to
  each moved signature and put to `verify_scalar` under the derived key
  at the old scalar. None is accepted.
- **C11. The family of 255 (F.3, G).** The fifteen are the corner of
  the 255 changes of a signature's points that leave both of the
  verifier's kernels alone. One rule gives the verdict of each, and the
  reviewer ran all of them on the 30 signatures
  (`review/control_check.py`).
- **C12. Four sentences (F.1, F.5, E.3).** That a mover "cannot
  compute" the verifier's `Q`; that the control "is not a reduction"
  because it asks the verifier; that the backward move was not run,
  without saying what it is; and step 5's "Ran" without the part that
  is Read. Each is restated.
- **C13. The round trip (F.3 verdict 5, F.5, E.3 step 2, G). Ran.**
  The review's F5, on Rick's word. Each moved signature is carried back
  along the dual walk by the same step procedure and returns to the
  committed signature, byte for byte, on 24 of 24. Section F had no
  backward walk and F.5 said it was not run.

**2026-12-25, from the reviewer's second look at part 3.**

- **C14. The round trip is no check of the verifier (F.3 verdict 5,
  F.5). Derived, by the reviewer.** The review's F5 said a wrong
  candidate accepted at some step would have to cancel exactly for the
  committed bytes to return, and verdict 5 repeated it. For the one
  wrong candidate the pairing cannot refuse, the cancellation is exact
  and automatic: the step back does not see the difference. The
  sentence is replaced by the derivation. Verdict 5's `Q₂` was also
  described wrongly: it generates the kernel of hop 1's dual, not hop
  2's kernel.

**2026-12-31, with the brief for part 4 (Rick).** Made before any code
of part 4. No byte and no refusal changes.

- **W1. What "fixed work" means (B.9).** A definition, about a built
  binary: the same instructions and the same addresses whatever the
  value. It is not a statement about the time of an instruction.
- **W2. The secret values of the walk (B.9).** Two: the tweak with
  everything computed from it, and the checked key with both of its
  models. The walk from a checked key is to be fixed work in both.
- **W3. The exits (B.9).** The only places a secret value may decide a
  branch: the verdict, once, after the last step; and, in the
  variable-time form of row 8 only, the entry to the search on the
  derived key.
- **W4. Row 7, completed (B.9).** The part 2 walk also stops at six
  conditions the specification derives cannot occur. In a fixed-work
  walk each is a mask like the three refusals, and the verdict is
  stated for the case that several are set.
- **W5. Part 4's tests (G).**

**2027-01-01, from part 4's results.** No byte and no refusal changes.

- **W6. What was measured (B.9, B.10). Ran.** B.9 gains a table of
  what part 4 measured at each row, and B.10 the measured figures on
  one x86-64 build machine. B.10's "nothing in this part is measured"
  is now true of the floor device only.
- **W7. The character test (B.9, B.10).** B.9 costed row 4 as 128
  exponentiations in `F_p`, "about 64,000 squarings" at `p500`, and
  said rows 4 and 8 are not small against a hop. The field library's
  Legendre symbol is a binary-GCD loop of fixed length, not an
  exponentiation. Row 4 by fixed work is 3% to 13% of the walk.
- **W8. Row 8 by fixed work (B.9).** "It costs more than the rest of
  the walk" was an estimate and is wrong on the machine measured:
  costed, not built, it is 0.61 to 0.79 of the rest of the walk.
- **W9. The binaries examined are not fixed work by W1 (B.9). Ran.**
  Two branches on secret values were found in them, both inside the
  field library `fp2` 0.6.0 and both made by the compiler from masked
  source. The recommendation for rows 1 to 7 now names them.
- **W10. Four choices the fixed-work method forces (B.9).** Which of
  several counterexample conditions is named; what a walk with a mask
  set computes; row 6's ties; and the inversion of zero. None changes
  a byte or a refusal on any known input.

## Labels

Every statement of fact carries one of four labels, as
`docs/SIGNER_SPEC.md` uses them, or is marked a heuristic.

- **Ran**: executed. Here that means `python3 mixing_table.py` in this
  folder, unless another command is named.
- **Read**: read in the document or source at the place named.
- **Derived**: argued in this document, not machine-checked.
- **Open**: not established.
- *heuristic*: an estimate of a probability that treats values as
  independent or as typical without proof. No byte, refusal or security
  claim of this document depends on one.

Two statements of part 1 were checked then with throwaway programs and
marked "Derived, spot-checked". Part 2 committed the tests (section G),
and they are now **Ran**, with the test named where the statement is
(P6). For parts 2, 3 and 4, **Ran** means the runs recorded in
`REPORT.md`.

## A. Scope and status

This is a research specification. It defines two public operations,
`check_public` and `rerandomize_public`, exactly enough that two
independent implementations agree on every output byte and every
refusal. It states what the matching secret operation asks of the Rust
signer, the security statement the construction aims at, a positive
control, and the tests for parts 2, 3 and 4.

It is not normative for the library. The later library design round may
change the public shape: names, types, the split between calls, the
refusal names. What it must not change without a new research round is
the function from `(set, key bytes, tweak)` to derived key bytes.

It replaces the Round 0 note (`docs/DESIGN_NOTE_ROUND0.md`) wherever the
two differ. Section H lists every difference.

It rests on these rulings:

- the five rulings recorded in the Round 0 note (two full hops at every
  set; the mandatory constant-rate check of the derived key's hash; the
  prior-art gate; the review target; the positive control);
- Rick, 2026-12-24: this line runs on the `research` branch;
- Rick, 2026-12-24: `rerandomize_secret` is built in the Rust signer,
  once the signer has the stages it needs. It is not added to the native
  C backend and is not taken from an outside implementation. This line
  states what it asks of the signer (section D) and does not build it.

What was read for this part:

| Source | What was read | Status |
| --- | --- | --- |
| ePrint 2026/1169, Basso, Borin, Corte-Real Santos, Dartois, Invernizzi, Maino, Pedersen, Seck, *Isogeny-based Signatures with Randomizable Keys* (`docs/papers/2026-1169_Isogeny_Signatures.pdf`) | Sections 1 to 6, Appendix A.1, the statement and proof of Theorem 3 in A.2, A.3, Appendix B, Appendix C. The reference list was skimmed. | **Read** in full |
| Robert, ePrint 2024/1071, *On the efficient representation of isogenies (a survey)* | Section 2.1 (the definition of an efficient representation), 2.4, 2.5; Theorem 5.19, Remark 5.20, Definition 5.21, Corollary 5.22; Propositions 6.4, 6.11 and 6.15 with their proofs; Examples 6.16 and 6.17; open question (3) of Section 6; Appendix B.1, B.2 and Remark B.1. | **Read** in those parts, not in full. The PDF is on `dev` since `a815eff` (`docs/papers/2024-1071_Representations_Isogenies.pdf`). |
| ePrint 2026/2312 (ECLIPSE), 37-page revision (`docs/papers/2026-2312_ECLIPSE.pdf`) | Definition 2, Theorem 3 with its proof and remarks, Lemmas 4 and 5, the sampler paragraph after Lemma 5, Section 9. | **Read** in those parts |
| ePrint 2023/1524, *SoK: Signatures With Randomizable Keys* (`docs/papers/2023-1524_SoK_Randomizable_Keys.pdf`) | Definitions 13, 15, 16 and 17 with Figures 8, 10, 11 and 12; Section 5.4. | **Read** in those parts |
| `docs/VERIFIER_SPEC.md`, `docs/SIGNER_SPEC.md` (introduction, 1.2, 1.6, 2.4.1), `docs/SALT_PROTOCOL.md`, `docs/SECURITY_ARGUMENT.md` section 6, `prism-verify/src/basis.rs`, `prism-isogeny/src/torsion.rs`, `prism-verify/src/challenge.rs`, `prism-verify/src/research.rs` | As named. | **Read** |

ePrint 2026/443 (the PRISM paper) was not re-read for this part. Its
Problem 4 and Definition 6 are cited as ECLIPSE's Definition 2 quotes
them.

## B. `check_public` and `rerandomize_public`

### Notation

`p = f·2^e − 1` is one of the five primes of `docs/PARAMETER_SETS.md`.
`F_p²` is `F_p[i]` with `i² = −1`. "The fp2 order" is the order of
`VERIFIER_SPEC.md`, "Normalization": compare the real components as
integers in `[0, p)` first, then the imaginary ones. "Lesser" and
"least" are in that order. A *square* is a square in `F_p²`, and zero
is a square (P7): a *non-square* is never zero.

A curve is `E_A: y² = x³ + A·x² + x`. Its points of order 2 are `(0,0)`
and `(α, 0)`, `(1/α, 0)` for the roots `α` of `x² + A·x + 1`. For a point
`X` of order `2^e`, *the top of `X`* is `[2^(e−1)]X`, a point of order 2.
`X` is *above `(0,0)`* when its top is `(0,0)`.

`SetId` is the four bytes of `VERIFIER_SPEC.md`, "Tagged containers and
the accept list": `e` then `f`, each a little-endian 16-bit integer.
`A_bytes` is the bare public key of the set: the canonical little-endian
encoding of `A`, real component first.

### B.1 Inputs, outputs, encodings and refusals

```
check_public(set, key_bytes)               -> a checked key, or a refusal
rerandomize_public(set, key_bytes, tweak)  -> derived_key_bytes, or a refusal
```

- `set` is one of the five sets, by its `SetId`.
- `key_bytes` is a bare public key of that set: 64, 82, 96, 128 or 168
  bytes.
- `tweak` is exactly 32 bytes. Every 32-byte string is admissible.
- `derived_key_bytes` is a bare public key of the same set, of the same
  length. A caller that needs the tagged form puts `SetId` in front, as
  `VERIFIER_SPEC.md` does.

`rerandomize_public` runs `check_public` on its key first. A caller that
holds a checked key need not repeat it; the function of the bytes is the
same.

**Refusals of `check_public`**, in this order, each before the next.
The names are `VerifyError`'s.

| Order | Refusal | Condition | New here |
| ---: | --- | --- | --- |
| 1 | `Length` | `key_bytes` is not the set's key length | no |
| 2 | `Canonical` | a field component is not in `[0, p)` | no |
| 3 | `Origin` | `A = 0` | no |
| 4 | `Singular` | `A² = 4` | no |
| 5 | `Model` | `A² − 4` is not a square; or `A² = 3`; or `2·A² = 9`; or `A` is not the least coefficient of its class (B.2) | yes, for a key |
| 6 | `Basis` | the basis-index search finds no index within the set's search bound, or the points the index names are not a basis of `E[2^e]` | no |

Two names are used twice (P2): `Length` for rows 1 and 7, and `Basis`
for rows 6 and 11 below. A refusal is its row. The vectors of part 2
write `row:name`.

Rows 1 to 4 and 6 are `PublicKey::<S>::from_bytes` of
`VERIFIER_SPEC.md`, "The two entries", unchanged (**Read**). Row 5 is
the rule that document applies to a response curve ("Normalization"),
applied to a key. A key that `from_bytes` accepts can fail row 5: the
verifier has no canonical model for a key (ledger O28).

**Refusals of `rerandomize_public`**, in this order: the six above for
the key, then `Length` for a tweak that is not 32 bytes, then the four
of the walk. The walk's names are this document's; the library round
may rename them.

| Order | Refusal | Condition | Defined in |
| ---: | --- | --- | --- |
| 7 | `Length` | `tweak` is not 32 bytes | B.1 |
| 8 | `Intermediate` | the intermediate curve has `j ∈ {0, 1728}` | B.5 |
| 9 | `SecondPoint` | no candidate within the bound gives the second point of hop 2 | B.6 |
| 10 | `Endpoint` | the endpoint has `j ∈ {0, 1728}` | B.7 |
| 11 | `Basis` | the derived key fails row 6 of `check_public` | B.7 |

The refusal returned is the first row whose condition holds. A row
after a refusal is not evaluated, so an implementation that stops at the
first refusal and one that computes every step and reports the earliest
flag (B.9) return the same thing.

There is no retry and no counter anywhere in the walk (B.8).

### B.2 Key form

**The model.** A key is the least Montgomery coefficient of its
isomorphism class. The candidates are those of `VERIFIER_SPEC.md`,
"Normalization": `±A`, and `±(3α + A)/λ` for the two roots `α` of
`x² + A·x + 1`, with `λ² = α² − 1`. A root whose `λ` is not in `F_p²`
gives no candidate. `A² − 4` not a square is `Model`. The classes
`j = 0` (`A² = 3`) and `j = 1728` (`A = 0` or `2·A² = 9`) are excluded:
their extra automorphisms mean a coefficient alone does not normalize
them, and the walk's counting argument (B.6) and the mixing bound's
stationary weights (C) are simplest without them.

This settles, for this research line, the question ledger O28 and
ruling R3 of `SIGNER_SPEC.md` leave open: a rerandomizable key is in the
least model, and so is a derived key (B.7). The reason is that the key's
bytes enter the challenge hash, and the same curve reached by key
generation and by a walk must be one key. Section D states it as a
condition on key generation. O28 itself stays open on `dev` until the
main lane rules.

**The basis.** The canonical basis is that of `VERIFIER_SPEC.md`,
"Canonical public-key basis", with no change:

- `P`: the index point, cleared by the odd cofactor `f`. Its uncleared
  abscissa is `−A/(1 + i·b)` when `A` is a square and `n·A` when it is
  not, for the least index the search accepts.
  **The search, stated here (P8; Read, `prism-verify/src/basis.rs`).**
  When `A` is a square, the index is the least `b ≥ 1` such that
  `1 + b²` is a non-square of `F_p` and `x² + A·x + 1` is a non-square
  at `x = −A/(1 + i·b)`. When `A` is not a square, it is the least
  `n ≥ 1` such that `x² + A·x + 1` is a non-square at `x = n·A`. Both
  are within the set's search bound; none found is `Basis` (row 6). The
  code tests equivalent forms: `A²·(z − 1) − z²` with `z = 1 + i·b` in
  the first case, which is `−z²` times that value, and
  `x·(x² + A·x + 1)` a square in the second, with `x` a non-square.
  The second form differs from the statement at one value: where
  `x² + A·x + 1` is zero the product is zero, a square, so the code
  accepts a candidate the statement passes over. That value cannot
  occur (P9; **Derived**): `x = n·A` with `x² + A·x + 1 = 0` gives
  `A² = −1/(n² + n)`, an element of `F_p`, so `A` is in `F_p` or is `i`
  times an element of `F_p`; either has a norm that is a square of
  `F_p`, so `A` is a square, and the second case is the one where it is
  not.
- `R`: the point with uncleared abscissa `−x − A`, where `x` is `P`'s
  uncleared abscissa, cleared by `f`.
- `Q = difference(P, R)`, computed after clearing, from the coordinates
  the cofactor ladder returns. `P − Q` has `R`'s abscissa.

The verifier's pair is `(P, Q)`, with `x(P − Q) = x(R)` fixing the
relative sign.

**The walk's second point (A1).** The walk takes `P` and `R` as above
and does not take the verifier's `Q`. `difference` chooses between the
two candidates `P − R` and `P + R` by the parity of a square root, read
on the projective coordinates the cofactor ladder returns (ledger O21):
it is a function of a ladder's internal state and not of the points.
The walk's rule is a function of the points:

- the two abscissas of `P ± R` are the roots in `X/Z` of B.6's
  quadratic, `Bzz·X² − 2·Bxz·X·Z + Bxx·Z² = 0`, with the biquadratic
  forms taken at `x(P)` and `x(R)`;
- each root is written as one field element;
- the walk's `Q` is the point whose abscissa is the lesser of the two
  in the fp2 order. The two differ, since neither `P` nor `R` has
  order 2.

`x(P − Q) = x(R)` for either root: if `Q = P − R` then `P − Q = R`, and
if `Q = P + R` then `P − Q = −R`. So hop 1's ladder takes
`(x(P), x(Q), x(R))`. From here on, "`Q`" in sections B and D is the
walk's `Q` unless the verifier's is named, and "the walk's pair" is
`(P, Q)` with that `Q`.

What does not change:

- **Both candidates are above `(0,0)`** (the derivation below covers
  `P − R` and `P + R` alike), so B.4's table, its count and B.9 row 2
  stand.
- **Row 6 of `check_public` gives the same verdict for either.** The
  other candidate is `2P − Q`. It has order `2^e` exactly when `Q`
  does, and `(P, 2P − Q)` is a basis exactly when `(P, Q)` is.
- The walk's `Q` is the verifier's on about half of keys and `2P − Q`
  for the verifier's `Q` on the rest (heuristic; `q_is_above_zero`
  reports the count).

**Which point lies above `(0,0)`.** Both candidates for `Q` do. `P`
does not, and `R` does not.

- **Read.** In both branches of the index search the uncleared abscissa
  of `P` is a non-square: `−A/(1 + i·b)` is a square times a non-square
  (`basis.rs`, the comment in `nqr_factor_index`), and `n·A` with `A` a
  non-square is a non-square, since every element of `F_p` is a square
  in `F_p²`. `R`'s uncleared abscissa is `P`'s times `i·b` in the first
  branch and times `−(n+1)/n` in the second, a square each time, so it
  is a non-square too.
- **Derived.** Let `W` be a point of `E(F_p²)`, and write the order-2
  part of the group through a basis `(B₁, B₂)` of `E[p+1]` with `B₁`
  above `(0,0)`: `W = a·B₁ + b·B₂`. The Tate pairing of level 2 with
  `(0,0)` sends `W` to the class of `x(W)` modulo squares. Frobenius
  acts on these curves as `[−p]`, so that pairing is
  `e₂((0,0), [(p+1)/2]W) = (−1)^b`. Hence `x(W)` is a non-square exactly
  when `b` is odd. A point above `(0,0)` has `a` odd and `b` even, so
  its abscissa is a square. `P` and `R` have non-square abscissas
  before clearing, and clearing by the odd `f` keeps the parity of `b`,
  so both have `b` odd and neither is above `(0,0)`. Each of `P − R` and
  `P + R` has `b` even. `Basis` passing means the verifier's `Q`, one
  of the two, has order `2^e`, so its `a` is odd; the other is
  `2P − Q`, whose `a` differs from it by an even number and is odd too.
  So both are above `(0,0)`.
- **Ran** (`q_is_above_zero`, in Sage on full points and in Rust on
  abscissas). On the 113 distinct keys of the committed vectors
  (`p248`, `p376`, `p500`), as given and in their least models, and on
  the 20 test keys: both candidates are above `(0,0)`, and `P` and `R`
  are not (61 of the 113 with `A` a square, 52 without). The walk's `Q`
  is the verifier's on 64 of the 113 as given.

**A key that passes row 6 is supersingular (P1; Derived).** At the five
sets.

- The index search returns an abscissa on the curve, in both branches
  (**Read**, `basis.rs`): the first branch's test makes
  `x·(x² + A·x + 1)` a product of two non-squares, and the second tests
  it. `R`'s abscissa is on the curve when `P`'s is, since their ratio
  is a square (above). So `P` and `Q` are points of `E_A(F_p²)`, not of
  its twist.
- Row 6 says they are a basis of `E_A[2^e]`, so `2^(2e)` divides
  `#E_A(F_p²) = p² + 1 − t`, with `|t| ≤ 2p`.
- `p² + 1 = f²·2^(2e) − 2p`, so `t ≡ −2p (mod 2^(2e))`. The next such
  value is `−2p + 2^(2e)`, which exceeds `2p` when `2^e > 4f`. That
  holds at the five sets, and not at every toy prime.
- So `t = −2p`: the curve has `(p+1)²` points and is supersingular, and
  its Frobenius is `[−p]`, because `(π + p)² = 0` in a ring without
  nilpotents.

What follows: every statement of section B that starts from "Frobenius
acts as `[−p]`" holds for every key `check_public` accepts, honest or
not, and on every curve the walk reaches from it. No accepted key
brings the walk to a state this section does not define. An ordinary
curve's coefficient is always refused, by row 5 or row 6
(`refuses_non_supersingular`).

The module documentation of `prism-isogeny/src/torsion.rs` says "`R` is
the point above `(0, 0)`" (line 13, and again at `even_basis`). By the
above that sentence is wrong: it is `Q`, by either candidate. The line
is `dev`'s and is not changed here; it was reported in part 1's pull
request.

**What follows for the walk.** Of the three families of hop-1 kernels
(B.4), `P + [2k]Q` and `P + [2k+1]Q` are never above `(0,0)`, and
`[2k]P + Q` always is.

### B.3 The stream

```
stream = cSHAKE256(X = SetId || A_bytes || tweak,
                   L = 8·3·W bits,
                   N = "",
                   S = "shekyl-prism-rerand-walk-v1")
```

`A_bytes` is the checked key's bytes, as given. `W = ⌈(e + 1)/8⌉` bytes:
32, 41, 48, 63 and 84 at the five sets, so the stream is 96, 123, 144,
189 and 252 bytes (**Ran**, table 4). The function name `N` is empty and
`S` is the customization string, as in the challenge hash
(`prism-verify/src/challenge.rs`, **Read**).

The stream is three fields of `W` bytes, in order. Each field is read as
a little-endian integer, byte 0 least significant.

| Field | Bytes | Value | Range |
| --- | --- | --- | --- |
| `F₁` | `[0, W)` | `k₁ = F₁ mod 2^(e−1)` | `e − 1` bits |
| `F₂` | `[W, 2W)` | `r = F₂ mod 2^(e+1)`, then `d = r mod 3` | `d ∈ {0, 1, 2}` |
| `F₃` | `[2W, 3W)` | `k₂ = F₃ mod 2^e` | `e` bits |

"mod `2^n`" keeps the low `n` bits and drops the rest. Bit `j` of a
scalar is bit `j mod 8` of byte `⌊j/8⌋` of its field. Nothing else is
drawn, and nothing is drawn twice.

### B.4 Hop 1

Let `(P, Q)` be the walk's pair of B.2: the canonical `P`, and the
walk's `Q` (A1). The kernel generator `K₁` and the complement point `C`
are:

| `d` | `K₁` | `C` | Above `(0,0)` |
| ---: | --- | --- | --- |
| 0 | `P + [2·k₁]Q` | `Q` | no |
| 1 | `P + [2·k₁ + 1]Q` | `Q` | no |
| 2 | `[2·k₁]P + Q` | `P` | yes |

`C` is the basis point that does not carry coefficient 1 in `K₁`.
`ψ₁: E → E₁ = E/⟨K₁⟩` is the isogeny with kernel `⟨K₁⟩`, of degree
`2^e`. The subgroup is what is defined; `K₁` and `−K₁` generate the same
one, so only `x(K₁)` is needed, and the relative sign of `P` and `Q` is
fixed by `x(P − Q) = x(R)` (B.2). Rows 0 and 1 are what a three-point
ladder returns on `(x(P), x(Q), x(R))` and the scalar; row 2 on
`(x(Q), x(P), x(R))`, since `x(Q − P) = x(P − Q)`.

**Every cyclic subgroup of order `2^e` exactly once (Derived).** A
cyclic subgroup of order `2^e` of `E[2^e]` has a generator `a·P + b·Q`
with `a` or `b` odd. If `a` is odd, it has exactly one generator of the
form `P + m·Q`, `m ∈ [0, 2^e)`: rows 0 and 1, by the parity of `m`. If
`a` is even, `b` is odd and it has exactly one generator `m·P + Q` with
`m` even: row 2. That is `2^(e−1)` subgroups a row and `3·2^(e−1)` in
all, which is the number of cyclic subgroups of order `2^e`.

**The distribution (Derived).** `k₁` is uniform on its range when the
stream is uniform. `d` is `r mod 3` for `r` uniform on `e + 1` bits, at
total variation distance exactly `(2/3)·2^−(e+1)` from uniform. That is
below the mixing bound of section C by 133 to 344 bits (**Ran**, table
3). A fixed 128-bit selector, at 128.58 bits, is below it only at
`p248`.

### B.5 The intermediate curve's model

`E₁` is held in the Montgomery model fixed by two conditions:

1. `(0,0)` is the point of order 2 of the kernel of the dual of `ψ₁`.
   That kernel is `ψ₁(E[2^e]) = ⟨ψ₁(C)⟩`, so the condition is that
   `ψ₁(C)` is above `(0,0)`.
2. Of the two coefficients that satisfy 1, `A₁` is the lesser.

`Intermediate` is the refusal when `A₁ = 0`, `A₁² = 3` or `2·A₁² = 9`,
that is when `j(E₁) ∈ {0, 1728}`. It is tested on either of the two
coefficients of condition 1; the three equations are unchanged by
`A₁ → −A₁`.

**The rule pins one coefficient (Derived).** For a curve with
`j ∉ {0, 1728}`, a Montgomery model is a choice of which point of order
2 is `(0,0)` and of a scaling `x → x/μ` that keeps the product of the
other two roots equal to 1, so `μ² = 1`. That is three points and two
signs: the six coefficients of B.2. Condition 1 chooses the point and
condition 2 the sign.

**It does not depend on the implementation.** The rule names a curve, a
point of it and an order on the field. It does not name an isogeny
formula, a chain strategy or the model hop 1 started from.

**Implementations reach it for free (Derived; Ran in both
implementations: the top of `ψ₁(C)` was `(0,0)` in the model the chain
returned on every walk of part 2).** The 2-isogeny with kernel `(α, 0)`, `α ≠ 0`,
has codomain coefficient `2·(1 − 2α²)` under `x → x·(α·x − 1)/(x − α)`,
which sends both other points of order 2 to `(0,0)`: the codomain's
`(0,0)` is the dual's kernel. A chain of such steps, or of 4-isogeny
steps whose last 2-isogeny factor has that form, ends in a model
satisfying condition 1. Condition 2 is then one comparison and, when
`−A₁` is the lesser, the map `x → −x` on every point carried.

**The reason for this rule.** A hop-2 kernel must not contain the
dual's point of order 2 (that is the non-backtracking condition), so
with that point at `(0,0)` no hop-2 kernel is above `(0,0)`. Hop 2 then
needs no special first step and has no path that depends on the tweak.
The second point of hop 2 is also found by one character test a
candidate (B.6), because "independent of `ψ₁(C)`" becomes "non-square
abscissa".

**The alternative considered.** The least of the six coefficients, as
for a key. It costs a square root and two more for the `λ`, puts
`(0,0)` at a point unrelated to hop 2, and makes one hop-2 direction in
two a kernel above `(0,0)` or not according to the tweak. It is
rejected.

### B.6 Hop 2

Hop 2 is Algorithm 1 of 2026/1169 (lines 4 and 5) on `E₁` in the model
of B.5, with the choices that algorithm leaves open fixed here.

**`Q₂`.** `Q₂ = ψ₁(C)`, held as its abscissa in the model of B.5. It
has order `2^e` and is above `(0,0)`. `ψ₁` is defined up to sign, and
the abscissa does not see the sign.

**`P₂`.** Let `b₀` be the least positive integer with `1 + b₀²` a
non-square modulo `p`: 5, 2, 6, 4 and 5 at the five sets (**Ran**,
table 4). Let `u = 1 + b₀·i`, a non-square of `F_p²` because its norm
is a non-square of `F_p`. The candidates are `x_n = n·u` for
`n = 1, 2, …, 128`; each is a non-square. `P₂ = [f](x_n : 1)` for the
least `n` such that `x_n² + A₁·x_n + 1` is a non-square. If no `n ≤ 128`
qualifies, the refusal is `SecondPoint`.

- **`x_n` is on `E₁` (Derived).** `x³ + A₁x² + x = x·(x² + A₁x + 1)` is
  a product of two non-squares, a square, and `x_n ≠ 0`.
- **`P₂` has order `2^e` and is independent of `Q₂` (Derived).** By the
  pairing argument of B.2 on `E₁`, whose `(0,0)` is the top of `Q₂`: a
  non-square abscissa means the coefficient `b` of `(x_n : 1)` is odd.
  `f` is odd, so `P₂` has `b` odd: it has order `2^e`, and its top is
  not `(0,0)` and not zero. So the tops of `P₂` and `Q₂` differ and the
  two points are a basis of `E₁[2^e]`. No comparison with `Q₂` is made:
  the model of B.5 makes the independence automatic.
- **Ran** (`second_point`, in Sage on full points and in Rust on
  abscissas): order `2^e` and a top other than `(0,0)` on every walk of
  part 2. `REPORT.md` has the distribution of `n`.
- **The bound.** Each candidate qualifies with probability about 1/2,
  so `SecondPoint` has probability about `2^−128` (heuristic, from
  treating the candidates as independent; B.8).

This rule is not the canonical basis of `VERIFIER_SPEC.md` applied to
`A₁`. That one branches on whether `A₁` is a square and searches to the
set's bound, 256 to 768 candidates. This one has no branch, one
character test a candidate, and a bound of 128 at every set, which
matters when the work is fixed (B.9). `E₁` is never a key, so nothing
needs its canonical basis.

**`D₂`.** The two abscissas of `P₂ ± Q₂` are the roots in `X/Z` of
`Bzz·X² − 2·Bxz·X·Z + Bxx·Z² = 0`, with the biquadratic forms of
`VERIFIER_SPEC.md`. `D₂` is the lesser of the two, each written as one
field element. The two differ, since neither point has order 2. This
rule does not read the parity of a square root and does not depend on
projective coordinates, so ledger O21 does not reach hop 2.

**The kernel.** `K₂` is the point with abscissa
`x(P₂ + [k₂]Q₂′)`, where `Q₂′` is the one of `±Q₂` with
`x(P₂ − Q₂′) = D₂`. It is what a three-point ladder returns on
`(x(P₂), x(Q₂), D₂)` and the scalar `k₂`. `ψ₂: E₁ → E′ = E₁/⟨K₂⟩` has
degree `2^e`.

**Each of the `2^e` non-backtracking subgroups exactly once
(Derived).** By B.4's count applied to the basis `(P₂, Q₂′)`, the
subgroups `⟨P₂ + m·Q₂′⟩`, `m ∈ [0, 2^e)`, are `2^e` distinct cyclic
subgroups of order `2^e`, and the remaining `2^(e−1)` are the
`⟨m·P₂ + Q₂′⟩` with `m` even. The top of `P₂ + m·Q₂′` is the top of
`P₂` plus `m` times `(0,0)`, which is never `(0,0)`. The top of
`m·P₂ + Q₂′` with `m` even is `(0,0)`. `ψ₂ ∘ ψ₁` is cyclic exactly when
`ker ψ₂` does not contain the dual's point of order 2, which is `(0,0)`.
So the non-backtracking subgroups are exactly the `⟨P₂ + m·Q₂′⟩`, and
`k₂` uniform on `[0, 2^e)` draws each once.

Together with B.4 the walk is one of `3·2^(e−1) · 2^e = 3·2^(2e−1)`
cyclic isogenies of degree `2^(2e)` from the key, each exactly once.
That is all of them: a 3-regular graph has `3·2^(k−1)` non-backtracking
walks of length `k`.

This replaces the Round 0 note's comparison of `[2^(e−1)]D₁` against
three points of order 2 and its one extra bit.

### B.7 The derived key

`Endpoint` is the refusal when `j(E′) ∈ {0, 1728}`, tested on whatever
coefficient the chain returns: `A = 0`, `A² = 3` or `2·A² = 9`.

Otherwise the derived key `A′` is the least coefficient of `E′`, by the
rule of B.2, and `derived_key_bytes` is its canonical encoding. On a
curve reached by the walk `A² − 4` is a square and both `λ` are in
`F_p²`, so there are always six candidates (**Derived**: the
`2^e`-torsion of a curve isogenous to the key is rational, as
`VERIFIER_SPEC.md` says of an honest response curve).

Last, the derived key must pass row 6 of `check_public`: the basis-index
search on `A′` within the set's bound, and the test that the named
points are a basis. If it does not, the refusal is `Basis`. Rows 1 to 5
hold by construction. So a value `rerandomize_public` returns is always
a key `check_public` accepts. This is ledger O15's requirement on key
generation, applied to the walk.

### B.8 Refusals, not retries

The walk refuses; it never retries with a counter. A retry is a loop
no test can reach, and a refusal is one comparison.

| Refusal | Probability over the tweak | Label |
| --- | --- | --- |
| `Intermediate` | For a key whose curve is typical: about `10/(p − 1)`, the stationary weight of the two classes (`6/(p−1)` for 1728 and `4/(p−1)` for 0: weights are proportional to the inverse of the number of automorphisms, and the total mass is `(p−1)/24`). `j = 0` is supersingular only at `p324` and `p500`. One hop does not mix (section C), so "typical" is a heuristic. For an arbitrary key: at most the number of cyclic `2^e`-isogenies from the key to the two curves, over `3·2^(e−1)`; no bound on that number is proved here. | **Derived** for the weight; heuristic for its use after one hop; **Open** for a bound that holds for every key |
| `SecondPoint` | about `2^−128` | heuristic |
| `Endpoint` | at most `10/(p − 1)` plus the bound of section C | **Derived** from Theorem 1 |
| `Basis` | about `2^−(N/2)` for search bound `N`: `2^−128`, `2^−192`, `2^−192`, `2^−256`, `2^−384` | heuristic; the estimate is `basis.rs`'s |

`10/(p−1)` is below `2^−246`, `2^−322`, `2^−378`, `2^−501` and `2^−664`
at the five sets.

A refusal harms only a payment to that key under that tweak: the
sender sees it and cannot pay. A key chosen so that `Intermediate` is
frequent harms its own owner. No test reaches any of the four (section
G says what is tested in their place).

### B.9 Constant time in the tweak

The tweak is secret from a chain observer, and the walk runs on the
sender's device and, on a constant-rate cadence, on the recipient's
(ruling 2). The sender knows the tweak. The party a tweak-dependent
running time informs is whoever can time one of those two devices.

**The key is public for unforgeability and not for privacy (A2).** A
forger is given the key. An observer of a payment is not to learn whose
key the sender is paying to, and the key is the recipient's address. So
a running time that depends on the key informs whoever can time the
sender's device, as the table's row 0 says.

**What shekyl-core publishes, and when (A3).** Read in shekyl-core at
`2f74a6cbe6`: `docs/design/FCMP_SPEND_LINKABILITY.md`, rule R2, and
`docs/design/PQ_OUTPUT_KEY_CUSTODY.md` section 6.

- An output carries a commitment to its key that hides which output a
  revealed key belongs to. It is not a hash anyone can match against a
  key: R2 rules out any deterministic public function of the key.
- The key is revealed when the output is spent. Every observer learns
  the key then, and not whose it is, nor which output it was.
- So a value that is a function of the derived key alone is not
  "already on chain". It is published at the spend, to everyone, with
  nothing that ties it to a device or an address.

**Fixed work (W1).** A function is *fixed work* in a value when, for a
given set, every execution takes the same sequence of instructions and
reads and writes the same sequence of addresses, whatever the value.
It is a statement about a built binary, not about source. It does not
say that each instruction takes the same time for every operand, and it
says nothing of power or emissions. Timing is part 5's subject.

**The secret values of the walk (W2).** Two, and the walk from a
checked key is to be fixed work in both:

- the tweak, and everything computed from it: the stream, `k₁`, `d`,
  `k₂` and every curve and point after them;
- the checked key: its bytes as the stream absorbs them, and both of
  its models (row 2). This is what row 0 is for: a payment then shows a
  timing observer nothing of who is paid.

The set is public, and so is everything that follows from the set
alone: `e`, `f`, `b₀`, the lengths, the bounds and the shape of every
loop.

**The exits (W3).** The only places a secret value may decide a branch:

| Exit | Where | What it reveals |
| --- | --- | --- |
| The verdict | once, after the last step | which refusal, if any: events with the probabilities of B.8 |
| Row 8, variable time only | before the basis search on the derived key | whether any mask of row 7 is set, which is the verdict's event one step early; then what row 8 states |

The second exit tests the masks before it searches because the search
is the verifier's, which takes a key: with a mask set the bytes in hand
need not be one.

Every choice that depends on the tweak, or on a value the tweak
determines, is listed. For each: a fixed-work method and its cost, and
what a variable-time method reveals.

| # | Choice | Fixed-work method | Its cost | What variable time reveals |
| ---: | --- | --- | --- | --- |
| 0 | The basis-index search on the key, in `check_public` (row 6 of B.1) | Run `check_public` once, when an address is first read, and keep the checked key and its two models (row 2). A payment then runs no search on the key. | nothing per payment; one `check_public` an address | the index and the branch of the recipient's key: about 3 bits of who is being paid, the same bits at every payment to that key |
| 1 | Hop 1's direction `d` | Select the triple `(base, step, difference)` and the scalar by masks: `(P, Q, P−Q; 2k₁)`, `(P, Q, P−Q; 2k₁+1)`, `(Q, P, P−Q; 2k₁)`. One ladder of `e` steps for all three. | three masked selects | `d`: `log₂ 3` bits of the walk |
| 2 | A hop-1 kernel above `(0,0)` (`d = 2`) | Hold the key in two models, both computed by `check_public` from the key alone: the given one, and the one with the top of `P` at `(0,0)`. Run hop 1 from the second when `d = 2`, selected by mask. The kernel's top is then never `(0,0)` and one isogeny routine serves. By B.5 the intermediate curve and `x(Q₂)` do not depend on the model hop 1 started from. | per key: one square root for `λ` and three abscissas moved. Per walk: masked selects | whether `d = 2` |
| 3 | The sign of `A₁` (B.5, condition 2) | One inversion to an affine coefficient, a masked comparison, a masked negation of `A₁` and `x(Q₂)`. | one inversion | one bit of `A₁` |
| 4 | The search for `P₂` (B.6) | Test all 128 candidates and select the least qualifying `n` by mask. | 128 character tests against an expected 2 | the index `n`: about 2 bits of a function of `E₁` |
| 5 | `D₂` (B.6) | One square root, one inversion, a masked comparison. | as stated | one bit of a function of `E₁` |
| 6 | The model of `E′` (B.7) | Three square roots, the inversions, a masked minimum of six. | as stated | which candidate won: about 2.6 bits of a function of `E′` |
| 7 | The three refusals of the curve classes and of the search (`Intermediate`, `SecondPoint`, `Endpoint`) | Carry a flag for each, finish the walk on whatever values result, and report the earliest flag at the end. | three masked tests | that the event occurred, which has the probability of B.8 |
| 8 | The basis-index search on `A′` (B.7) | Run both branches of the search to the set's bound and select. Or leave the search off the walk (below). | 2·`N` character tests, `N` = 256 to 768; or nothing | the index and the branch of the derived key: about 3 bits of a function of the derived key. The key is revealed at the spend (A3), so a timing observer recognises the spend of this output among about one in eight |

**Row 7, completed (W4).** Besides the three refusals, the part 2 walk
stops at six conditions on secret values that this specification
derives cannot occur, and reports a counterexample to the
specification:

| # | Where | The condition | Why it cannot occur |
| ---: | --- | --- | --- |
| 1 | hop 1's chain | a step's kernel is `(0,0)` or infinity | B.9 row 2 for the first step; after any step `(0,0)` is the dual's kernel, which a cyclic chain does not take (B.5) |
| 2 | B.5 | the chain's codomain is not a curve (`c24 = 0`) | each step's kernel is a point of order 2 other than `(0,0)` |
| 3 | B.6, `D₂` | the abscissas of `P₂ ± Q₂` are not two field elements: the discriminant has no root, or `Bzz = 0` | both points are rational and `P₂ ≠ ±Q₂` |
| 4 | hop 2's chain | as 1 | the top of `K₂` is never `(0,0)` (B.6) |
| 5 | B.7 | as 2, at the endpoint | as 2 |
| 6 | B.7 | the endpoint has fewer than six coefficients: `A² − 4` is not a square, a `λ` is not in `F_p²`, or a `λ` is zero | the `2^e`-torsion of a curve reached by the walk is rational (B.7) |

In a fixed-work walk each of the six is a mask, all of its parts
folded into it, carried to the end like the three refusals, and the
walk finishes on whatever values result. The verdict is the earliest
refusal of B.1's order if a refusal's mask is set, and otherwise
"counterexample" if any of the six is. The part 2 walk returns instead
the first event in the order of execution. The two differ only on an
input where one of the six holds and a later refusal's mask is also
set; no input is known to reach any of the six, so no test can tell the
two rules apart, and B.1's "the first row whose condition holds" is
unchanged for every input on which the specification's derivations
hold.

Four more choices that a fixed-work walk must make and the text above
does not (W10). Each is what part 4's walk does; none changes a byte or
a refusal on an input where the derivations hold.

- With several of the six conditions set and no refusal, the
  counterexample named is the one of least number in the table.
- A walk with a mask set finishes on the values that result. Nothing
  is substituted for them, and its bytes are not returned.
- Row 6's masked minimum keeps the first of two equal candidates.
  Equal candidates are condition 6's ground.
- The inverse of zero is zero, with the condition's mask set beside
  it. The variable-time walk has no value there.

The checks on public sizes (the tweak's length, the stream's length,
the drawn values' widths) stay ordinary branches.

The Round 0 note's "16 candidates, then fall back" is row 4 with a
second path behind it. It is removed: there is one path of 128
candidates and a refusal.

A character test is one exponentiation in `F_p`, or one fixed-schedule
Jacobi symbol; a square root in `F_p²` is two exponentiations. Rows 1,
2, 3, 5, 6 and 7 are small against a hop. By exponentiation rows 4 and
8 would not be: at `p500`, 128 character tests are about 64,000
squarings in `F_p`, and row 8 about eight times that. The field
library's test is the second kind, a binary-GCD loop of fixed length,
and with it row 4 is 3% to 13% of the walk (W7; the table of what was
measured, below).

**What this specification requires.** The bytes and refusals do not
depend on the method, so both are conforming. The recommendation for a
wallet build, for the main lane to rule on with the figures of parts 4 and 5:

- row 0 by its method: `check_public` when an address is first read,
  never inside a payment;
- rows 1 to 7 by the fixed-work method. Then nothing before the derived
  key is revealed by timing;
- row 8 is not recommended either way here; it has three options, and
  what each costs is stated (A3).

**Row 8's three options.** What variable time reveals is about 3 bits
of a function of the derived key. The derived key is revealed at the
spend and nowhere before, and nothing on chain ties it to its output
(A3). So those bits tie *the device that was timed* to *a key revealed
later*: the timing observer recognises the spend among about one in
eight.

- **On the sender's device** that is inside a residual shekyl-core
  already records: the sender knows the derived key outright and
  recognises the spend with certainty (`PQ_OUTPUT_KEY_CUSTODY.md`
  section 6, first row of the wargame). A timing observer of the sender
  gets 3 bits of what the sender has in full.
- **On the recipient's device** it is new: a link from the wallet that
  was timed to its own spend, by an observer who holds no secret.

The options:

1. **Fixed work.** Both branches to the bound, selected by mask.
   Costed and not built, it is 0.61 to 0.79 of the rest of the walk on
   the machine of part 4, and 2.5 to 2.8 times the variable-time
   search (W8). The costing leaves out the masked selection and the
   order and span tests on masked values, so it is a floor.
2. **Variable time.** The cost is the expected few tests; the leak is
   the one above, on both devices.
3. **Leave the search off the walk.** `rerandomize_public` returns
   `A′` without row 11. No time then depends on the index. The price is
   a derived key the verifier refuses as `Basis`, with the probability
   B.8 gives for that row, and it is found at the spend, when the
   output cannot be spent under that key. The function from
   `(set, key, tweak)` to bytes is unchanged wherever row 11 passes.

This specification keeps row 11 in the walk (B.1, B.7) and the choice
between the three is the main lane's, with the figures of parts 4 and 5.

Row 4's variable-time form reveals a function of the intermediate
curve, which is never published. No use of it is known without the
tweak, and with the tweak nothing here is secret. It is still a
tweak-dependent time, and the standing rule (G4, G7) is that such a
path is fixed or its leak is stated and accepted. It is stated here; it
is not accepted here.

**What part 4 measured (W6).** `REPORT.md`, part 4, has the commands
and the tables. Times are medians on one x86-64 build machine, which is
not the floor device, at `p248` / `p500` / `p664`. "Nothing reported"
is of two built binaries, x86-64 and AArch64, on 1,761 walks: Memcheck
with the tweak and the key marked undefined (x86-64), and the equality
of control-flow traces (both).

| # | Fixed-work method, as built | Its time | In the binaries |
| ---: | --- | --- | --- |
| 0 | `check_public` once; the walk starts from the checked key and its two models | 0.66 / 3.61 / 7.63 ms, once an address, and a fifth of a walk from bytes | not examined: the key is public to `check_public` |
| 1, 2 | 11 masked selects | under 1 µs | nothing reported |
| 3 | one inversion, a masked comparison, two masked negations | 2.4 / 7.1 / 10.7 µs | the inversion: finding 1 |
| 4 | 128 candidates, each one product, one square and one character test | 235 / 567 / 821 µs: 13% / 5% / 3% of the walk, and 16 to 37 times the variable-time row | nothing reported |
| 5 | one square root, one inversion, a masked minimum of two | 13 / 60 / 134 µs | finding 1; the square root: finding 2 |
| 6 | three square roots, three inversions, a masked minimum of six | 41 / 173 / 389 µs | findings 1 and 2 |
| 7 | nine masks (W4), and one verdict from them after the last step | under 2 µs | nothing reported before the exit |
| 8 | variable time behind its exit, or off. Fixed work: costed, not built | variable 0.50 / 2.82 / 6.02 ms; fixed work 1.38 / 7.18 / 15.36 ms, costed | variable: reported under its exit only |

The whole fixed-work walk from a checked key, with row 8 off, is 1.80 /
11.41 / 25.30 ms, 0.78 to 0.84 of the variable-time walk with its row
8; with row 8 variable it is 0.99 to 1.07 times. Its counts of field
operations are the same on every walk tried (`fixed_counts_constant`).

**The binaries examined are not fixed work by W1 (W9).** Two branches
on secret values are in them. Both are inside `fp2` 0.6.0, the field
library under `prism-field`; at both the source is a mask and the
branch is the compiler's; and part 4 changed neither.

1. **x86-64, `p248` only.** The base field's division forces its
   result to zero when the divisor is zero, and that step was compiled
   to a jump. Every inversion and every square root in `F_p²` reaches
   it: rows 3, 5 and 6 and the end of hop 2. It is taken when the
   divisor is zero: at an inversion, a zero operand; at a square
   root, a zero operand or, for about half of them, an operand with
   no root. In this walk each of those is one of W4's conditions 2,
   3, 5 and 6. So what it reveals here is an event this specification
   derives cannot occur, and no walk of the runs took it.
2. **AArch64, all five sets.** The square root in `F_p²` halves a
   value of the base field, and the halving's masked addition of the
   modulus was compiled to a jump on the value's lowest bit. The walk
   takes four square roots (rows 5 and 6), so a walk reveals four bits
   of functions of `E₁` and `E′` to whoever sees its branches. These
   are other bits than the ones rows 5 and 6 reveal in variable time.

With the blocks of those two sites left out, the traces of the
fixed-work walk are one class at each set on both architectures.

So "rows 1 to 7 by the fixed-work method" in the recommendation below
is met by the walk's own code and not yet by a binary: it needs the
two sites repaired in `fp2` or in the library's field, and a check of
each build, since a branch of this kind is the compiler's choice and
moves with the toolchain, the target and the set. Whether either site
is reached with a secret operand elsewhere in the library is the main
lane's question; part 4 did not look.

### B.10 Cost

Nothing here is measured on the floor device. Two estimates are kept,
and part 5 replaces both there. Part 4's figures on one x86-64 build
machine follow them (W6).

**The Round 0 estimate, reproduced.** From the note's section 6.1,
calibrated there from measured `F_p²` timings and an operation count. It
does not include rows 4, 6 and 8 of B.9 or the second model of row 2,
and its own caveat is that ECLIPSE's measured ratio suggests it is about
two times too low.

| Set | `check_public`, floor device / x86-64 | Two hops, floor device / x86-64 | Measured verification, floor device / x86-64 |
| --- | ---: | ---: | ---: |
| `p248` | 2.0 / 0.27 ms | 11.0 / 1.45 ms | 89.1 / 11.4 ms |
| `p324` | 4.8 / 0.65 ms | 27.1 / 3.63 ms | 192.1 / 25.0 ms |
| `p376` | 5.5 / 0.81 ms | 31.6 / 4.58 ms | 231.7 / 32.5 ms |
| `p500` | 12.9 / 1.87 ms | 75.8 / 10.97 ms | 521.1 / 73.9 ms |
| `p664` | 29.8 / 4.10 ms | 181.0 / 24.76 ms | 1171.3 / 165.0 ms |

**What this specification adds, in operations.** `X` is one
exponentiation in `F_p` (about `log₂ p` squarings), `I` one inversion.

| Step | Variable time | Fixed work |
| --- | --- | --- |
| `check_public`, row 5: the least-model test | `6 X` (three square roots) + `3 I` | the same; the key is public |
| `check_public`: the second model of B.9 row 2 | `e − 1` doublings, shared with the basis test | the same |
| B.5: the sign of `A₁` | `1 I` | `1 I` |
| B.6: `P₂` | about `2 X` expected, plus the cofactor ladder | `128 X`, plus the cofactor ladder |
| B.6: `D₂` | `2 X + 1 I` | `2 X + 1 I` |
| B.7: the model of `E′` | `6 X + 3 I` | `6 X + 3 I` |
| B.7: `Basis` on `A′` | about `4 X` expected, plus about `6e` doublings | `2·N X`, plus about `6e` doublings |

The basis test's `6e` doublings are `VERIFIER_SPEC.md`'s figure
("The two entries"): about 3.9% of a verification's products at `p248`.

**Measured, x86-64 (W6).** Part 4, `REPORT.md`: one build machine
(Intel Core i9-11950H), one thread, medians of 201 calls over four
keys, the first of six runs. The machine was not idle in any of them,
and later runs are faster by nothing to 20%: the times are good to
about a fifth, and the ratios between the columns held across the six.
It is not the floor device.

| Set | `check_public` | Walk from a checked key, variable time | Fixed work, row 8 off | Fixed work, row 8 variable | The two hops alone, fixed work | Row 4, variable / fixed | Row 8, variable / fixed (costed) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | 0.66 ms | 2.18 ms | 1.80 ms | 2.31 ms | 1.47 ms | 13 / 235 µs | 0.50 / 1.38 ms |
| `p324` | 1.38 ms | 5.09 ms | 4.03 ms | 5.16 ms | 3.51 ms | 9 / 314 µs | 1.07 / 2.83 ms |
| `p376` | 1.83 ms | 6.81 ms | 5.38 ms | 6.79 ms | 4.63 ms | 26 / 405 µs | 1.39 / 3.69 ms |
| `p500` | 3.61 ms | 14.12 ms | 11.41 ms | 14.29 ms | 10.32 ms | 25 / 567 µs | 2.82 / 7.18 ms |
| `p664` | 7.63 ms | 31.18 ms | 25.30 ms | 31.36 ms | 23.81 ms | 42 / 821 µs | 6.02 / 15.36 ms |

- "The two hops alone" is the two ladders and the two chains. Against
  the Round 0 estimate's x86-64 column (1.45, 3.63, 4.58, 10.97,
  24.76 ms) it is between 6% below and 2% above in this run; the
  other runs' times are up to a fifth lower. The
  estimate's own caveat, that it is about two times too low, is not
  borne out on this machine. `check_public` is 1.9 to 2.5 times its estimate: it
  has the least-model test, the second model and the basis search,
  which the estimate leaves out.
- In the operations table, `X` for a character test is an
  exponentiation. The library's test is not one (W7): one candidate of
  row 4, with its product and its square, is 1.8 to 6.4 µs.
- The fixed-work walk makes the same `F_p²` operations on every walk:
  at `p500`, 55,948 products, 15,242 squares, 6 inversions, 4 square
  roots, 128 character tests and 4,147 selects. The variable-time
  walk with its row 8 makes 67,950 products and 21,163 squares at the
  median.

## C. Mixing

Theorem 1 of 2026/1169 (a case of Theorem 11 of *Supersingular Curves
You Can Trust*, which was not read): for any distribution on the
supersingular `ℓ`-isogeny graph, the distribution after a uniformly
random non-backtracking isogeny of degree `ℓ^k` is within total
variation distance

```
(1/4) · sqrt((p − 1)/ℓ^k) · ((ℓ + 1)(k + 1) − 2)/(ℓ + 1)
```

of the stationary distribution. At `ℓ = 2` the last factor is
`k + 1/3`.

**Tables (Ran: `python3 mixing_table.py`, its tables 1 to 4 in order).** Bits are
`−log₂` of the bound, rounded down.

| Set | `p` | `log2 p` | `k = 2e` | Theorem 1, bits | Proposition 6 solved for `lambda`, bits | Difference |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `p248` | `5*2^248 - 1` | 250.32 | 496 | 115.88 | 118.36 | 2.48 |
| `p324` | `3*2^324 - 1` | 325.58 | 648 | 153.86 | 156.53 | 2.67 |
| `p376` | `65*2^376 - 1` | 382.02 | 752 | 177.43 | 180.21 | 2.78 |
| `p500` | `27*2^500 - 1` | 504.75 | 1000 | 239.65 | 242.63 | 2.98 |
| `p664` | `17*2^664 - 1` | 668.09 | 1328 | 321.58 | 324.76 | 3.19 |

| Set | `k = 2e` | Theorem 1 >= 128 | Proposition 6 >= 128 | Theorem 1 >= 192 | Proposition 6 >= 192 | Theorem 1 >= 256 | Proposition 6 >= 256 | Theorem 1 at one hop, `k = e`, bits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | 496 | 521 | 516 | 650 | 644 | 778 | 772 | -7.12 |
| `p324` | 648 | 597 | 591 | 725 | 720 | 854 | 848 | -7.14 |
| `p376` | 752 | 653 | 648 | 782 | 776 | 910 | 904 | -9.57 |
| `p500` | 1000 | 776 | 771 | 905 | 899 | 1033 | 1027 | -9.35 |
| `p664` | 1328 | 940 | 934 | 1069 | 1063 | 1197 | 1191 | -9.42 |

Tables 3 and 4 of the script, used in B.3, B.4 and B.6:

| Set | Selector width `e + 1` | Selector bias, bits | Theorem 1 at `k = 2e`, bits | Bias below the bound by, bits |
| --- | ---: | ---: | ---: | ---: |
| `p248` | 249 | 249.58 | 115.88 | 133.70 |
| `p324` | 325 | 325.58 | 153.86 | 171.71 |
| `p376` | 377 | 377.58 | 177.43 | 200.15 |
| `p500` | 501 | 501.58 | 239.65 | 261.92 |
| `p664` | 665 | 665.58 | 321.58 | 344.00 |

| Set | `e` | `f` | Field width `W`, bytes | Stream length `3W`, bytes | `b0` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `p248` | 248 | 5 | 32 | 96 | 5 |
| `p324` | 324 | 3 | 41 | 123 | 2 |
| `p376` | 376 | 65 | 48 | 144 | 6 |
| `p500` | 500 | 27 | 63 | 189 | 4 |
| `p664` | 664 | 17 | 84 | 252 | 5 |

What the tables say:

- The Round 0 note's column (118, 157, 180, 243, 325 bits) is
  Proposition 6's condition `k ≥ log₂ p + 2λ + log₂ k` solved for `λ`.
  That condition drops Theorem 1's constants, and it is 2.5 to 3.2 bits
  above the theorem's own formula. The figures to quote are the
  theorem's: 115, 153, 177, 239 and 321 bits.
- Against the note's nominal levels: `p248` is 12 bits under 128 and
  `p376` is 14 bits under 192; `p324`, `p500` and `p664` are over, by
  25, 47 and 65 bits. Ruling 1 fixed two hops at every set with these
  shortfalls known to within three bits, and it stands.
- One hop gives a bound above 1 at every set: it says nothing.
- Definition 7's game compares two keys, so an adversary's advantage is
  at most twice the distance: one bit less than the table.

**Theorem 1 applies exactly (Derived).** The theorem is about a
uniformly random non-backtracking walk of length `k` from any start. By
B.4 and B.6 the walk here is each of the `3·2^(2e−1)` such walks from
the key exactly once, with `k₁`, `k₂` uniform and `d` within
`(2/3)·2^−(e+1)` of uniform. So the endpoint is within the table's bound
plus `(2/3)·2^−(e+1)` of stationary, for any key, when the stream is
uniform.

That exactness is why hop 1 covers all three directions. Algorithm 1 of
2026/1169 takes its first kernel as `P₁ + [rr₁]Q₁`, which is two of the
three directions from the key: `2^e` of the `3·2^(e−1)` subgroups. Its
walk is uniform on two thirds of the non-backtracking walks, and
Theorem 1's hypothesis is not met as stated. A bound of the same shape
with a larger constant is to be expected, since the excluded walks are
one third of all; it is not worked out here (**Open**). This
specification removes the question: its bound is the theorem's.

**The stream is not uniform; it is a hash of 32 bytes.** The bound
above is about the walk's randomness. The walk here is a deterministic
function of the key and a 32-byte tweak. The endpoint has at most
`2^256` values for a given key, and there are about `p/12` supersingular
curves, so at `p324` and above the endpoint's distribution over a
uniform tweak is far from stationary as a distribution. What holds is
this: with cSHAKE256 modelled as a random oracle and a tweak of
min-entropy `h` unknown to the adversary, an adversary making `Q`
oracle queries distinguishes the endpoint from a stationary curve with
advantage at most the table's bound plus `Q/2^h`. Unlinkability at the
isogeny layer is therefore statistical in the walk and computational in
the tweak, at no more than 256 bits. At `p664` the tweak, not the walk,
is the limit.

## D. What this asks of the Rust signer

`rerandomize_secret(sk, tweak) → sk′` is specified here as a contract.
It is built by the main lane in the Rust signer when the stages exist.
The main lane lifts this section into the signer's plan.

### D.1 Output, and the condition that makes it correct

A secret key is, for this section, a primitive left ideal `I` of `O₀` of
odd prime norm, the matrix `M` over `Z/2^e` with
`(P, Q)ᵗ = M · φ_I(P₀, Q₀)ᵗ`, and the salt key. `(P₀, Q₀)` is the fixed
basis of `E₀[2^e]` (`SIGNER_SPEC.md` 1.4.1), `φ_I: E₀ → E` the isogeny of
`I`, and `(P, Q)` the canonical basis of the key.

`sk′ = (I′, M′, salt_key′)` is correct when:

1. the curve of `I′` is the derived key: the codomain of `φ_{I′}`, in
   its least model, has coefficient `A′ = rerandomize_public(key, tweak)`;
2. `(P′, Q′)ᵗ = M′ · φ_{I′}(P₀, Q₀)ᵗ` for the canonical basis `(P′, Q′)`
   of `A′`;
3. `I′` is admitted as key generation's ideals are (`SIGNER_SPEC.md`
   2.2.3).

Then `sk′` has the shape of a freshly generated key, and `sign` and
`verify` are unchanged. If `rerandomize_public` refuses, so does
`rerandomize_secret`, with the same refusal.

### D.2 The steps, per hop, and what supplies each

Hop `i` starts from a secret `(I_{i−1}, M_{i−1})` on the curve
`E_{i−1}`, with `M_{i−1}` relative to the basis the public walk uses
there: the walk's pair at the key (B.2, A1), and `(P₂, Q₂′)` of B.6 on
the intermediate curve in the model of B.5.

A secret key's matrix is relative to the verifier's pair (D.1). At the
key the two pairs share `P`, and the walk's `Q` is the verifier's or
`2P − Q` for the verifier's `Q`. Where they differ, a kernel
`a·P + b·Q` in the walk's pair is `(a + 2b)·P − b·Q` in the
verifier's: step 1 at hop 1 takes `(a + 2b, −b)` in place of `(a, b)`.
Which case holds is a function of the key, computed once.

| Step | What it is | Supplied by |
| --- | --- | --- |
| 1. Kernel pulled back to `E₀` | `K_i = a·P + b·Q` in the walk's basis, so `K_i = φ_{I_{i−1}}(c·P₀ + d·Q₀)` with `(c, d) = (a, b)·M_{i−1}`: a product modulo `2^e`. At hop 1, `(a, b)` is first moved to the verifier's pair when the two differ (above) | stage 2a (`prism-int`): built |
| 2. Kernel to ideal | the left ideal `J_i` of norm `2^e` whose kernel is `⟨c·P₀ + d·Q₀⟩`; from the action of `O₀`'s basis on `(P₀, Q₀)` | the constants exist (stage 1, the action matrices of `SIGNER_SPEC.md` 1.4.2). The translation itself is not on the signer's path: 1.2 records that the reference's two kernel-and-ideal translations have no caller. **No stage supplies it yet.** |
| 3. Intersection | `I_{i−1} ∩ J_i`, of norm `N·2^e` for `N` the norm of `I_{i−1}`; the norms are coprime because `N` is odd. Its isogeny has kernel `E₀[I_{i−1}] ⊕ E₀[J_i]`, so it is `φ_{I_{i−1}}` followed by the isogeny with kernel `⟨K_i⟩` | **No stage supplies it yet.** Stage 2d's guarded intersection (2.4.1) is for a challenge ideal of prime norm `q ≡ 3 (mod 4)`, where `Z[i]/q` is a field; `Z[i]/2^e` is not. Q3 of 2.1.2 describes a general intersection for coprime norms, which the signing path does not use. |
| 4. An equivalent ideal of odd prime norm | so that the next matrix exists and the next kernel can be pulled back | stage 3 ("the equivalent prime-norm ideal for key generation"): to be written |
| 5. Translation | the isogeny of that ideal: its codomain and the images of `(P₀, Q₀)` | stage 4: to be written |
| 6. The new matrix | the walk's basis on the new curve in terms of those images: discrete logarithms in `E_i[2^e]`. After hop 1 the basis is `(P₂, Q₂′)` in the model of B.5; after hop 2 it is the canonical basis of `A′`. | stage 5 does this for the canonical basis in key generation: to be written. For hop 1 it must take a basis and a model as inputs. |
| 7. The check | the translated codomain is isomorphic to the public walk's curve at each hop; else refuse | stage 5 |

Two translations are needed, one a hop. ECLIPSE counts three because it
also translates once in `VerKey`.

The whole walk cannot be done as one ideal of norm `2^(2e)`: its kernel
is not rational, since only the `2^e`-torsion is. That is the reason
for the hop, on the secret side as on the public side, and it is
Appendix C of 2026/1169 (**Read**).

### D.3 Conditions on the rest of the signer

1. **The response sampler is uniform, with a proved bound.** Signing
   under a derived key is secure only if a signature's isogeny is
   uniform over the `q + 1` isogenies of the hashed degree from the key,
   up to a stated distance (section E, step 3). ECLIPSE proves
   `2/(d + 1)` for its own sampler. `docs/SECURITY_ARGUMENT.md` section
   6 leaves ours as an assumption about the implementation's
   distribution and lists the failure distribution as open. Stage 3
   must close it with a bound, or section E's statement cannot be made.
2. **Key generation emits the least model.** The model of B.2 and B.7,
   so that a curve has one key whether generated or derived (ledger O28,
   ruling R3).
3. **Key generation never issues a key `check_public` refuses.** Ledger
   O15, with row 5 added.
4. **The salt key.** `sk′` needs one. The Round 0 note derives
   `salt_key′ = cSHAKE256(S = "shekyl-prism-rerand-salt-v1"; SetId ||
   salt_key || tweak)`, 32 bytes. `docs/SALT_PROTOCOL.md` already puts
   the key's bytes in every salt, so two derived keys never share a salt
   stream even with one salt key; the derivation adds that learning
   one derived key's salt key does not give the master's. This
   specification keeps the note's derivation and leaves the choice to
   the signer's plan.
5. **The standing constant-time rules.** G4 and G7 and section 0 of
   `SIGNER_SPEC.md` apply to every step of D.2: the ideals, the
   matrices and the discrete logarithms of step 6 are secret. The tweak
   is secret from a chain observer on this side too.
6. **A fault or a leak in one derived key reaches the master key.** The
   walk is public to the sender, so `End(E′)` gives `End(E)`. What the
   signer does against faults and leakage for `sign` it does for
   `rerandomize_secret` and for signing under `sk′`, including
   verification before release.

## E. Security statement

Nothing in this section is proved here. It says what is to be proved,
where each step stands, and what the claim would be.

### E.1 Targets

In the terms of ePrint 2023/1524:

- **Unforgeability with the randomizer chosen by the adversary, in the
  strong form.** Definition 15 with `α = 1`, with the solid boxes of its
  Figure 10; the tuples recorded are (randomizer, message, signature),
  as in Definition 13 and Figure 8. The adversary gets the long-term
  key, a signing oracle that takes a message and a randomizer of its
  choice or none, and wins with an accepted `(ρ*, m*, σ*)` that the
  oracle did not return for that randomizer and message.
- **Unlinkability in the game of 2026/1169 Definition 7.** The adversary
  generates both long-term key pairs; one is rerandomized with a
  randomizer it does not see; it gets the derived key and a signing
  oracle under it. 2026/1169 names this (0, 1, 3) in the SoK's notation.
- **No unextractability claim** (Definition 17). A Shekyl address is
  public.

### E.2 Unlinkability at the system level

At the isogeny layer the bound is section C's: Theorem 1's distance,
doubled for the two keys, plus the selector's bias, plus `Q/2^h` for the
tweak in the random-oracle model.

In Shekyl the tweak is derived from `combined_ss`, the hybrid KEM's
shared secret, and the KEM ciphertext is on chain. So `h` is whatever
the hybrid KEM and the derivation's hash leave an observer, and
unlinkability at the system level rests on them: it is computational,
on the hybrid KEM and the hash, and no stronger than either.

What an observer has to link with (A3; read in shekyl-core at
`2f74a6cbe6`, as in B.9): the address, which is the long-term key; and
the derived key, which is revealed when the output is spent. The output
itself carries a hiding commitment to the derived key, whose blind
comes from `combined_ss`. It is not a hash of the key, and an observer
cannot match a revealed key to its output. So the question this
section's bound answers is whether a key seen at a spend can be tied to
an address.

Anyone who holds `combined_ss` computes the tweak and the blind. That
party links the derived key to the address, and recognises the spend of
the output it knows. Rerandomization does not close that; it is the
custody document's residual for direction (b) (section 6, first row of
its wargame).

Signatures under the derived key add nothing to the distance for an
unbounded adversary only if a signature reveals nothing about its key
beyond the key; that is the sampler condition again (E.3, step 3).

### E.3 The proof obligation

The statement to prove: in the random-oracle model, a strong forger
against derived keys (E.1) gives a solver of Problem 4 of ePrint
2026/443 (its Definition 6, the oracle `SPEDIO₂`, as ECLIPSE's
Definition 2 quotes them), with an explicit loss.

| # | Step | Citation | Status |
| ---: | --- | --- | --- |
| 1 | The base theorem: strong unforgeability of the prime-degree variant under Problem 4, with no rerandomization | ECLIPSE Theorem 3 | **Proved elsewhere, for a sibling scheme.** It is proved for ECLIPSE's encoding, hint basis and sampler, with the membership test idealised. Its transfer to our encoding, our acceptance relation (`docs/ACCEPTANCE_ARGUMENT.md`, whose premise is subject to review) and our deterministic primality test (ledger D7, O1) is **sketched** in `docs/SECURITY_ARGUMENT.md` section 6 and not written. |
| 2 | The two moves: answer a signing query under a derived key by pushing the oracle's isogeny forward along the walk; turn a forgery under a derived key into an isogeny from the instance curve by pulling it back along the walk's dual | 2026/1169 Proposition 4 | **Proved elsewhere for another scheme and a weaker notion; sketched for ours.** Proposition 4 is for PRISM-RK: degree `q(2^a − q)`, a hash without the key, existential unforgeability, and pushes computed by its Algorithm 2 with slack `f − a`. What carries over is that both moves are bijections on isogenies of a degree coprime to the walk's. ECLIPSE section 9 says its Theorem 3 "extends by one step per case" and that the extension "is sketched here, not written out". Nobody has written it. **The forward move was exhibited in part 3 (Ran):** on 24 runs a signature under the master key was carried to the derived key, and the verifier accepts it there at the old scalar (section F). **The backward procedure was run on the same 24 (Ran; C13):** each moved signature, carried back along the dual walk, is the committed signature byte for byte (F.3, verdict 5). The inputs of the backward walk are images of the forward one, not forgeries, and an exhibited move is not the written step. |
| 3 | The sampler condition: a pushed-forward oracle isogeny is distributed as a fresh signature under the derived key | 2026/1169 Proposition 2; ECLIPSE fact (i) | **Proved elsewhere given a uniform sampler; open for ours.** Proposition 2 needs the signer's isogeny uniform among those of its degree. ECLIPSE proves `2/(d+1)` for its sampler. Ours has no bound (D.3, condition 1). |
| 4 | The push-forward is computable by the reduction, although the signature's torsion leaves only two bits of slack | Robert, ePrint 2024/1071, Proposition 6.15 | **Proved elsewhere, as read; see the reading below.** |
| 5 | The key bytes in the challenge are the only thing that refuses a moved signature | section F | **Ran, on 24 moved signatures at three sets** (part 3). Each passes the relation under its derived key at the old scalar, and `verify` refuses it: `Composite` on 18, and `Image` on the 6 whose degree under the derived key is prime. That is an instance of the statement, not a proof of it. **Read** (`prism-verify/src/lib.rs` `verify`, `research.rs` `verify_scalar`): the two entries are `open` then `accept`, and differ only in where the scalar comes from, the hash of the key's bytes, the salt and the message, or the caller. So "accepted by one and refused by the other" names the scalar as the only difference by the code's construction, on every input; the run adds which names the refusal takes. |
| 6 | Two randomizers that give the same derived key | this document | **Sketched.** With records kept by randomizer, a second walk to the same curve would let a signature be replayed as a forgery. Two different cyclic walks of degree `2^(2e)` between the same two curves give a non-scalar endomorphism of the key's curve. In the random-oracle model the chance that any two of `Q` queried walks from one key meet is about `Q²` times `12/(p−1)` plus section C's bound. The term must be in the theorem, or the game must record by derived key, as ECLIPSE section 9 does. |

**The reading of Robert's Proposition 6.15.** The proposition: given
efficient representations of an `n₁`-isogeny `φ₁: E₀ → E₁` and an
`n₂`-isogeny `φ₂: E₀ → E₂` with `n₁` and `n₂` coprime, one can
efficiently find efficient representations of both push-forwards. Its
proof composes `φ₂` with the dual of `φ₁` (Proposition 6.4) and splits
the result (Proposition 6.11). An efficient representation, in the
survey's Section 2.1, is data from which the image of any point over any
finite extension is computed in polynomial time.

- Its hypotheses are coprime degrees and efficient representations.
  There is no hypothesis on how much torsion the representation was
  given with, so **slack does not enter**. The proofs work through
  auxiliary smooth torsion coprime to both degrees, over extension
  fields, in dimension up to 8.
- A signature here is an efficient representation of its isogeny
  (**Derived**): it gives the images of a basis of `E[2^e]` for an
  isogeny of odd degree `q < 2^(2e−5)`, embedded with the integer `s` in
  an isogeny of degree `2^(2e−5)` computed in two halves. That is the
  survey's Appendix B.2, the relaxation from `N > n` to `N² > n`, whose
  condition (an auxiliary isogeny given by integers) holds.
- The output is an efficient representation of the push-forward, not
  the images of a basis of the new curve's `2^e`-torsion. Those are
  obtained by evaluating it at that basis, which the definition allows.
- So Proposition 6.15 **does cover** the push-forward a reduction
  needs, in polynomial time, whatever the slack. It is not a practical
  algorithm, as 2026/1169 section 4.2 says of it, and it is not what
  section F does.
- Example 6.16 is the practical hybrid case (one isogeny by its smooth
  kernel): the commuting square gives the push-forward "on nice
  points". Those points have order coprime to the kernel's, so for a
  2-power walk they are not the `2^e`-torsion. That clash is the reason
  2026/1169's Algorithm 2 needs `u_cmp ≤ f − a`, and the reason section
  F recovers one image per step by trial. Nothing in the survey supports
  section F's stepwise move; it stands on its own derivation, and since
  part 3 on its run (F.5).

**What the claim would be, once the steps are written:** strong
unforgeability under derived keys in the random-oracle model under
Problem 4 of 2026/443, with the base theorem's terms, the sampler's
distance once per signing query, and the walk-collision term of step 6.
It is a target for outside review (ruling 4), not a result.

## F. The positive control, as a procedure

Ruling 5: move a signature across the walk, show that it satisfies the
isogeny relation under the derived key with the old challenge, and that
it is refused only by the hash check on the key's bytes.

**Ran in part 3** (`sage/control.py` with the judge `rust/src/bin/judge.rs`;
`REPORT.md`, part 3): 24 runs at `p248`, `p376` and `p500`, 17,984
steps, with the verdicts of F.3. What the run corrected or settled in
this section is marked (C1 to C14, in the Amendments). Each run then
carries its moved signature back along the dual walk, 17,984 more
steps (verdict 5; C13).

### F.1 Inputs

A master key and a signature under it on some message, at `p248`,
`p376` or `p500` (the sets that have a signer). The walk is defined only
from a key in the form of B.2, and the existing signer does not emit
the least model (ledger O28). Part 3 takes committed signatures whose
key happens to be least (C1): 16 of the 107 of
`prism-vectors/data/verify/accept/`, 4, 4 and 8 at the three sets, each
under its own key (`rust/src/bin/plan.rs`, and the test
`control_inputs`). Each passes `verify` as it stands, so no signer is
run. The other way, not taken, is a step 0: the isomorphism from the
key's model to its least model, treated as a step of F.2 in which
nothing is missing (`τ` is known on all of `E[2^e]`, there is one
candidate, and it is tested).

A tweak. The walk `ψ = ψ₂ ∘ ψ₁` of section B, written as `2e`
steps of degree 2.

`s` is the signature's challenge scalar and `q = 2^(2e−5) − s²` its
degree. The signature's points are `P_sig = τ(P)` and `Q_sig = τ(Q)`
for `τ = [s⁻¹]σ` on `E[2^e]`, where `σ: E → E_sig` is the response
isogeny (`SIGNER_SPEC.md` 1.6) and `(P, Q)` is **the verifier's pair**
for the key, not the walk's (C2): the verifier's `Q` is defined by its
ladder's coordinates (ledger O21, A1). The verifier is public code and
anyone can compute that `Q`; the mover does not implement the ladder,
so it takes the three abscissas `x(P)`, `x(Q)`, `x(P − Q)` of every key
from the verifier. `τ` is a homomorphism on `E[2^e]`. The signature
fixes it up to one common sign, which the sign rule of the encoding
removes.

The verdicts use `prism_verify::research::verify_scalar(key, signature,
scalar, bits)`, which is behind the feature `research-reduced-width`
and verifies against a scalar the caller supplies, and
`prism_verify::verify`. `bits` is the set's full challenge width,
`e − 3`, at every call, and `scalar` is `s` in the whole bytes of that
width, little-endian.

### F.2 One step

At the start of a step: a curve `E`, a key in its least model, with a
signature under it, that is `E_sig` and `τ` on the verifier's pair
`(P, Q)` of `E`; and the step `φ: E → E₁` with kernel `⟨T⟩`, `T` of
order 2.

1. **Push the response curve.** `φ′: E_sig → E_sig,1` with kernel
   `⟨τ(T)⟩`. (`s` is odd, so `τ(T) = σ(T)`.)
2. **Push the known images.** The push-forward `σ₁` of `σ` by `φ`
   satisfies `σ₁ ∘ φ = φ′ ∘ σ`. So `τ₁ = [s⁻¹]σ₁` is known on
   `H = φ(E[2^e])`: `τ₁(φ(X)) = φ′(τ(X))`. `H` has index 2 in
   `E₁[2^e]`.
3. **A point outside (C3).** Let `X₁` be the one of `P`, `Q`, `P + Q`
   whose top is `T`, and `X₂` another of the three. `φ(X₁)` has order
   `2^(e−1)` and `φ(X₂)` order `2^e`. Take `B₁` with `2·B₁ = φ(X₁)`,
   any of the four, and `B₂ = φ(X₂)`. `(B₁, B₂)` is a basis of
   `E₁[2^e]`, `B₁` is outside `H`, and `τ₁(B₂) = φ′(τ(X₂))` is known.
4. **The candidates for the missing image.** `τ₁(B₁)` is one of the
   four points `Y` with `2Y = φ′(τ(X₁))`. They differ by the three
   points of order 2 of `E_sig,1`, and each gives a homomorphism on
   `E₁[2^e]` that extends the known half. The Weil pairing halves them:
   for every `h` in `H` the right `Y` satisfies
   `e(Y, τ₁(h)) = e(B₁, h)^(q·s⁻²)`. `τ₁(H)` has index 2 in the
   response curve's `2^e`-torsion, so exactly one point of order 2
   pairs trivially with all of it: the generator of the kernel of the
   dual of `φ′`. The four candidates fall into two pairs the pairing
   cannot tell apart. Part 3 uses no pairing filter and tests all four
   (C4).
5. **Test each.** Take the verifier's pair `(P₁, Q₁)` of `E₁` in its
   least model and write it in the basis: `P₁ = a·B₁ + b·B₂`,
   `Q₁ = c·B₁ + d·B₂`, by discrete logarithms in `E₁[2^e]`. For each
   candidate, form the signature: `E_sig,1` in its least model, the
   points `a·Y + b·τ₁(B₂)` and `c·Y + d·τ₁(B₂)` moved to that model, the
   sign rule of `VERIFIER_SPEC.md`, the original salt. Call
   `verify_scalar` with the key bytes of `E₁`, that signature, the
   scalar `s` and the full width.
6. **Keep the one that passes** and go to the next step.

Between the hops (C5): hop 2's kernel is defined in the model of B.5,
and the stepwise walk stands on the least model of `E₁`. The mover
builds `P₂`, `D₂` and `K₂` in B.5's model from the carried `ψ₁(C)` and
moves `K₂` to the least model.

**Exactly one passes (Derived; Ran at every one of 17,984 steps).** The
true `τ₁(B₁)` gives the bytes of a signature whose isogeny is `σ₁`, of
degree `q`, so it passes if the verifier is complete. A second
candidate would give a degree-`q` isogeny agreeing with `σ₁` on `H`,
which contains `E₁[2^(e−1)]`. Their difference vanishes there, so it is
`[2^(e−1)]β`, and `deg ≤ 4q < 2^(2e−3) < 2^(2e−2)` forces `β = 0` (the
argument of ECLIPSE's Lemma 4). So no second candidate passes if the
verifier is sound.

**What refuses the three wrong candidates (Ran; C6).** At every step,
the same three names:

| The wrong candidate differs from the right one by | Refusal | Steps |
| --- | --- | ---: |
| the point of order 2 that pairs trivially with the known images (the kernel of the dual of `φ′`) | `Codomain` | 17,984 of 17,984 |
| either of the other two points of order 2 | `Pairing` | 35,968 of 35,968 |

So the pairing equation holds one bit of the missing image and the
comparison of the two chains' codomains holds the other. No wrong
candidate reached the comparison of images, and none was refused as
`Kernel`. The one change by points of order 2 that the comparison of
images refuses (F.3, verdict 4) adds a different point to each image; a
step's wrong candidate adds multiples of one point to both, so it is
never that one (**Derived**).

**Three requirements at each step.**

- The curve `E₁` must pass as a key under `verify_scalar`: not `A = 0`,
  not singular, and with a basis within the bound. The verifier has no
  model rule for a key, so any model passes; the procedure uses the
  least, so that the last step ends on the derived key's bytes.
- The response curve `E_sig,1` must be in its least model with the sign
  rule, or the verifier refuses it as `Model` or `Sign`.
- If the least model of `E₁` is refused as a key, or `E_sig,1` is in an
  excluded class (`j ∈ {0, 1728}`), the step cannot be tested. The
  procedure then tests nothing at that step, carries every candidate,
  and tests their continuations at the next step. This has probability
  about `10/p` a step and is not expected in a run. If it happens the
  run records it. It did not happen in part 3 (**Ran**), so the mover's
  code for it has never run.

### F.3 Expected verdicts

0. The judge can say yes (C7): each committed signature passes `verify`
   on its message and `verify_scalar` on its `s`, before anything is
   moved.
1. At every one of the `2e` steps, exactly one candidate passes
   `verify_scalar` with the scalar `s`.
2. After the last step, the curve is the derived key of section B, byte
   for byte, and the moved signature passes `verify_scalar` under it
   with the old scalar `s`.
3. `verify` on the derived key, the original message and the moved
   signature refuses. It recomputes the challenge from the derived
   key's bytes and gets another scalar. The refusal is `Composite` when
   the new degree is composite, which is nearly always. When the new
   degree happens to be prime the pairing equation still holds (it is
   `e(P_sig, Q_sig) = e(P, Q)^−1` for any odd scalar), and the refusal
   is from the relation: `Image` at all six runs with a prime degree (**Ran**; C8), the name `VERIFIER_SPEC.md` records for the same situation under a changed salt. The message and the salt
   are the committed signature's, so the two cases are exhibited by
   choosing tweaks, not messages: one tweak in about `e·ln 2` gives a
   prime degree (170, 260 and 345 at the three sets).
4. The control's own controls:
   - a moved signature with one bit of a point changed fails
     `verify_scalar` (`Kernel`: the point is off the curve);
   - the unmoved signature fails `verify_scalar` under the derived key
     (`Pairing`);
   - the unmoved signature with points of order 2 `(T₁, T₂)` added to
     its two points, for the fifteen pairs other than `(O, O)`, is
     refused by `verify` under the master key with the original message
     (A4). Under the derived key `verify` says `Composite` whatever
     was added, which shows nothing about the relation. With the sign
     rule applied again after the addition, each of the six source
     signatures gives eight `Pairing`, six `Codomain` and one `Image`
     (**Ran**). The `Image` is the pair (top of `P_sig`, top of
     `Q_sig`) (**Ran**, `control_negatives`), which multiplies both
     points by `1 + 2^(e−1)`: the kernels of the two chains are
     unchanged and only the comparison of images sees it. That scaling
     is ledger C4 on `dev` ("The `[2^{e−1}+1]` scaling passes every
     earlier check and is refused there"), and rows 7 and 9 of
     `prism-vectors/data/isogeny/s5_model/REPORT.md` there have it and
     nine of the fifteen; part 3 adds the other six. Without the sign
     rule applied again, `Sign` replaces the name wherever the addition
     breaks the rule (4 or 8 of the fifteen);
   - the same fifteen added to the **moved** signature are refused by
     `verify_scalar` under the derived key at the old scalar (C10;
     **Ran**, `control_negatives`, on all 24): eight `Pairing`, six
     `Codomain`, one `Image` at the moved signature's own tops.
     `verify_scalar` is the entry the moved signature passes, so these
     reach the relation under the derived key;
   - the family of 255 (C11). The verifier's long chain has `e − 2`
     steps and its short chain `e − 3`, so their kernels are made of
     multiples by 4 and by 8 of the signature's points. A change of the
     pair `(U, V)` leaves both kernels alone exactly when it is
     `U′ = U + x₁₁·U₄ + x₁₂·V₄`, `V′ = V + x₂₁·U₄ + x₂₂·V₄` with
     `U₄ = [2^(e−2)]U`, `V₄ = [2^(e−2)]V` and a matrix `X` over `Z/4`:
     255 other than zero, of which the fifteen are those with every
     entry even. The pairing of the changed pair is the old one to the
     power `1 + 2^(e−2)·(x₁₁ + x₂₂)`, so `Pairing` refuses exactly when
     `x₁₁ + x₂₂` is not 0 mod 4, 192 of the 255 (**Derived**, by the
     reviewer). **Ran** by the reviewer and repeated by the author
     (`review/control_check.py family`), on the 6 committed signatures
     under `verify` and the 24 moved ones under `verify_scalar`: none of
     7,650 accepted; `Pairing` on those 192, `Image` at `X = 2·1`
     alone, `Codomain` at the other 62, on every signature. The rule
     gives C6: a step's wrong candidate adds multiples of one point of
     order 2 to both images, exactly one such point keeps the pairing,
     and that change is never the scalar `2·1`.
5. The round trip (C13; **Ran** on all 24,
   `round_trip_returns_the_committed_signature`). The moved signature
   is carried back along the dual walk with F.2's step procedure, the
   same judge and all four candidates a step: `e` steps from the
   derived key with kernel `⟨ψ₂(Q₂)⟩`, where `Q₂` generates the kernel of
   hop 1's dual and is carried through hop 2 as a point, then `e` steps with
   kernel `⟨Q₂⟩`.
   - Exactly one candidate passes at each of the `2e` backward steps,
     and the wrong three are refused `Codomain`, `Pairing`, `Pairing`,
     as forward.
   - After the first `e` backward steps the curve is the forward walk's
     `E₁` in its least model (asserted by the mover).
   - The curve at the end is the master key's bytes, and the signature
     there is the committed signature's bytes.
   - At every backward step, not only the last, the key's bytes and the
     accepted signature's bytes are those of the forward walk at that
     curve: `2e` of `2e` on every run. The dual of a chain of steps of
     degree 2 is the chain of the duals in reverse, and the least
     model, the key's pair and the sign rule fix the bytes on each
     curve.

   What the return of the bytes does not show (C14; **Derived**, by
   the reviewer, correcting the review's F5, which said a wrong
   candidate accepted at a step would have ended on other bytes). Take
   a forward step `φ: E → E₁` with the response's step `φ′`, and let
   `τ₁` be the state's map at `E₁`. Let `κ` generate the kernel of the
   dual of `φ` and `κ′ = τ₁(κ)`, which generates the kernel of the dual
   of `φ′`. The four candidates give the one unknown image as `Y + t`,
   `t` zero or of order 2. The pairing refuses two of the wrong three;
   the one it cannot refuse is `Y + κ′`, the candidate refused
   `Codomain` (C6). Had it been kept, the state's map would be
   `τ₁ + λ·κ′`, with `λ` 1 on the half-point and 0 on the known
   subgroup, so 0 on every point of order 2. The step back along the
   dual of `φ` uses the state twice. The response's kernel is the image
   of `κ`, a point of order 2, so it is `κ′` either way. The known
   images at `E` are the images of the state's under the dual of `φ′`,
   which sends `κ′` to zero, so they are the true ones either way. From
   that wrong state the step back forms the same response curve and the
   same four candidates as from the right one.

   So the round trip cannot tell the right candidate of a step from
   that one. The choice between the two is the verifier's `Codomain`
   comparison alone, forward and backward. Keeping either of the other
   two wrong candidates would not return the bytes, but the pairing
   refuses those without the verifier's chains. The round trip is
   therefore no check of the verifier. What it shows is the list above:
   the step procedure along a second chain, the two walks inverse on
   these inputs at every curve, and no second accepted signature at
   any curve both walks pass.

`8e` verifications a run one way without the pairing filter, 1,984 to
4,000 at the three sets, and `2e` requests for a pair; twice that with
the round trip.

### F.4 What would falsify it

- **No candidate passes at some step.** Then either the derivation of
  F.2 is wrong, or the verifier refuses a valid signature under a valid
  key. Both are findings.
- **Two candidates pass at some step.** Then the verifier accepts
  something that is not the isogeny, against
  `docs/ACCEPTANCE_ARGUMENT.md`. That is a finding about the verifier,
  not about rerandomization.
- **The end curve is not the derived key's bytes.** Then section B's
  walk and the stepwise walk disagree.
- **`verify` accepts the moved signature.** Then the key's bytes are
  not binding the challenge.

None of the four happened in part 3 (**Ran**).

If verdict 1 or 2 fails, the claim that a signature moves, on which
E.3's step 2 and the Round 0 note's section 4.2 rest, is not established
for this scheme, and the security statement is revisited before
anything else is built.

### F.5 What the control shows and what it does not

- It shows that the push-forward of a signature along the walk exists
  as bytes the verifier accepts under the derived key at the old
  scalar, on the 24 runs, and that the mover found it knowing only the
  tweak, the signature and the verifier's verdicts. That is the forward
  move of E.3's step 2, exhibited.
- It shows the backward procedure on the signatures it has (verdict 5;
  C13). The backward move of E.3's step 2 pulls a signature under a
  derived key back along the dual walk; that is the same procedure on
  the dual chain, from the derived key to the master key. It was run on
  the 24 moved signatures and returns each to the committed bytes. A
  moved signature is not a forgery: it is the image of a signature the
  signer made, and nothing here has a signature under a derived key
  that did not come from the forward walk. What the round trip adds is
  that the procedure runs along the dual chain with the same
  uniqueness at every step, and that the two walks are inverse on
  these inputs. The round trip is no check of the verifier (C14): the
  return of the bytes cannot tell a step's right candidate from the
  one refused `Codomain`, so the control rests on the verifier's word
  as much as it did before the round trip.
- It is not by itself a step of a proof. A reduction may run the
  verifier, which is public and polynomial, so the `8e` questions are
  no obstacle. What the stepwise method would cost a proof is a
  premise: that at every step the verifier accepts the true candidate
  and no other. That is the verifier's completeness together with
  F.2's uniqueness argument, and so the premise of
  `docs/ACCEPTANCE_ARGUMENT.md`. E.3's step 4 (Robert's Proposition
  6.15) needs no such premise.
- It says nothing about a signer under the derived key. No signature
  here verifies under a derived key with that key's own challenge.
- The verifier is the judge of every step, so every verdict is
  conditional on the verifier being sound and complete on these inputs.
  A wrong candidate that it accepted would have appeared as two passes
  at a step; none did.

## G. Tests for parts 2, 3 and 4

Named vectors and negatives. They replace the Round 0 note's criterion
"a sender holding the key, the tweak and the walk fails to forge", which
no test can show.

**Part 2: the public walk, in Sage and in Rust.**

| Name | What it shows |
| --- | --- |
| `walk_agrees` | Sage and Rust return the same derived key bytes for at least 1,000 tweaks on each of at least 4 keys a set, at all five sets (P3). Keys at `p324` and `p664` are built without a signer, by a walk from a known curve. |
| `walk_vectors` | A committed file of `(set, key, tweak, k₁, d, k₂, A₁, n, D₂, derived key)` from the Sage reference, including every intermediate value of B.3 to B.7, so that a disagreement is located. All three values of `d` appear at every set. The files of part 2 also carry the stream, `x(P)`, `x(R)`, `x(Q)`, `x(K₁)`, `x(Q₂)`, `x(P₂)`, `x(K₂)`, `j(E′)` and the refusal (P5). |
| `stream_layout` | The stream's bytes for fixed inputs, against an independent cSHAKE256; the three fields and their masks at every set, including a stream of all `0xff` bytes. |
| `hop1_covers_once` | At a toy prime `f·2^e − 1` with small `e`, every `(d, k₁)` gives a distinct subgroup and their number is `3·2^(e−1)`. |
| `hop2_never_backtracks` | No hop-2 kernel contains the top of `Q₂`: at a toy prime for every `k₂`, and at the five sets for every walk of `walk_agrees`. Equivalently the composite's kernel is cyclic of order `2^(2e)`. |
| `hop2_covers_once` | At a toy prime, the `2^e` values of `k₂` give `2^e` distinct subgroups. |
| `walk_uniform_toy` | At a toy prime, over all `3·2^(2e−1)` walks from one key, the endpoint counts match the count of cyclic `2^(2e)`-isogenies to each curve. |
| `model_is_pinned` | The intermediate coefficient does not depend on the starting model: hop 1 from each of the key's six models gives the same `A₁` and `x(Q₂)`. An implementation on abscissas that uses B.9 row 2 starts from the four models in which the kernel is not above `(0,0)` (P4); one on full points covers the six. |
| `q_is_above_zero` | On every committed key and every key of the tests, both candidates for `Q`, `P − R` and `P + R`, are above `(0,0)`, and `P` and `R` are not (B.2). It reports on how many keys the walk's `Q` is the verifier's. |
| `second_point` | `P₂` has order `2^e` and a top other than `(0,0)` for every walk; the index `n` is recorded and its distribution reported. |
| `derived_is_a_key` | Every derived key passes `check_public` and `PublicKey::from_bytes`. |
| `refuses_non_least` | For each test key, its five other models are refused as `Model`. |
| `refuses_excluded` | `A = 0` is `Origin`; a coefficient with `A² = 3` and one with `2·A² = 9` are `Model`. |
| `refuses_non_supersingular` | An ordinary curve's coefficient is refused (`Model` or `Basis`), at every set. |
| `refuses_lengths` | A key one byte short or long, and a tweak of 31 and of 33 bytes, are `Length`. |
| `refusal_order` | Two faults at once give the earlier row of B.1. |
| `walk_refusals_by_construction` | `Intermediate`, `SecondPoint` and `Endpoint` cannot be reached from a tweak. They are tested at the step: the class test on `A = 0`, `A² = 3`, `2·A² = 9`; the search with a bound of zero. No key or tweak that reaches them, or the walk's `Basis`, is known, and the test says so. |
| `walk_scale_free` | With both coordinates of every projective point multiplied by a random nonzero factor at every step of an x-only implementation, every byte and every refusal is unchanged (A4). |

**Part 4: the fixed-work walk (W5).** Cargo tests of `rust/`. "Row 8
variable" and "row 8 off" are the two forms of B.9 row 8 that part 4
builds: the exit and then the search, or `A′` without row 11.

| Name | What it shows |
| --- | --- |
| `fixed_work_agrees` | The fixed-work walk with row 8 variable returns the variable-time walk's bytes and refusals on every committed walk of `vectors/p*.tsv`, and on at least 1,000 fresh tweaks for each of the four test keys at each of the five sets. Row 8 off returns the same bytes on every one of them. |
| `fixed_work_edges` | The same at the drawn values: each `d` with `k₁` of 0, 1, all ones and the top bit alone, and `k₂` of 0, 1, all ones and the top bit alone: 48 walks a key. |
| `fixed_fields_agree` | The fixed-work walk's five fields against `prism-field`'s on random values and on 0, 1 and `p − 1`: the encodings, `mul`, `inv`, `sqrt` (a root, up to sign) and the character. |
| `fixed_order_agrees` | The masked comparison against the variable-time order on random pairs, equal pairs, and pairs that differ in one component only. |
| `fixed_flags` | At the step: the class test's mask on `A = 0`, `A² = 3` and `2·A² = 9`; the search with a bound of zero; the verdict is the earliest of several masks set at once. |
| `fixed_counts_constant` | With a counting wrapper in a test build: the counts of `mul`, `square`, `invert`, `sqrt`, the character and `select`, for each row of B.9, are the same for every walk of `fixed_work_agrees` and `fixed_work_edges` at a set, in each form of row 8 except where the variable form's search runs. |

**Ran** (`REPORT.md`, part 4): 4,024 walks a set in
`fixed_work_agrees` and 192 in `fixed_work_edges`, each in both forms
of row 8; the counts are equal on all 4,216 walks a set. No walk of
them refuses, and `fixed_flags` tests the verdict by setting the
masks. `fixed_counts_constant` is behind the feature `fixed-counts`,
in `rust/tests/part4_counts.rs`, so that no other build holds a
counter.

Agreement does not show fixed work, and fixed work does not show
agreement. The structural evidence is the other half: Memcheck with the
secret values marked undefined, and the equality of control-flow traces
on two architectures, on the built binaries (`REPORT.md`, part 4).

**Part 3: the positive control.** The four verdicts of F.3, at `p248`,
`p376` and `p500`, on at least two keys and two tweaks a set, with all
three values of `d` covered: `one_candidate_per_step`,
`moved_signature_satisfies_relation`, `moved_signature_refused_by_hash`
(with a tweak for `Composite` and one for the relation's refusal; C8),
and `control_negatives`. Beside F.3's two, `control_negatives` has
(A4): the unmoved signature with a point of order 2 added to one of its
two points, and with a point of order 2 added to both, is refused; part
3 takes all fifteen pairs, under the master key.

**Ran** (`REPORT.md`, part 3): two keys a set, four tweaks a key (one
for each `d` and one with a prime degree), 24 runs. `vectors/control.tsv`
has the moved signatures and `rust/tests/part3.rs` puts each to the
verifier again without Sage, under these names, with `control_inputs`,
`control_covers_section_g` and `the_judge_can_say_yes`.
`one_candidate_per_step` is the run: the test of that name reads the
committed record of it, `vectors/control_steps.tsv`.
`control_negatives` also adds the fifteen pairs to each moved signature
under the derived key (C10). `review/control_check.py`, the
reviewer's, repeats the derived keys with the third implementation of
the walk and runs the family of 255 (C11).
`round_trip_returns_the_committed_signature` reads the round trip's
columns of `vectors/control.tsv` (verdict 5; C13), and
`one_candidate_per_step` covers the backward steps with the forward
ones.

**Not tests.** Unforgeability against a sender is section E's proof
obligation. The fixed-work walk is part 4 and the floor-device run is
part 5.

## H. Corrections to the Round 0 note

One line each; the reasons are in the sections named. The note is
`docs/DESIGN_NOTE_ROUND0.md` on `dev` at `27f8c2d`; it is not edited
from here. Items 1 to 10 are the ten the brief listed; 11 to 18 were
found while writing.

1. **Survey row 4.** The PDF of 2026/1169 is in `docs/papers/` and has now been read in full, not only its abstract and Sage code (A).
2. **The bits table.** Its column is Proposition 6's condition solved for `λ`; Theorem 1's own formula gives 115, 153, 177, 239 and 321 bits (C).
3. **The stitch's attribution.** The non-backtracking stitch is Algorithm 1 of 2026/1169, not this design's; what is added is the third direction at hop 1, and that is what makes Theorem 1 apply exactly (C).
4. **The intermediate curve's model.** Not pinned in the note; pinned in B.5.
5. **The retry counter.** There is no counter and no `ctr` byte; an endpoint with `j ∈ {0, 1728}` is the refusal `Endpoint` (B.3, B.7, B.8).
6. **The 128-bit selector.** Replaced by `e + 1` bits, so that its bias is below the mixing bound at every set (B.4).
7. **Section 9, second criterion.** "A sender … fails to forge" is not a test; replaced by the named tests of G and the proof obligation of E.3.
8. **"All supported sets".** A round trip needs the secret side, which exists only at `p248`, `p376` and `p500`; the public walk is tested at all five (G).
9. **The stepwise move stated as fact.** "At most ≈ 2,000 verifier evaluations — minutes on a desktop" was derived, not run, when the note said it. Part 3 ran it (F): `8e` verifier evaluations, 1,984 to 4,000, and 4 to 25 minutes a run with the mover in Sage.
10. **(0, 0, 3) where 2026/1169 proves (0, 1, 3).** The target is Definition 7 of 2026/1169, in which the adversary generates the long-term keys (E.1).
11. **Hop 2's three-way comparison and direction bit.** Replaced by Algorithm 1's `P₂ + [k₂]Q₂` in the model of B.5, with no comparison and no bit (B.6).
12. **`check_public` and the two excluded classes.** `from_bytes` refuses only `A = 0`, not `A² = 3` or `2·A² = 9`; `check_public` adds them (B.1, row 5).
13. **The affine-normalized basis.** The key's basis is `VERIFIER_SPEC.md`'s, unnormalized, so ledger O21 is not closed. The walk uses the verifier's second point at neither hop: hop 1 takes the lesser abscissa of `P ± R` (B.2, A1) and hop 2 has its own rule (B.6), so O21 does not reach the walk. Section F still uses the verifier's basis for signatures.
14. **Unlinkability "with no added isogeny assumption".** True of a uniform walk; this walk is a hash of a 32-byte tweak, so the claim is in the random-oracle model and capped by the tweak's entropy (C).
15. **The sampler bound's place.** It is needed for unlinkability under a signing oracle as well as for unforgeability (E.2).
16. **Three translations.** The secret walk needs two; ECLIPSE's third is in `VerKey` (D.2).
17. **The cost table.** It omits the search for the second point, the least model at the endpoint and the basis test on the derived key (B.10).
18. **Robert's Proposition 6.15.** The note does not cite it; 2026/1169 does, and it is now read (E.3).
