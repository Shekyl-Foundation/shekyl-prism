# Notebook

Entries before 2026-11-13 are a backfill, written on 2026-11-13 from the commit history, the pull requests, the review documents and the recorded rulings. Where the backfill could not establish a detail it says "not recorded". Entries from 2026-11-13 on are written with the work.

"Reviewer" is the AI design partner, "agent" is whichever AI coding agent was working in the repository at the time (more than one tool was used; see `CONTRIBUTIONS.md`), and Rick is the lead architect. Dates are the local commit dates of the development machine (UTC−5). Commits are on `dev` unless a branch is named.

---

### 2026-11-07 — Repository started; the carried index
Question: How does a verifier of the §5 (strongly unforgeable) variant find the challenge degree without repeating the signer's hash-to-prime search?
Done: initial tree `8641732`; `44ec65b` carries a 16-bit index `j` and tests one degree.
Result: Ruled by Rick: the signature carries `j`; the verifier derives one scalar and tests one `q_j`. Reason: constant verifier cost.
Who: Rick ruled / agent implemented / reviewer reviewed (PR #1; `0ebbb56` resolves the five review findings).
Corrections: 2026-11-12, the index was replaced by a salt (see that entry).

### 2026-11-08 — PR #1 and #2: verifier skeleton and chain port
Question: Can Algorithm 3 be built from the C reference's theta code?
Done: PR #1 (`d370f79`) dropped basis hints (the public key is the Montgomery coefficient alone) and refuses the starting curve `A = 0`. PR #2 (`f49b08d`) ported the (2,2) step, splitting and the gluing chain. PR #3 (`690ad8e`) added CI.
Result: Ran: chain known-answer tests against the C tree. The accept decision was not yet sound.
Process note: commit `8f1f8bb`, pushed to `dev` on 11-07 before PR #1 was opened, carries a Cursor co-author trailer. It is the only commit on `dev` that does; no commit of PR #1 carries one. The CI hygiene job checks for such trailers since.
Rulings (Rick, 11-08): the Raspberry Pi 4 floor-device run is manual and its result is committed with the SHA; PRISM is not near shekyl-core; the basis search is bounded at `2λ` Legendre symbols.
Who: agent implemented / reviewer reviewed.

### 2026-11-09 — The identification problem; `e′ = e − 2`
Question: Algorithm 3 reaches the midpoint surface twice, in two theta structures. How are they identified?
Expected: derivable from the rational `2^e`-torsion.
Result: Derived, from the literature (Dartois 2024/1180 Rem. 18 and App. C.2; SQIsignHD App. C.2): it cannot be done when the chain length equals the torsion exponent, because the last two steps need square roots with free signs. The paper does not address it. `955b723`, `c5ade08`.
Conclusion: Ruled by Rick: the two extra bits come from the chain, not the field. `e′ = e − 2` (246/374/498), `q = 2^{2e′−1} − s²`; the paper's primes are kept (`3af52c7`, PR #4). A larger prime would have cost a limb at levels I and III. The verifier returns `Unidentified` and never accepts until identification is built.
Also: PR #6 (`d17b520`) recorded one §5 signature per level from the C tree's functions. The operation-count metric was approved as a metric, not a gate.
Who: reviewer proposed / Rick ruled / agent implemented.
Corrections: 2026-11-10, the PR #6 vectors were found to have points of the wrong order and a wrong basis export (below).

### 2026-11-09 — Email to the PRISM authors
Done: Rick wrote to three of the authors asking whether a `2^e`-only identification exists and whether §5 intended a larger prime, with three smaller points.
Result: no reply as of 2026-11-13.

### 2026-11-10 — Small-extension torsion recheck; dual-structure plan
Question: Does the new `q` window at `e′` reopen the Nakagawa–Onuki small-extension attack?
Result: Ran (PR #9, `553c881`): cleared. `√q` alone exceeds `2^λ`; orders of `−p` mod `q` all above `2^24` over 3,000 samples.
Done: PR #10 (`4903adf`) wrote the dual-structure conditions into the spec before any code.
Who: agent / reviewer reviewed.

### 2026-11-10 — The signature had lost two bits of torsion
Question: Does the planned dual-structure construction have the inputs the published code (Theta_dim4 `KaniEndoHalf`) expects?
Result: Ran (reading `export_s5_vectors.c`): the exporter doubled the image basis twice, so signature points had order `2^{e′}`. The published construction consumes the image at order `2^{len+2}`. Algorithm 2 as printed emits order-`2^e` points; the loss came from substituting `e′` for `e` everywhere.
Conclusion: Ruled by Rick: keep the full-order points, chain stays at `e′`. "Be robust rather than edge running."
Who: reviewer found / Rick ruled.

### 2026-11-10 — Step 2 brief; three reviewer errors recorded
Done: one consolidated brief for the accept path, with each claim marked Ran, Derived or Open.
Reviewer errors, found later:
- Claimed the canonical second basis point is the one with `x(Q) = −x(P) − A`. That point is `P − Q`. A probe "ran the whole chain" with it, which was read as confirmation. A completed chain proves only that the kernel is isotropic.
- Told the agent to validate vectors by the Weil pairing identity. A pairing pins the determinant and nothing more (next entry).
- Reported a level V "sign mismatch" as a separate defect. It was the same export fault.

### 2026-11-10 — The model refutes, then confirms, the construction
Question: Do the two half-chains meet (`C1.zero() == C2.hadamard().zero()`) on real §5 signatures?
Expected: yes.
Result, first run: Ran, refuted at level I (`fe016d0`).
Diagnosis (agent): three layers. (1) The model re-completed `M1`; in the reference, `M1` is glued from the complement of `M1_0` and `−Φ̂` of the complement of `M2`, and its symplecticity is a check. (2) After the fix the refutation survived, while Dartois's dimension-4 code and 72 small dimension-2 instances passed. (3) An instrumented exporter showed the signing pipeline correct and the verification-key export wrong: it emitted `(−P, Q − P)`, a determinant −1 shear that every pairing check accepts and the chains reject.
Result, after `177eae5` and `8351588`: Ran, confirmed at level I on two keys; `91a03a6` confirms levels III and V.
Conclusion: the dual-structure construction works on real §5 signatures at all three levels. Pairing-level validation of vectors is insufficient.
Who: agent diagnosed and fixed / reviewer read the diffs.
Corrections: 2026-11-13, raised in review of PR #17. The identity `e(R₁, R₂) = e(P₁, P₂)^q` holds for determinant +1 images of the preimage pair only; a determinant −1 image inverts the pairing, and the verifier's tests refuse a swap of the two points at the pairing check. The limit of a pairing check stands on the determinant +1 cases of model negative row 14. Open: this entry, the model `REPORT.md` and `177eae5` describe the faulty export as a determinant −1 shear that the pairing checks accepted. Both cannot hold for the identity as now checked; which of the two descriptions is wrong (the determinant, given the free lift sign, or what the model's checks of that date compared) is not established.

### 2026-11-11 — Negatives, basis rule, pairing check
Done and Ran:
- Negative table at three levels (`91a03a6`, corrected in `fa0673b` after the reviewer found the model normalized the sign of `P` and `Q` independently).
- `(P, −Q)` runs both chains to completion and is refused only at the codomain comparison. A non-isotropic input does not stop a chain. An explicit Weil pairing check was added before the chains (`ed62e26`), giving up the pairing-free verifier.
- Basis rule: over 101 keys per level the C `Q` is always the difference of the cofactor-cleared points; the other variant matches about half the time (`c357adf`).
- With the canonical-model check off, other Montgomery models of `E_sig` are accepted. That check is what prevents a second valid encoding.
- Order-4 and order-2 translates of the signature points: none accepted.
Reviewer errors: claimed some order-4 translates reach the image check; with joint normalization and the pairing check none do (the `[2^{e−1}+1]` scaling is the case that does). Gave the collision bound as `2^{122.5}`; the challenge is odd, so it is `2^{122}` before the primality filter.

### 2026-11-11 — Fault in the pinned C reference
Question: Why does key generation abort on 24 of 24 seeds at level III?
Result: Ran (agent, backtrace): `ibz_cornacchia_prime` is handed a negative cofactor by `quat_qlapoti`; its loop test stays true for a zero remainder and the next iteration divides by zero. The primality test upstream looks at the absolute value. At level V key generation aborts on 14 of 24 seeds and signing on a further 8, so 22 of 24 give no signature; at level I the counts are 2 and 5 of 24. Every abort is the same division by zero (model `REPORT.md`, "Exporter aborts").
Done: `887ea47` rejects a non-positive cofactor in the exporter build only; the pin is untouched.
Open: report upstream. The level III accept vectors generated before the patch are the seeds on which key generation happened to return.
Who: agent found / reviewer read the routine.

### 2026-11-11 — Closed-form symplectic matrices
Question: The Rust completion of `M1`, `M2` by a linear solver gave a different valid representative from PARI's, so the model's null points could not check the Rust chains. Which representative should the verifier use?
Result: Derived: because `q ≡ −s² (mod 2^e)`, both matrices are explicit in `s` and `t = s⁻¹`. No solver is needed. The reviewer reports a check over 6,000 random odd `s` across three levels; its output is not in the tree, a commit message or a pull request, so under rule 5 it is not Ran. Ran, in the tree: with the closed form, chain verdicts match the library completion on the 73 honest signatures then committed and on every negative row, and the theta base change matches the committed matrix files (`bf20794`).
Done: `bf20794`; the solver was deleted.
Who: reviewer proposed / agent implemented.

### 2026-11-12 — First accepted signatures; Raspberry Pi 4
Result: Ran (`49691c4`, PR #13 `d018757`): `verify` returns `Ok(())` on every committed honest signature at all three levels, and each negative refuses as recorded. Per-step theta null points match Sage on the six original vectors.
Result: Ran (`60115a1`, manual run on the Pi 4): about 167, 449 and 1023 ms per verification at levels I, III, V, unoptimized. Record in `docs/benchmarks/`.
Process note: the last commits of PR #13 were merged before the reviewer had read them; they were read on 2026-11-12 and matched the design.

### 2026-11-12 — Security argument for the unsalted protocol (PR #14)
Done: `SECURITY_ARGUMENT.md` with obligations A1 (polarized map), A2 (primality), A3 (encoding uniqueness) and a conditional decomposition. `e6f90bc`.
Result: Ran (reviewer, then agent; 1,500 first-prime searches per level in the committed measurement): prime density 1.089%, 0.719% and 0.526% at levels I, III, V, giving a collision-replay cost near `2^125`, `2^190`, `2^252` hash queries, below every row's nominal level. The paper concedes about `2^127` for its own level I parameters.

### 2026-11-12 — The salt
Question: Should the public index be replaced by a salt?
Expected (reviewer): yes, for three reasons: collision replay, the index revealing skipped candidates, and messages that can never be signed.
Conclusion: Ruled by Rick: yes, and publish the comparison with and without. Hedged derivation (seed, message, caller randomness) adopted after Rick asked whether the listed weaknesses came from deriving the salt.
Reviewer error: called the salt a fourth departure from the paper. The paper states that its salt proof applies to a salted version of the §5 variant.

### 2026-11-13 — Comparison results (PR #15, branch `protocol/salt`)
Done: merged as `6b93ecb` (branch head `cb9f6ec`, archived at tag `archive/protocol/salt-2026-11-13`). The E1, E3, E5 and single-key E6 records were taken at `9d2aef5`, the twelve-key E6 records at `e5635d0`; each record's `.provenance` names its commit and command.
Result: Ran. Records under `docs/comparison/`; `scripts/analyze_comparison.py` regenerates every table.
- Collision replay at reduced challenge width, real signer and verifier: 100 of 100 accepted unsalted, 0 of 100 under the salt; fitted cost slopes 0.489 and 0.962 against predicted 0.5 and 1.0.
- Index leak: not observed. All 113 archived signatures sit at the first prime index.
- Unsignable message: not found in 26,000 messages on one key (20,000, 4,000 and 2,000 at levels I, III, V), nor in 24,000 over twelve further keys at level I.
- Verification time unchanged within noise.
Conclusion: the case for the salt rests on collision replay. Two of the reviewer's three reasons were structural possibilities this backend never exercised.
Rulings (Rick, 11-13): AI participation is disclosed in full; the paper waits for a fully viable signature system and a usable repository.
Who: reviewer wrote the brief and reviewed at `07ec463` / coding agents implemented and ran (Codex CLI to `9972661`, which includes the implementation checkpoint `6caebb6`; Claude Code for the drivers, experiments, records, report and review fixes, the branch's commits from `b98925f` to `3770c82`) / Rick ruled, added `bf163f3` and `cb9f6ec`, and merged.

### 2026-11-13 — Lab notes started; the backfill checked against the tree
Question: Do the hashes, counts and figures of the backfilled notebook, ledger and contributions record match the repository?
Expected: mostly; the backfill was written from memory of the history by the reviewer, which has no access to run anything.
Done: at `dev` `6b93ecb`. Every cited hash resolved with `git cat-file` and its subject and pull request compared with the entry citing it; every count and figure searched for in the tree, the commit messages and the pull-request descriptions.
Result: Ran. All 25 cited hashes exist on `dev`. Six statements were wrong or unsupported and are corrected in place, because this is the pull request that first commits them (rule 3 applies from here on):
- `8f1f8bb` was cited as a review. It is the second commit of the repository, and the review of the carried index is PR #1.
- The AI attribution trailer was placed on PR #1. It is on `8f1f8bb`, pushed before PR #1 existed.
- Level V "aborts on 22 of 24" was given as a key-generation count. Key generation aborts on 14 of 24; 22 of 24 is key generation and signing together.
- The 6,000-sample check of the closed-form matrices was marked Ran. No output of it is committed. The claim is Derived, with the committed evidence named.
- The coding agent was described as Claude Code throughout. The machine's records show three tools (`CONTRIBUTIONS.md`).
- "Prime density near 1%" for the PR #14 measurement is replaced by the measured figures.
Two more were raised by the automated review of this pull request and are corrected the same way: ledger C6 said the pairing identity holds for determinant ±1 images (it holds for +1; see the correction under the 2026-11-10 entry), and ledger C11 said signatures came "at the first candidate" where the records show the first candidate of prime degree.
Not checkable from the repository, left as written: the rulings and their dates, the reviewer's own errors, the email to the authors, and the paper's level I figure of about `2^127` (the PDF's parameter table shows 127 at level I; the sentence was not traced further).
Open: `SECURITY_REVIEW.md` still says no notification to the paper's authors has been sent, against the 2026-11-09 entry above.
Conclusion: from this entry on, every pull request adds its own entry here and updates the ledger rows it touches, in the same pull request.
Who: Rick asked for the check / coding agent (Claude Code) ran it and made the corrections / not yet reviewed.

### 2026-11-13 — Verifier performance (PR `perf/verifier-ops`): the instrument first
Question: Where does a verification spend its field operations, and how much of that can be removed without changing what is accepted or refused?
Expected (reviewer, Derived, in the brief): removing the per-step inversions and the duplicate scalar multiplications cuts level I by 30 to 45% in instructions, and squaring adds to that. The reviewer's callgrind run at `6b93ecb` (its Ran, on another toolchain, not reproduced here) puts 25% of level I in extension-field inversion and 29% in Jacobian scalar multiplication, and estimates about 1,960 inversions in the chains and 1,980 in the pairings.
Expected (coding agent, before counting): inversions near 4,000 at level I if that estimate is right; the challenge stage near zero, since neither the hash nor Baillie–PSW uses the field; no refusal dearer than acceptance, since every refusal stops early.
Done (`c9df786`; command `sh scripts/op_counts.sh`): an operation counter in `prism-field` (feature `op-count`, enabled by no manifest), ten stage marks in the verifier, one generator for the negatives shared by the acceptance tests and the reporter, and `scripts/op_counts.sh`, which writes `docs/benchmarks/op-counts.txt` and `negative-verdicts.tsv`. No optimization in this commit. The stage marks moved no computation: the two chain kernels are still built directly before their chains.
Result: Ran. Level I primary vector: 345,200 extension-field multiplications and 4,019 inversions, of which 1,988 are in the pairing stage and 2,012 in the two chains. Levels III and V: 530,434 and 6,072; 722,924 and 8,056. The challenge stage counts zero. The dearest refusal of every primary vector is `Image`, at about 90% of the accepted cost. 2,712 negatives over the six primary vectors give eleven of the twelve refusals; `Basis` has no vector.
Squaring. Expected (reviewer, Derived): `fp2`'s extension-field square costs two base multiplications against three, at 79 sites of the form `x.mul(x)`; its note that base-field squaring loses at 23 limbs or more does not apply at 4 to 8 limbs. Expected (coding agent): squaring faster at every level on x86; the verdict of every negative unchanged.
Done (`1334dc2`): `Field::square`, 79 sites converted, and products the Jacobian doubling and addition computed two or three times computed once. An equality test over the named elements and 100,000 stream elements per level and field, and a fuzz target for the same comparison.
Result: Ran. Level I: 184,098 multiplications and 135,822 squarings where there were 345,200 multiplications; the 25,280 that vanished are the repeated products. All 2,712 verdicts are unchanged. On the development machine a squaring takes 30.6 / 55.4 / 99.5 ns against 43.2 / 86.1 / 152.7 for a multiplication, so squaring is kept at every level. The arm64 measurement is the Pi run.
Tried and dropped: `use_sum_of_products = true`. Faster at level I (38.2 ns a multiplication) and slower at III and V (97.2 and 164.4), so not adopted. Record: `docs/benchmarks/sum_of_products_x86_64_2026-11-13.txt`.
Error (coding agent), found before any commit: the first conversion was a text substitution whose pattern also matched `x.mul(x)` inside `point.x.mul(x)`, turning six products of two different values into squares. The compiler showed it as four unused parameters in `theta::scale_with`. The substitution was undone and redone with a pattern that cannot start inside a longer receiver, which converts exactly 79 sites, and the verdict table and all 113 honest vectors were rerun. A count of operations would not have caught this: it turns a multiplication into a squaring either way.
Error (coding agent), found by CI on the first push: the new `op-counts` job was added to the workflow but not to the list `aggregate.py` holds the workflow to, so `hygiene` failed. Fixed in `e22ea4e`.
The pairing. Expected (reviewer, Derived): the affine Miller loop inverts twice a step, about 1,980 inversions at level I; carrying the Miller value as a fraction and the running point in Jacobian coordinates leaves a constant number. The risk named in the brief is the refusals: a zero factor carried to the end looks like one late failure or like a value. Expected (coding agent): the same field element, since the fraction is the same product; the same refusals if each factor is tested where it arises.
Done (`c9ff6ba`): `pairing::miller` keeps `T` in Jacobian coordinates, returns numerator and denominator, and tests the tangent value and the vertical value for zero at each step; `weil` inverts three times whatever the order. The affine loop is kept as `pairing::oracle`, compiled for the crate's tests and for the fuzz crate only.
Result: Ran. Level I inversions 4,019 to 2,033 (pairing stage 1,988 to 8), for 10,896 more multiplications and squarings. All 2,712 verdicts unchanged; the pinned Sage pairing values pass unchanged. Against the affine loop: the same value on 1,000 full-order pairs per level and the same value or refusal on 250 unconstrained pairs per level (`a_thousand_random_pairs_per_level_agree`, release, 42 s); the same on 50 adversarial pairs per vector (equal, negated and dependent points, each point doubled down to order two and to infinity, 2-torsion translates, off-curve points, the point at infinity), each also at one doubling too few and one too many. Fuzzing: `field_square` 3,974,415 executions in 601 s with no failure; `weil_matches_affine` 10,484 executions in 601 s with no failure, each execution four scalar multiplications and both pairings under the address sanitizer.
Refusals, how they were kept: the affine loop refuses on a zero tangent value, a zero vertical value, the running point reaching order two before the last step, and not reaching it at the last step. With `Z ≠ 0`, which holds from the on-curve check on and is preserved by a doubling with `Y ≠ 0`, each of those is the vanishing of one numerator the new loop already computes (`2Y(yZ³ − Y) − M(xZ² − X)`, `xZ₃² − X₃`, `Y`), so each is tested at its own step and nothing is inferred from the final fraction. The final inversion cannot fail: its argument is a product of factors already found nonzero.
The chains. Expected (reviewer, Derived): `invert_coords` inverts four coordinates at every chain step, about 1,960 inversions at level I; Montgomery's trick gives the same four elements for one inversion, and a whole chain's inversions may be batched if every outcome is unchanged. The risk named: a zero theta coordinate must still refuse. Expected (coding agent): about one inversion per chain plus the gluing's constant; the verdict table unchanged.
Done (`1705c98`): `invert_all` (one inversion for any number of elements, with an explicit zero test on each element) and one call per chain for the inverse coordinates of every null point, after the steps. The gluing's own four use the same routine. The cofactor form of the brief was not used, so the inverses are the same field elements and nothing downstream changed. The 4 × 4 `inverse` and the gluing's other inversions are left: 26 a chain, independent of its length.
Result: Ran. Level I inversions 2,033 to 73 (78 at III and V), for 5,892 more multiplications. All 2,712 verdicts unchanged. Tests: the shared inversion equals each element's own inverse at six lengths; a zero in every position of three lengths is refused; a zero in each coordinate of each of three theta points is refused.
Refusals, how they were kept: a zero coordinate of the null point at step `i` used to stop the constructor at step `i`; it now stops it after the last step. Every failure inside `DualChain::new` is the same `None`, which the caller turns into `Kernel`, and no other check runs between the two places, so no refusal moved past another. The chain's remaining steps run on a null point with a zero coordinate before the refusal; they are total functions and their results are discarded. The cost of such a refusal is therefore that of the whole chain, which is still below acceptance.
Scalar multiplications. Expected (reviewer, Derived): one verification runs 27 full-width ladders; `[s]P_sig` and `[s]Q_sig` are computed twice, two `dbl_iter(…, e − 2)` twice, many coefficients of `M1` and `M2` are 0 or ±1, and pairs of ladders could share doublings. Expected (coding agent): the sixteen kernel ladders run on four base points, so one table of doublings per base point serves all of them and the two image ladders as well; doublings fall from about 27e to about 7e, near 18% of level I's products.
Done (`aa6048b`): the key's basis is lifted and the signature points scaled once, in the pairing check, and handed to the chains. A table `[2^k]X` per kernel basis point; every ladder on that point becomes additions from the table in the order the old ladder made them. The two `dbl_iter(…, e − 2)` are table entries. `[s]` of the image points on the response's curve is the scaled pair already computed, and `[s]` of each difference is the difference of the two. A coefficient equal to `2^e − 1` is taken as a negation.
Result: Ran. Level I: 231,787 products where there were 336,708 (137,836 multiplications and 93,951 squarings), 31% fewer, more than expected because the image ladders on the response's curve disappeared entirely. Inversions 71, square roots 6. All 2,712 verdicts unchanged. Before the `−1` case the new kernel had the same coordinates as the old on all 113 vectors and 36 random sets; with it, the same points.
Measured before deciding the `−1` case: of the 16 coefficients of a verification's two kernels, over all 113 vectors, 8 are zero, 1 is one, 2 are `−1` and 5 are neither. A zero costs nothing from a table and a one costs one addition. The two `−1` cost `e` additions each, 4.7% of level I, so they were worth a case of their own. They are recognized by value, `2^e − 1` exactly.
Refusals, how they were kept: the refusal order is unchanged because no check moved. The lift and the scaling happen where the pairing check already did them; a basis that does not lift is still `Pairing`; no chain work runs before the pairing has passed. Taking `2^e − 1` as `−1` needs each basis point to have order dividing `2^e`; the order checks that precede the pairing establish that for the key's basis and the signature points, and the other two basis points are multiples of those. No refusal costs more than acceptance: the dearest is `Image` at 97%.
Candidates seen and not built: the order and span checks (the `torsion` stage, 18,000 products at level I) repeat doublings that the tables later make again in another coordinate system; the 26 inversions of each gluing could share one; the scaling of the two signature points and the multiplication by `q⁻¹` are three ladders that a window method would shorten; the Miller loop and the table doubling of the same point walk the same doublings twice.
Overall. Result: Ran. One accepted level I signature costs 137,836 multiplications, 93,951 squarings and 71 inversions where it cost 345,200 multiplications and 4,019 inversions. On the development machine, five alternating runs in one session at load near 4: 24.1 to 11.5 ms at level I, 68.4 to 32.5 at III, 156.4 to 73.9 at V (`docs/benchmarks/verifier_ops_x86_64_2026-11-13.txt`). The reviewer's estimate was 30 to 45% of instructions from the inversions and duplicate ladders, with squaring on top; the measured fall in time is 52 to 53%.
Against the brief's acceptance list: all 113 honest vectors accept in debug and release (the brief said 67; the tree has 113); every one of the 2,712 negatives has the verdict it had before the first optimization, held by `negative-verdicts.tsv` in CI on x86_64 and aarch64; the Sage-pinned pairing values and null points pass unchanged; the full Sage differential at `04f267e` (`sh scripts/sage/run_container.sh`, pinned image) gives Sage and Rust identical on 485 signatures and mutations across 113 vectors, as at `2c2534f` before this work (`docs/benchmarks/sage_differential_04f267e/`); the count records were regenerated in every commit; no refusal costs more than acceptance at any commit; no new dependency, no `unsafe`, `fp2` at `=0.6.0`. Fuzz corpus: the nightly's cached corpus could not be fetched (it is an Actions cache, not an artifact, and the nightly has not completed on `dev` since 2026-11-11), so one was grown here: seven minutes per `verify_level_*` target from the 113 seeded signatures (148,045, 43,783 and 42,684 executions; 131, 99 and 112 files). `examples/corpus_verdicts`, built at `c9df786` and at `04f267e`, prints the same verdict for every one of the 342 files, read both ways the targets read them. The split-input verdicts cover `Ok` and eight refusals (`Length`, `Canonical`, `Origin`, `Sign`, `Model`, `Composite`, `Kernel`, `Image`). The corpus itself is not committed.
Error (coding agent), found by an independent review of the finished branch: `BENCHMARKING.md` said no base-field call is made directly at any stage. The basis search calls the base field's residuosity test, 0 to 32 times a verification; the displays the claim was read from had the base columns cut off. Corrected. The same review found that the comparison "no refusal dearer than acceptance" had only been made against each negative's own vector, at a 3% margin; per level, the dearest negative is still below the cheapest honest vector (226,185 against 230,605 products at level I), and that is what the document now states.
Error (process), not of the code: the first Sage run at `04f267e` ended when a Sage child process took a segmentation fault in `Theta_dim2.to_squared_theta` on `s5_lvl5.txt`, at the moment the script's two-minute traceback dump fired, with the machine at load 26. It had made 186 comparisons, all matching. It was not counted as evidence. The rerun at the same commit completed and passed that vector; the crash was not investigated further, and its log is kept with the record.
Process note: the fuzz and timing runs of this entry were made on the shared development machine before a claim for it was recorded; the Sage and corpus runs were made under one.
Pi 4 (2026-11-14). Expected: about the x86_64 fall, 52%. Result: Ran. `scripts/bench_floor.sh` at `c9df786` and at `8f72373` on a Raspberry Pi 4 Model B Rev 1.4, three alternating runs in one session: 167.3 to 89.1 ms at level I, 447.4 to 231.7 at III, 1016.3 to 520.8 at V, a fall of 46.7, 48.2 and 48.8% (`docs/benchmarks/verifier_ops_pi4_2026-11-14.txt`). A resident node used about 1.9 of the four cores throughout and was not stopped, so this is under recorded load, as the 2026-11-12 record was; the run medians of one tree agree to 0.2%. At the head a multiplication takes 348.6 / 628.0 / 1,097.0 ns, an estimated 627 / 1,130 / 1,975 cycles at an assumed 1.8 GHz (the bench's aarch64 counter is a 54 MHz timer, so no cycle count was measured; 1.8 GHz is the clock read before and after each run). A squaring is 64% of a multiplication at every level, so squaring wins on the Pi as on x86_64. An inversion is 18 to 19 multiplications there against 31 to 40 on x86_64: the removed inversions were worth less on the Pi, which accounts for the fall being smaller than expected. The counted multiplications, squarings and inversions at these prices are 78% of the level I time. The brief gave this run to Rick; the coding agent ran it under an estate claim after Rick asked why it had not.
Pi 4, idle device (2026-11-14, on Rick's go). Expected: somewhat faster than under load. Result: Ran, and it is not. With the resident node stopped for the timed runs, the same two builds, three alternating runs: 166.8 to 89.3 ms at level I, 447.7 to 232.3 at III, 1018.0 to 522.5 at V (`docs/benchmarks/verifier_ops_pi4_idle_2026-11-14.txt`). Every figure is within 0.5% of the loaded run's. A node using two of the four cores does not slow one single-threaded verification on this device, so the 2026-11-12 record under load stands as a single-thread figure too. Neither record measures four verifications at once. The node was stopped for six minutes and started again by the runner.
Reviewer's requests at `a561d13` (2026-11-14), before the PR leaves draft. (1) An isolation check for the `oracle` feature. Done: `scripts/ci/check_oracle_isolation.py` requires that `prism-isogeny` declares it off by default, that `fuzz/Cargo.toml` alone asks for it, and that the default feature graph of `prism-verify` lacks it; `--selftest` plants four breaches in copies of the manifests and requires the graph reader to see the feature when requested; CI runs both in the lint job. Shown red once on the real tree with the feature planted in `prism-verify/Cargo.toml`. (2) Peak heap per verification. Expected (reviewer): the doubling tables, held per verifying thread. Result: Ran, and the tables are the smallest part. `sh scripts/peak_heap.sh` (Massif on the new `verify_once` example, x86_64): 1,107,210 / 2,995,710 / 4,441,774 bytes at levels I / III / V, of which the chains' point vectors are 60 to 66%, the batched inversions' vectors 19 to 23% and the four tables 14 to 17%; 797,706 / 2,383,998 / 3,175,598 bytes at `c9df786`, so this work raised the peak by 39, 26 and 40% (`docs/benchmarks/peak_heap_x86_64_2026-11-14.txt`). The shares are by allocating function; part of the inversions' vectors replaced memory the chains held before (131,072 bytes at level I), so the net addition there is 119,040 bytes beside the tables. All of it is owned by values local to one call (read from the code; the only `static` outside the counter feature is the pinned-vector table, which `verify` does not call), so four verifications at once hold four times it, about 4.4 / 12.0 / 17.8 MB: derived, not measured, and not measured on the Pi. (3) The cycle figures are labelled in the table itself as estimates at an assumed 1.8 GHz, and the records' field is renamed to say so.
Seen while measuring memory, not built: all four tables are held to the end of the build, though only the two of the key's basis are used after the second chain's kernel (the other two could be released before that chain); the chains' vectors grow by doubling, so they may hold more capacity than they fill (how much was not measured). Whether the first chain's vectors must all be kept while the second is built was not examined.
Automated review of the PR (Copilot, 2026-11-14), three findings, all on the instrument and none on the verifier. (1) The bench timed each field operation through a `&dyn Fn`, an indirect call in every iteration of the figure it reports. Expected (the review): a significant skew, most on multiplication and squaring. Result: Ran, three alternating runs of the bench before and after on the Pi 4 (`docs/benchmarks/field_ops_pi4_2026-11-14.txt`): a multiplication reads 344.2 / 620.1 / 1,089.7 ns where it read 348.6 / 627.6 / 1,097.9, lower by 1.3, 1.2 and 0.7%; squarings and inversions are unchanged to 0.3%. The finding was right in kind and small in size. The loop is now generic, one per operation. The Pi table in `BENCHMARKING.md` and ledger C10 carry the new figures; the per-operation lines in the earlier records, and the x86_64 per-operation figures, were taken with the old loop and were not retaken (the development machine was at load 45). (2) The counter table was one `Cell` of all sixteen slots, so every tally copied 1,280 bytes out and back. Now a `Cell` per counter. The review proposed `UnsafeCell` or `RefCell`; the workspace forbids `unsafe`, and a cell per counter needs neither. The regenerated count records differ in the source digest alone, which is the check that the new table counts as the old did. (3) `enter`'s refusal message stated the rule instead of the breach; it now names the slot and the bound, and two tests were added (the last slot counts apart from its neighbour; a slot at the bound is refused), since none covered either.
Open: verification on all four Pi cores at once, in time and in memory.
Who: reviewer wrote the brief / coding agent (Claude Code) implemented and ran / not yet reviewed.

### 2026-11-14 — Field sizes after ePrint 2026/1486; prior art; a search that fails must say so (PR `fix/theta-base-and-records`)
Question (from outside): an external review of the project asked why the field sizes are what they are. Are the three primes still the sizes anyone would choose?
What had not been done. The primes came from the pinned C reference and ePrint 2026/443. The reviewer (Claude, the design partner) had not searched for cryptanalysis newer than the PRISM paper, and had recorded "nobody else has done this" (ledger C12) as unverified without running the search that would verify it. The coding agents had not searched either. Reviewer error, and the agents' as well.
What the search then found (reviewer, 2026-11-14, from abstracts and search excerpts; Rick then added the papers to `docs/papers/` in PR #19, and the coding agent read them there on the same day):
- Wesolowski, ePrint 2026/1486: under a heuristic, the supersingular endomorphism ring and isogeny problems in time and memory `p^(1/3+o(1))`, against about `p^(1/2)` before. Read by the coding agent: abstract, §1, §4.1. The paper names PRISM among the schemes affected and experiments on `5·2^248 − 1`, the first row here.
- The SQIsign specification of 2026-09-01, version 3.0: primes moved to `3·2^324 − 1`, `27·2^500 − 1`, `17·2^664 − 1`, on a time–memory model `t²·w = Õ(p)` of the attack. Read: the passage on the attack, §5.2, and the appendix that lists other primes. Of the three rows here, `27·2^500 − 1` is among its three selected primes and the other two are not. No level is attached to a row here on that account.
- Mamah, ePrint 2026/1821: a cost analysis of the attack and its time–memory tradeoffs. Its abstract says the algorithm is expected to improve on the state of the art, over the memory ranges it considers practical, only at NIST level I, and that with high parallelization the van Oorschot–Wiener variant can recover the advantage at higher levels. Read: the abstract only. The reviewer's first summary, that the attack does not beat the earlier low-memory algorithm over practical memory, is too strong for level I; the documents state the abstract's version.
- Ray, ePrint 2026/2312 (ECLIPSE): an implementation of the §5 variant with the salt, in Rust with a SageMath model, on the round-3 primes, 206 / 300 / 388-byte signatures, a single chain and a pull-back; it says no implementation existed before it, lists the three PRISM code bases it read on 2026-09-22, and leaves a formal strong-unforgeability argument to future work. Its code is cited as `eclipse-rs`. Read by the coding agent in a privately held copy dated 2026-10-08: abstract, contributions, the "What we did not find" paragraph, the parameter paragraph. Not read in full.
- Found by the coding agent while writing this entry: this repository already cited ePrint 2026/2312. The verifier specification archived on 2026-11-12 took its re-randomization questions from it, and `SECURITY_REVIEW.md` item 7 names ECLIPSE. The citation is in the repository's first commit (`8641732`, 2026-11-07). Ledger C12, written on 2026-11-13, still said that no implementation of the §5 variant had been published. Nobody connected the two.
Derived: the attack applies to PRISM key recovery, since the secret key is knowledge of the endomorphism ring of the public curve. Nothing about the salt, the challenge or the verifier enters.
Recorded: `SECURITY_ARGUMENT.md` §9 and its review table; a section and item 9 in `SECURITY_REVIEW.md`; one sentence in the top-level `README.md`; ledger C12 withdrawn as a claim, O9 restated, O12 (parameter sets) and O13 (prior art) added; publication bar 7 reworded. No security level is stated for any row.
Not decided: which primes to implement. The reviewer's design round (options: stay, the round-3 primes, a full 3/2 scaling, the round-3 primes with Shekyl one row up) awaits Rick's rulings. Nothing in this PR changes a parameter.
Open: read 2026/2312 and its code in full and restate what is new here; whether to write to its author; the search for anything else, with its terms, places and dates.

The same PR, housekeeping. (1) `nonvanishing` in `prism-isogeny/src/theta_base.rs` returned `(0, 0)` when none of its four candidates gave a nonzero sum, the same value as its first candidate. Question (reviewer): can any input that reaches it through `verify` make the search fail? Expected (coding agent, before computing): yes for some matrix that is not symplectic, perhaps at a primitive fourth root. Result: Ran, and no. Each sum is a polynomial in `zeta` with small non-negative coefficients, so the 65,536 pairs of blocks were walked symbolically for every `zeta` at once (`scripts/theta_base_search.py`, now run in the nightly) and then in the three fields at chosen values. The search fails in exactly one case: `zeta² = −3`, and one of 1,152 pairs, where every sum is `3 + zeta²`. It never fails for `zeta` equal to `1`, `−1`, `0`, `±i` or an arbitrary element, for any matrix, including every matrix that is not symplectic and the all-zero matrix. Through `verify` it is unreachable for two independent reasons: `zeta` is a Weil pairing value on the 4-torsion, so `zeta⁴ = 1` and `zeta² ≠ −3`; and none of the 1,152 pairs is the right half of a symplectic matrix (11,520 pairs are). The second reason is tested, not argued: each of the 256 matrices `build` can form was tried at the roots of `−3`. Done: `nonvanishing` and `base_change_theta` return `Option`, `change` propagates it and `build` refuses with `Kernel` where each chain's base change is built; the refusal order is unchanged. All 113 honest vectors accept; the verdict column of `negative-verdicts.tsv` and every count in `op-counts.txt` are unchanged, and the two files differ in their source digest line alone, which changes with any edit to the verifier's sources. (2) The nightly. Question: why has it not completed since 2026-11-10? Result: three causes. `mutants` was cancelled by its own 90-minute limit on all three nights, 2026-11-11 to 11-13: each mutant of `prism-verify` runs that crate's whole suite, there are 693 mutants today, and the job had taken 67 minutes on 2026-11-10; the chain tests of PR #11, merged that evening, were the first thing to push it over, and the acceptance tests of PR #13 lengthened the suite again. On 2026-11-11 the runners also could not resolve their package mirrors for some minutes, and five fuzz jobs and `c-vectors-full` failed in `apt-get`; that failure is what opened issue #12. And a job cancelled by its limit is not a failure to the reporting job, which tested `failure()`, so on 2026-11-12 and 11-13, when the cancelled job was the only red one, no report was made. Done: package installs retry (`scripts/ci/apt_install.sh`); `mutants` is eight jobs, dealt round-robin (a sample of 20 mutants of `prime.rs` took 272 s locally and one of 11 of `level.rs` 169 s, about 14 s a mutant, none timing out); the report fires on a cancelled job, which no run has yet exercised. Open: a dispatched nightly green on the merged head, then issue #12 is closed with its link. Seen, not changed: the 20 mutants of `prism-field/src/ops.rs` all survive in the nightly because the counter is compiled only under `op-count`, which the mutants job does not enable.
Who: Rick relayed the external review and added the papers / reviewer ran the search, wrote the parameter design round and the brief / coding agent (Claude Code) read the papers, wrote the records and did the housekeeping / not yet reviewed.

### 2026-11-14 — Parameter sets by prime: the label leaves the code (PR `refactor/sets-by-prime`, stage 0 part A)
Rulings (Rick, 2026-11-14). The parameter question of the entry above is ruled. A parameter set is a prime, and there are five: `5·2^248 − 1`, `3·2^324 − 1`, `65·2^376 − 1`, `27·2^500 − 1`, `17·2^664 − 1`. There is one algorithm. On levels, in his words: "The NIST level is an assessment that moves with research. The same 500-bit prime was level V and is now level III. The level is documentation, not a mathematical fact, and it is not coded. The levels collide; the math does not." Shekyl's authorization uses the 500-bit prime. The 248 and 376-bit primes are kept, and nothing about the three existing primes changes: every existing vector stays valid byte for byte. The salt of the two new primes is `e` rounded up to a multiple of 128 bits. The set identifier goes in key and signature containers and in the caller's message; the challenge transcript is unchanged. The signer will be written in Rust from the mathematics, not transcribed from the C. Sequencing: one part at a time, each merged before the next is briefed. "Get it right, not get it now."
Reviewer error, withdrawn before any code: the reviewer (Claude, the design partner) first proposed six sets, splitting the 500-bit prime into a "legacy" and a "current" set because its label had changed. That encoded the label. Rick's ruling above replaced it.
Question for this part: can the level label be taken out of the code with no change of behaviour?
Expected (coding agent, before reading): a rename of one trait and three types, plus `LAMBDA`.
What the label reached, beyond the reviewer's list (found by reading, then by comparing every binary's output before and after):
- `prism-verify` had a second, run-time copy of the label, the enum `Nist` with `verify_level` and `UnknownLevel`, and its parser took three spellings (`1`, `I`, `NIST-I`). The binaries each took their own subset (`I|III|V`, `1|3|5`, `NIST-I`).
- `prism-verify/src/bin/even_basis.rs` hashes the name into its sample stream.
- `sample_e_prime` prints the name in output that a workflow compares byte for byte with a committed file; `density`, `unsignable` and `index_leak` print it in `level=` fields that `scripts/analyze_comparison.py` matches against committed records.
- `fixture_challenges`, `s5_challenge` and `verify_bytes` take the label as an argument or a record field, from committed data.
- `scripts/security_parameters.py` parsed the macro by regular expression and read `λ` out of it.
- A test in `prism-verify/src/relation.rs` split a data file on the literal `NIST-`.
Done. The trait is `ParameterSet` and the types are `P248`, `P376`, `P500`; the macro takes `f`, `e`, the salt length, the search bound and the legacy label, and the `match` on `e` that chose the cofactor is gone. `LAMBDA` is deleted: the salt length is a constant of the set, checked at compile time against the ruled rule, and the search bound is a constant of the set with the old values (256, 384, 512). `NAME` is `p248`, `p376`, `p500`, for display. `LEGACY_LABEL` holds `NIST-I`, `NIST-III`, `NIST-V` as an opaque string for whatever is hashed or matched against existing data. The run-time enum is `Set`, with two ways in that are kept apart: `parse` reads a name, `from_legacy_label` reads a vector's `level` field. Rule used for every use of the old name: if the string reaches a hash, a file lookup, or output that is parsed or compared with committed data, it is the legacy label; otherwise it is the name. Command lines people type take the name; arguments that come from data take the label. No vector, fixture or record file was renamed or edited.
The search bound, what it limits (asked by the reviewer). Three searches use it. In `basis_hint` it bounds the candidates for a public key's basis index; passing it refuses the key as `Basis`, a key the reference signer, which has no bound, would accept. In `rational_basis` it bounds the candidates for the second point of a basis of `E[p + 1]`; passing it means no basis. In `starting_basis` it bounds a fixed computation on `y² = x³ + x` for each prime, which either succeeds or does not, with no probability. The figures the old comment gave, about `2^-N` and `2^-(N/2)` for a bound `N`, are heuristic and inherited; they are restated in terms of the bound and marked as not proved. Measured: over the 113 committed keys the largest basis index is 16 (12, 16 and 12 at the three sets on the square branch; 7, 7 and 5 on the other). That is one small sample and says nothing about the tail.
Result: Ran. No behaviour changed.
- Tests: 100 pass, 0 fail, 2 ignored, in debug and release (97 before; the three new ones tie each set's name, cofactor and exponent to its modulus without reading the limbs, pin the legacy strings, and pin the signer's streams).
- Every binary on fixed inputs, built at `04455de` and at the head: `sample_e_prime`, `density`, `index_leak`, `corpus_verdicts`, `degree_check`, `even_basis` (both forms), `s5_challenge`, `verify_once` and `scripts/security_parameters.py` give byte-identical output. `prism-verify-bench` and the count example differ in the label alone.
- `op-counts.txt` (920 lines) and `negative-verdicts.tsv` (2,714 lines): after removing the source digest line and mapping `level=NIST-I` to `set=p248` (and so on, and the table's header and first column), no line differs from `04455de`.
- The nine streams the research signer expands a seed to (key generation, signing and salt, at each set) were printed at `04455de` and are pinned in a test; they are unchanged.
- From the pinned C reference: `export_c_basis_hints.py`, then `export_s5_vectors.sh regenerate` rebuilt all 113 vectors from their documented seeds; `docs/comparison/salted-vector-generation.json` and every `testdata` directory are unchanged; `check_even_basis.py 100` agrees with the C at every set.
- All seven fuzz targets build. Their names (`verify_level_1` and so on) are unchanged, so the cached corpora carry over.
- Sage, since one line of the model changed (it now passes a vector's `level` field to `s5_challenge`, which reads it as the legacy label): the full differential at `73eb263` (`sh scripts/sage/run_container.sh`, pinned image) gives Sage and Rust identical on 485 signatures and mutations across 113 vectors, as at `04f267e` (`docs/benchmarks/sage_differential_73eb263/`).
Left as it was, on purpose: file names (`s5_lvl1.txt`), the `level` field inside data, the fuzz target names, the Python and Sage scripts' own tables keyed by the legacy label (they read data that carries it), and every historical record. `scripts/security_parameters.py` now carries the three collision targets itself, keyed by `e`: it reproduces a table of the security argument, its output is unchanged, and no Rust code reads it.
Automated review of the PR (Copilot, 2026-11-14), two findings, both right. (1) `from_legacy_label` returned the name parser's error, whose message recommends `p248`, `p376`, `p500`, the very strings that parser refuses. Error (coding agent): two different failures had been given one error type. The label parser now has its own, `UnknownLegacyLabel`, and a test holds that each message names its own parser's strings and none of the other's. (2) The new doc comment on `SEARCH_BOUND` said a candidate passes with probability one quarter on the square branch and applied the estimate to two searches. Error (coding agent): that was not the inherited argument and does not give its figure. The inherited argument is that about half the candidates are discarded by the non-square filter on `1 + b²` and each of the rest succeeds with probability about one half, and it is about `basis_hint` alone. The comment now says that, and makes no estimate for `rational_basis`.
Not done here: the `p324` and `p664` fields, the accept policy in the type system, the set identifier and its containers. Each is a later part with its own brief.
Open: whether the heuristic behind the search bound carries to `p324` and `p664` at 384 and 768; nothing in this part contradicts it, and nothing in this part tests it.
Who: Rick ruled / reviewer wrote the design round and the brief / coding agent (Claude Code) implemented and ran / not yet reviewed.

Corrections (2026-11-14, later the same day): the search bound was left as the stored values of `2λ`, and the corpus string was a required constant of every prime. Both are corrected in the entry below. The conclusion above, that no behaviour changed and that the label bytes stayed, still stands. The failure-probability heuristic is still not a claim about `p324` or `p664`.

### 2026-11-14 — The width is a function of `e`, and the corpus string leaves the prime
Question: the review of this branch found the search bound still defined as twice a security parameter, and the NIST string still required of every prime. Can both become facts of their owners, with the three built sets unchanged?
Expected: the salt length and the candidate limit are one rounding of `e`, so deriving them deletes the literals and the `2λ` test without moving a byte of a vector. The corpus string moves to a trait implemented only by the three sets that have vectors, and the seed streams stay the pinned bytes.
Done: `width_bits` is `e` rounded up to a multiple of 128. `SALT_LEN` is that width in bytes and `SEARCH_BOUND` is that width as a candidate count. The macro no longer takes either, nor a label. `Committed` in `prism-verify` holds `NIST-I`, `NIST-III`, `NIST-V` for `P248`, `P376`, `P500`. The signer absorbs `Committed::LABEL`. `search_bound` in `prism-verify` keeps the public-key failure estimate and says the other two searches have none. A test pins 32/256, 48/384, 64/512, and 384 and 768 for the unbuilt exponents.
Result: Ran. The workspace tests pass. The operation-count records differ in their source digest only. `scripts/security_parameters.py` prints the same table; its row names and collision targets now live in the script, keyed by `e`.
Conclusion: a later prime takes its salt and its search limit from `width_bits` and gains a corpus label only when committed data exists. The heuristic for the public-key search is unchanged and is still not proved for the two unbuilt primes.
Who: review of the branch proposed the split / coding agent (Grok) implemented it and ran the tests / not yet reviewed.

### 2026-11-14 — `p324` on the verifier side, and a default arm that would have passed a wrong order (PR `feat/p324`, stage 0 part B1a)
Question: can the prime `3·2^324 − 1` be added to the verifier and tested as far as public data reaches, with the three sets that have vectors unchanged?
A defect first. Found by the reviewer, reading `79e45a6` to write the brief: `odd_primes` in `prism-isogeny/src/torsion.rs` matched on the cofactor and returned an empty list for one it did not know. `has_order_p_plus_one` would then have skipped its odd checks and called a point of order `(p + 1)/3` full order. At `f = 3` that arm is the one reached. Found by the coding agent in the same file: `odd_parts_generate` matched on the cofactor in the same way, with `false` for an unknown one, which at `f = 3` would have made every basis search fail. Same pattern as the `(0, 0)` of PR #20: a plausible default where a compile error belongs. Fixed in its own commit: the odd primes of `f` are a constant of the parameter set, given in the macro beside `f` and checked against `f` when the set is compiled (each an odd prime, increasing, dividing `f`, together accounting for all of it). Neither function has an arm per cofactor. The count records of the three sets are unchanged apart from their source digest line, which changes with any edit to the sources, so "byte-identical" can only mean that.
Catch-all arms found by searching the workspace, and what was done: `odd_primes` and `odd_parts_generate` (fixed, above); two test dispatchers in `prism-isogeny/src/pairing.rs` (`match n / 2 { 0 => .., 1 => .., _ => P500 }`) and the fuzz target `weil_matches_affine` (`match which % 3` with the same shape), each of which would have sent a new set to `p500`'s code (fixed: one line or one table entry per set); `prism-isogeny/src/chain.rs` (`_ => None` on the outcome of a chain, not on a set; left); `splitting.rs` (a panic on an unknown table code; left); two test panics on an unknown data row (left); `width_bits` (a panic when the rounding overflows; left).
Error (coding agent), caught before the push by a review of the branch: the first commit changed the macro call that `scripts/security_parameters.py` reads by regular expression, and nothing ran that script. It now follows the new form, CI runs it, and its output for the three sets is unchanged. A set the published argument does not cover gets its integer bounds and no threshold: no target is written down for `p324`.
Expected (reviewer, Derived, in the brief): 326 bits, 6 limbs with top limb `0x2f`, 41-byte field element, 82-byte key, 48-byte salt, bound 384, 458-byte signature, 321 challenge bits, `q` of about 643 bits, `p ≡ 7 (mod 8)`.
Result: Ran. Every figure is reproduced by a test that computes it from `f = 3` and `e = 324`. `fp2` 0.6.0 compiles and runs at this modulus with no change.
The run-time types. `Set` has four variants. `P324` does not implement `Committed`, and a second type, `CommittedSet`, can only be one of the three sets with a corpus. The label parser, the pinned keys, the honest samples, the research signer and the bench take `CommittedSet`, so none of them has an arm for a set without data. `Set::committed` gives `NoCorpus` for `p324`. No label was invented for it. The one place that hashed a label into a stream for every set, the sample generator of `even_basis`, now takes its stream domain as an argument: the committed label for the three sets, so their samples are unchanged, and the name for `p324`.
What was tested at `p324`, and against what (commit and commands in the PR):
- Field arithmetic against Sage 10.7 in the pinned image (`scripts/sage/p324_fixture.sage`): 121 edge rows in `F_p` and 63 in `F_p²` in full, and 10,000 random rows in each field as one SHA3-256 digest per operation (add, sub, mul, square, inv, `is_square`, the canonical root of a square). All 14 digests equal. The random inputs are not in the file: a generator both sides implement draws them, and the test checks the generator ends where the script's did.
- Decoding at all four sets: exactly the integers below `p`, with each expected verdict the integer comparison with a `p` computed from `f` and `e`. At `p324` a top byte of `0x10` or `0x20` is below `p` and decodes; `0x40` and `0x80` do not.
- On eight supersingular curves from a 2-isogeny walk from `A = 0`: a point of order `p + 1` is full order, and points of order `(p + 1)/3`, `(p + 1)/2` and `3` are not (orders from Sage); the basis index is the one the search finds when written again in Sage, on both branches (five curves on the square branch, three on the other); `even_basis` gives the two points Sage confirmed to have order `2^e`; the Weil pairing of that pair is the Theta_dim4 library's value and is a primitive `2^e`-th root of unity. At all four sets, on the starting curve: `[q]R` for each odd prime `q` of the cofactor, and `[2]R`, are not full order.
- The pairing against the affine loop it replaced: the adversarial cases, the sample, and the 1,000-pair run, on the Sage bases.
- The challenge scalar against `scripts/challenge_scalar.py`, which has its own Keccak-f[1600] and its own cSHAKE256 framing. It first reproduces SHAKE256 against `hashlib` and then the `s` of all 113 committed vectors (22, 49 and 42 at the three sets); only then are its 16 rows at `p324` used. Width 321 bits, odd.
- Primality at this size: `scripts/differential_prime.py` has a row at exponent 322. A local run of 2,000 degrees per set against `sympy` 1.13.3 had no disagreement; the nightly runs 10,000.
- Refusals reached from public data: `Length`, `Canonical`, `Origin`, `Singular`, `Sign`, `Model`, `Composite`, `Kernel`, `Pairing`, `Codomain`. Not reached: `Basis`, `Image`. (As first pushed this line said `Codomain` was not reached; see the error below.)
- Fuzz: the two decode targets, `field_square` and `weil_matches_affine` take `p324`; 25 seconds each locally, no crash. No `verify` target was added for `p324`: without an honest signature to seed it, it would stay in the decoder and the challenge. The pairing target's first byte picks the set from a table that now has four entries in the order `p248`, `p324`, `p376`, `p500`, so the byte that meant `p376` or `p500` in a corpus kept from before means another set; `scripts/seed_fuzz_corpus.py` writes seeds for all four in that order.
Errors (coding agent) in the Sage script, both found by running it again. (1) Caught by a check written in this PR, on that check's first run: the script recorded the SHA-256 of "itself" in the header of its output, but Sage runs a preparsed copy, so it had recorded the copy's. It now hashes its own source. (2) Seen when the second run was compared with the first: the field file came out identical, and the curve file did not. Sage draws the points of order `p + 1` and takes its square roots with its own random generator, which the script had not seeded, so the points, the signs of `y` and with them the pairing values differed from run to run (each run's values were correct for its own points). The generator is now seeded, and two further runs wrote the same two files byte for byte. The second error also showed a flaw in a test: the refusal tests had assumed the sign Sage happened to give `y(P)`; they now give it the canonical sign themselves. `scripts/ci/check_sage_fixture.py` holds that the header of each committed file records the digest of the committed script and the pinned image, so the script cannot change without a new run. It does not show that the data lines are that script's output: CI has no Sage and does not run the script, and only a run in the image shows it.
The 41-byte hazard, places checked: the field's encode and decode (the boundary test); `S_LEN`, which is also 41; the signature layout, by element (each of the ten elements is put out of range in turn); the challenge's top-byte mask; the primality integers, through the differential; the hex helpers of the tests (they chunk by two characters, not by limb); the scalar streams of the pairing tests, which fill 8-byte chunks and handle a short last chunk; the fuzz target that clears the top byte of each half and relies on `2^(8·(FP_LEN−1)) < p`, which holds at `p324`; and the Python and Sage readers, none of which takes `p324` (they are keyed by the committed label). Nothing assumed a whole number of limbs.
The chain engine. What the existing Sage scripts can test at `p324` without a signature: nothing. `scripts/sage/s5_model.sage` starts from a vector, and its parameter table is keyed by the committed label. The theta chain, the gluing, the dual and the image comparison are generic over the field and are covered by their set-independent tests. At `p324` the kernel construction, both chains and the codomain comparison run on one input, a response that passes the pairing with no secret and is refused as `Codomain` (the error below); the image comparison is not reached. The theta base change exists for all 256 matrices the verifier can form.
Not claimed: that `verify` accepts anything at `p324`. Ledger O14 stays open and now says so for a built set. New obligation O15: the Rust signer's key generation must check the basis-search bound and retry.
Error (coding agent), found by Copilot's review of the PR at `9da9b47` and reproduced by the reviewer: the PR body, a test's doc comment and `docs/PARAMETER_SETS.md` said that the pairing check is passed only by a response made with the secret key, and so that `Codomain` cannot be reached at `p324`. That is false. The check asks that `e(P_sig, Q_sig)` be the inverse of `e(P, Q)` for the key's basis (the challenge scalar is odd and cancels), and public data meets it: the key's own curve as the response curve, and a pair of inverse pairing. The reviewer's brief did not say `Codomain` was reachable either. Nobody had stated the claim as something to test; it was written down as a reason.
Expected (reviewer, after reproducing): `Codomain` on the seventh fixture curve for the response `(P, −Q)`.
Result: Ran. Two forms were built from the verifier's own basis `(P, Q)` of the key (`prism-verify/tests/support/identity.rs`), and they differ. `(P, −Q)` passes the pairing and is refused as `Kernel`, in the first chain. `(P, P − Q)` passes the pairing and is refused as `Codomain`, after both chains. The reviewer's `Codomain` is the second: the fixture file's pair for a curve is `(P, ±(P − Q))`, since its second point is the one the search names and not the cleared difference, and the test holds that the file's own points under their own curve as key give `Codomain`. With the second point negated again each form is refused as `Pairing`. Twelve prime salts on each of the two usable fixture curves gave the same verdict for `(P, −Q)` (a probe, not committed).
At the three sets with vectors neither form was in the negatives. Both are now, with the response curve of each primary vector as the key: `Kernel` and `Codomain` at all six vectors, the same as at `p324`. The negatives are 2,724 where they were 2,712, and no earlier row changed. Neither new case costs more than its vector's dearest refusal.
First measured cost of the chain work at `p324` (`sh scripts/op_counts.sh`, release; the counts do not depend on the machine): the `Codomain` refusal is 176,662 extension multiplications, 118,716 squarings and 72 inversions, of which the two chains are 49,143 + 38,712 and 48,990 + 38,588 with 28 inversions each. For scale, the same refusal is 219,827 products at `p248` and 341,561 at `p376` (the first primary vector of each). This is the cost of a refusal; no accepted count exists at `p324`.
What this shows: the kernel construction, both chains and the codomain comparison run at `p324` and refuse a response with no isogeny behind it. What it does not show: acceptance. O14 stays open.
Left out on purpose: `p664`, the primality integer width, the accept policy, the set identifier, any signer code.
Who: Rick ruled / reviewer wrote the brief and found the `odd_primes` default / coding agent (Claude Code) implemented and ran / Copilot found the false statement about the pairing check / reviewer reproduced it and reviewed the PR at `9da9b47`.
Corrections (2026-11-15, code review of the branch): three gaps in what the entry above describes as checked. (1) `odd_parts_generate` filled a four-slot buffer with `zip`, so a fifth odd prime would have been ignored and the points could still have been reported as generating. The search now refuses a list it cannot hold — empty, longer than `MAX_ODD_PRIMES`, or not odd divisors of `f` — before any field operation, and projects by index over that list. `has_order_p_plus_one` uses the same gate. The independent factorization check, which does not call the macro's function, now runs at `p324` as well as the other three sets. (2) The affine differential's comment said it ran every `p324` basis. It ran the first two rows, both on the square branch at index 5, and both loops read `P` and `Q` by column index, so a shifted column would have moved the two loops together and stayed green. The fixture is now read by the header's column names (a reordered file still binds `x(P)` to `x(P)`; a missing name refuses the file). The differential runs curve 1 and curve 7, one from each branch. The Weil value on all eight curves remains the Sage comparison. (3) Nothing in (1) or (2) changes a field operation of a set the macro can compile, and the `p324` refusal counts are the same curves and the same message as before. O14 is unchanged: nothing is accepted at `p324`.
After the code review (2026-11-15, same PR). Question: the review left two validators of a cofactor's primes with different rules (one when a set is compiled, one at run time in front of the order checks), a buffer branch for a state that cannot occur, columns looked up by string, the same hex decoder in five readers, and curves named `"1"`, `"5"` and `"7"` in four places. Can each of those be one thing?
Done: (1) `prism_field::Cofactor` is `f` with its distinct odd primes, and replaces the two trait constants. Its only constructor refuses, each with its own reason, an even or zero `f`, an empty list, more primes than the search can hold, a number that is not an odd prime, a list that does not increase, a prime that does not divide, and a missing prime. A set is built with it when it is compiled, so the torsion code takes a `Cofactor` and checks nothing again: the run-time gate is gone, and a list bound to another `f` cannot be handed to it. Every case of the review's gate test is now a case of the constructor's test, run at run time. (2) The curve file is read into typed values in one place (`prism-verify/tests/support/curve_table.rs`): columns are an enum, a curve number is its own type, hex is decoded once and refused at parse time if it is not whole bytes of hex, and the `p324` curves that tests name are constants named for their use (`SQUARE_BRANCH_CURVE`, `MODEL_CURVE`, `NEGATED_MODEL_CURVE`). (3) The public-data response has a result type, the prime-salt search exists once for the new tests, the pinned salt counters and the sizes in the refusal tests are named constants or the set's own, and the verdict row of the records is printed by one function.
Result: Ran. Both count records are the same as before the review row for row, apart from the source digest line: no field operation moved, on accepting or refusing paths.
Not done, and why: the fixture reader is still shared by `#[path]` and `include!` across three crates, with dead code allowed on each `mod` line, as `verify_once` already does for the vector reader. A crate of its own for test fixtures would remove that, and `p664` will bring a second curve file. A new crate is its own change, so it is put to Rick as a question and not built here.
Who: reviewer's commits found the gaps / coding agent (Claude Code) restructured / not yet reviewed.

### 2026-11-15 — A crate for test fixtures (PR `refactor/test-fixtures`, stacked on the `p324` PR)
Question: the `p324` PR left the curve-file reader shared by `#[path]` and `include!` across three crates, with dead code allowed on each `mod` line, and put the question of a crate to Rick. He ruled yes. What can such a crate hold?
Constraint found before building: CI runs the pairing differential by its unit-test path inside `prism-isogeny`. A crate those unit tests use cannot depend on `prism-isogeny` (the test build would hold two copies of its types), so it can depend on `prism-field` alone.
Done: `prism-fixtures`, a workspace member that depends on `prism-field` only. It holds the curve-file reader (`curve_table`), the one hex decoder (`hex`), and the `p324` fixtures (`p324`: the curve file, the curves tests name, the refusal message). It is a dev-dependency of `prism-isogeny` and `prism-verify` and a dependency of the fuzz crate. The tsv files and the Sage script did not move: the crate reads the curve file where the script writes it. `scripts/ci/check_fixtures_isolation.py` holds that no member names the crate as a normal or build dependency, and CI runs it. `op_counts.sh` adds the crate to the source digest, since it names the curve and message the `p324` rows are counted on.
Result: Ran. A move and nothing else: both count records equal those of `e15cec3` row for row apart from the source digest line, and the pinned salt counters (183, 24, 16) are unchanged. The four `#[allow(dead_code)]` lines the `p324` PR added for this reader are gone, with the five `#[path]` and `include!` lines for it and for the refusal constants.
Not moved, and why: `prism-verify/tests/support/mod.rs` (the vector reader and the negatives) and `identity.rs` build `Response` and `Jac` values, which need `prism-verify` and `prism-isogeny`, so they cannot live in a crate `prism-isogeny`'s unit tests use. Two examples still take `support/mod.rs` by `#[path]` (`op_counts`, and `verify_once` with its dead-code allowance, which predates this), and `p324_refusals` takes `identity.rs` by `#[path]`. The committed vectors are still read with `include_str!` from several crates and parsed in three places; a raw reader for them at the `prism-field` level would fit this crate and is not built here.
Who: Rick ruled / coding agent (Claude Code) built and ran / not yet reviewed.

Corrections (2026-11-15, review of this branch). (1) `Element` decoded its hex to throw the bytes away and stored the text, so every read parsed again under an `expect`, and the lifetime on `Element`, `Point`, `CurveRow` and `CurveTable` existed to borrow a string no caller reads. An element now holds the bytes. `bytes` returns them, and the four types have no lifetime. A column's slot is a match on the column, not its discriminant. (2) `check_fixtures_isolation.py` looked for the table key `prism-fixtures` in `[dependencies]` and `[build-dependencies]` of workspace members. A rename (`package = "prism-fixtures"`), a target-specific table, a build-dependency of the fixtures crate under another name, and the fuzz manifest were all invisible, and the check never asked the resolver. It now reads every dependency table by package name, requires the dev edge on `prism-isogeny` and `prism-verify` and the normal edge on the fuzz crate, and checks the same facts with `cargo tree`. `--selftest` plants each of those breaches. The curve file stays in `prism-verify/testdata`: moving it changes `p324_fixture.sage`, whose digest is recorded in the file header, and that wants a Sage run whose data lines would not change.

### 2026-11-15 — `p664` on the verifier side, and two integer widths that become types (PR `feat/p664`, stage 0 part B1b)
Question: can `17·2^664 − 1` be added to the verifier and tested as far as public data reaches, by the code that tests `p324` and not by a copy of it, with the four built sets unchanged?
Expected (reviewer, Derived, in the brief): 669 bits, 11 limbs with top limb `0x10ffffff`, 84-byte field element, 168-byte key, 96-byte salt, bound 768, 936-byte signature, 661 challenge bits in 83 bytes, `q` of about 1,323 bits, `p ≡ 7 (mod 8)`; about one degree in 460 prime; the two public-data responses refused as `Kernel` and `Codomain` as at the other sets.
Result: Ran. Every figure is reproduced by a test that computes it from `f = 17` and `e = 664`. `fp2` 0.6.0 compiles and runs at eleven limbs with no change. Both verdicts are as expected.
The width decision. The primality test ran on one fixed width, 1,024 bits. It is now a type the set names: `prism_field::DegreeWidth` gives an integer's limb array and the two scratch arrays its arithmetic needs (`2N` limbs for a product, `N + 2` for a Montgomery row), because stable Rust cannot write those lengths for a generic `N`. `DegreeLimbs<N>` is such a width for `N = 16` and `N = 21` and no other, and a set's is `DegreeLimbs<{ degree_limbs(e) }>`, so a set whose degree fits no width that exists does not compile. Reason for a type and not a run-time length: the algorithm text stays as it was, each set's test is compiled at its own width with fixed loop bounds, and a wrong width is a compile error and not a branch. Reason for naming the scratch arrays and not restructuring the routines: the same.
The bound for `p664`. A set needs `2e − 4` bits. The degree is `q = 2^(2e′−1) − s²` with `e′ = e − 2`, so `q < 2^(2e−5)`; two values the test forms are not below that power, the power itself and `q + 1` in the Lucas half, and each can have its top bit at index `2e − 5`. Every other intermediate is a residue below `q`, or a sum whose carry out of the width the arithmetic handles. At `e = 664` that is 1,324 bits, so 21 limbs, 1,344 bits; 20 limbs are 44 bits short. The assertion that was in the challenge module compared `2e − 1` with the width; it is kept as `degree_bits(E) ≤` the set's width. The four built sets keep 1,024 bits by a floor of 16 limbs.
A gap the generic integer exposed: at the widths the sets name no challenge degree comes near the top limb, so no test reached the branches that handle a carry out of the width (`add_mod`, `half_mod`, `mont_mul`). A new test module runs the arithmetic at one and two limbs against `u128`, with moduli whose top bit is set, and requires that more than 500 of 2,000 sums wrapped. Another holds that an integer has one verdict at every width that holds it.
The differential. `degree_check` now takes the set on each line and runs it at that set's width, so the comparison with `sympy` tests each set as the verifier runs it; before, a line had no set.
Found by running, not by the brief's search (coding agent): `prism-isogeny/src/modular.rs` held the entries of the verifier's matrices, integers modulo `2^e`, in eight limbs, under a comment that `e` is at most 500. With `P664` added in a trial branch the first verification that got past the pairing indexed past that array. `from_le_bytes` would have dropped the top of a scalar without a word had the mask not panicked first. The brief searched for fixed arrays and found only the primality integers; this size was a constant named `LIMBS`. `Residue` and `Mat4` now take the set as a type and have the limbs it names (`ParameterSet::TorsionLimbs`), with no run-time width. It is its own commit, so the PR has five and not the four the brief lists.
The rest of the 11-limb inventory (searched: fixed arrays and size literals in `prism-field`, `prism-isogeny`, `prism-verify`): nothing else. The search bound is a `u16`, which holds 768. Outside those crates, two sizes were `p500`'s: the pairing fuzz target's limit of `4 · 63` bytes of scalars, and the seeder's list of scalar widths. Both are now `e` bits at the set the input picks.
The scaffolding. One Sage script takes the set; one fixture module (`prism_fixtures::no_corpus`) and one set of tests are generic over a set without a corpus, and `p324` and `p664` each run all of them. Regenerating `p324`'s files with the generalized script changed three header lines in each (the script's name, the command, the digest) and no data row. Which curves of a set's walk are on which branch, and which coefficients are a permitted model, differs between the two sets (at `p664`: curve 1 square, curve 3 not and a model, curve 4 a model when negated), so it is data of the set.
Measured, all on the x86_64 development machine with toolchain 1.94.0 unless said; commands and commit in the PR:
- Sage at 669 bits: the fixture run took 2,016 s in the pinned image (`sagemath/sagemath@sha256:4f55…d528`), of which the 10,000 random field rows are nearly all; `p324` took 394 s. A second run at `p664` wrote the same data rows.
- The salt search. The first prime degree under the key is at counter 520; under the two models, 413 and 78. The test that walks the 520 counters and verifies eight of them takes 0.32 s in release and 0.75 s in the test profile (at `dab748c`).
- The density of prime degrees at `p664`: about one in 200 to 250, and one in 248 predicted. The prediction (reviewer, Derived): the heuristic constant for `q = 2^k − s²` with `k` odd is about 3.70 over `ln q`, which at 1,323 bits is one in 248; such a degree is never divisible by 3 and is constrained the same way at other small primes, so it is prime more often than an odd integer of its size. Three samples (Ran): 59 primes in 10,000 (the differential at `dab748c`, seed `822749b6fed9bad46c11a936543729bd`, `sympy` 1.13.3), 18 in 4,000 (the reviewer's differential, seed `ca2b923667c56b479b0ef5d977ce7a4a`) and 89 in 20,000 (the reviewer's independent simulation): 166 in 34,000 together, one in 205. Two errors here. The brief's "about one in 460" was an arithmetic error (reviewer, found by the measurement). The first version of this line and of the test comment said "about one in 170", which is one sample of 59 stated as the density (coding agent, found by the reviewer). The other sets, one sample each of 10,000 at `dab748c`: 133, 79, 81 and 60 primes at `p248`, `p324`, `p376` and `p500`.
- Test time, at `dab748c`. The whole `p664` refusal file runs in 4.6 s in the test profile, the field file in 3.0 s, the curve file in 0.1 s; the whole workspace's debug test run took 76 s from a fresh clone with the machine loaded. Nothing needed to leave the default run.
- Operation counts of the two refusals at `p664`: `Kernel` 151,494 multiplications and 91,511 squarings with 24 inversions; `Codomain` 374,005 and 258,490 with 76, the two chains being 107,813 + 87,420 and 107,636 + 87,272.
- Peak heap of the `Codomain` refusal: 10,511,473 bytes at `p664`, against 4,441,774 at `p500` (`docs/BENCHMARKING.md`).
- The bench for commit 1 (`f0c01fc` against `249f1be`, three alternating rounds, load about 2): no measurable change at the three sets it runs (medians 11.62 to 11.74 ms before and 11.39 to 11.74 after at `p248`; 31.99 to 32.16 and 31.15 to 31.92 at `p376`; 69.99 to 72.05 and 69.79 to 72.82 at `p500`); 4,000 degrees through `degree_check`, 1,000 at each of the four sets, took 794 to 823 ms before and 794 to 829 ms after, with the same verdicts.
- The differential on commit 1 alone (`249f1be`, 10,000 degrees at each of the four built sets, seed `f388efb226fb2ab73ed49ed922ca62af`, `sympy` 1.13.3): no disagreement; 103, 93, 69 and 51 primes.
- A prime above 1,024 bits known from outside the crate was missing from the tree: the Mersenne test stopped at 521 bits. `2^1279 − 1` is now tested at the 21-limb width, and refused as too wide at the 16-limb one (found by a review of the branch before the push).
Not claimed: that `verify` accepts anything at `p664`. O14 stays open for both sets without a signer; O12 now says all five sets are built.
Left out on purpose: narrowing the four built sets' integers, the accept policy, the set identifier, any signer code.
Who: Rick ruled / reviewer wrote the brief / coding agent (Claude Code) implemented and ran / not yet reviewed.
After Copilot's review of the PR at `1b81cfa`. Finding (Copilot), correct: the eleven-limb residue arithmetic of `prism-isogeny/src/modular.rs` had no check against an expected value. The known-answer matrices exist for the three sets with a model file, so at `p324` and `p664` the type was exercised only through the verifier. Done: a second implementation of the arithmetic modulo `2^e` in the tests, in base 256 with no limbs, and the limb code held against it at all five sets: values worked out by hand at the edges of the width (powers of two that meet at the top bit and one past it, `(−1)² = 1`, the inverse of 3 from its closed form `(2^(e+1) + 1)/3`), and 200 random operands that fill every limb, with each inverse confirmed by the byte product. The identities the three matrices satisfy were only checked beside the known answers; they are now checked on their own at every set, for scalars at the edges and 20 random odd ones. Checked that the tests can fail: a product row one limb short, and an inverse with too few Newton steps, each fail all three tests. Who: Copilot found / coding agent (Claude Code) wrote and ran.
After the code-quality review. The primality tests had grown the algorithm file past a thousand lines, and the one- and two-limb widths were a second `DegreeWidth` beside `DegreeLimbs`. The tests now live in `prism-verify/src/prime/tests.rs`. `DegreeLimbs` is instantiated at four named counts: `DEGREE_LIMBS_64`, `DEGREE_LIMBS_128`, `DEGREE_LIMBS_1024` and `DEGREE_LIMBS_1344`. A set may name only the last two. `ParameterSet::Degree` is a `SetDegree`, which those two implement and the narrow widths do not, and the set macro refuses a width that does not hold `degree_bits(e)`. The pairing differential names every basis in one macro, `every_basis`, instead of a callback per set, and the starting basis of `p664` is its own test.
After the reviewer's review at `1b81cfa`: sound, three items. (1) Copilot's finding above stands, and the expected values are to come from outside the crate. The in-tree second implementation stays, and `scripts/residue_known_answers.py` now writes known answers from Python's integers and `pow(s, -1, 2**e)`: products, inverses, and the squares the matrices are built from, at all five sets, with operands built around the limb boundaries (the first, bit 512, and the last below `e`), products that land on bit `e − 1` and on bit `e`, and random operands. At `p664` that is 29 products and 21 inverses. The test holds `Residue` to every row, holds the entries of `M1` and `M2` to the file's `s`, `s²`, `1/s` and `1/s²` where the definition puts them, and runs the matrix identities on those scalars. CI holds the file to the script. (2) The density line, corrected above. (3) CI and nightly figures are in the PR.

### 2026-11-16 — What a verification costs at all five primes, timed through a refusal (PR `bench/codomain-refusal`, stage 0 timing part)
Question: there is no signer at `p324` or `p664`, so no accept can be timed there. How long does the verifier take at each of the five primes, on the floor device, as far as that can be measured without one? And what does the same input cost whoever sends it?
Method: time the refusal as `Codomain` of the response `(P, P − Q)` built from the key's own curve. It passes the pairing check and runs both chains. It is a refusal and not an accept; every table says so. The `Kernel` refusal `(P, −Q)` is timed beside it.
Done. (1) Both responses at every set are committed bytes, `prism-verify/testdata/identity_refusals.tsv`, ten rows with their pinned verdicts, so another implementation can use them as negative vectors. A test holds the file to the builder byte for byte, holds `verify` to the pinned error on the committed bytes, and states each case's verdict itself. (2) `prism-bench` times both refusals at all five sets by the method of its accept rows, holds every call (warm-ups included) to the pinned result, and prints `outcome=refused error=…`; it also times the sender's salt attempts for the `Codomain` row and one field operation at all five sets. (3) Three runs on the Pi 4 and three on x86_64 at `43d6e3e`.
How the bench reads the vectors: through `prism_verify::reference::refusals`, which includes the file as text, the way `reference::honest` already gives the bench its honest signatures. That reader is the only change under `prism-verify/src`. The bench has no new dependency and does not see `prism-fixtures`.
Which curve. The brief says "a committed vector's key" at the three sets with a corpus. Used instead: the response curve of the committed honest signature, taken as the key, which is the curve the count records already hold these two cases on (`negative-verdicts.tsv`), so the time ratio and the operation ratio are of the same input and that file gains no rows. Tried, in a scratch run that is not in the tree: the vectors' own public keys as the curve. At `p248` and `p376` they give the same two verdicts; at `p500` both forms are refused as `Model`, because that key is not the permitted model of its class, which a response curve must be. So the vector's key cannot serve at all three sets. At `p324` and `p664`, the model curve of the Sage file, as the brief says. Tests hold each committed row to the input the counts were taken on.
Result: Ran. Pi 4 Model B Rev 1.4, median of three run medians, ms, under the resident node's load (3.0 to 3.4, not stopped; 1.8 GHz, 66.2 to 69.1 °C): `Codomain` 85.35 / 192.13 / 220.21 / 494.15 / 1,171.34 at `p248` / `p324` / `p376` / `p500` / `p664`; `Kernel` 40.88 / 84.44 / 95.88 / 203.42 / 476.36; accept 89.18 / 231.68 / 521.62 at the three sets that have one. Run medians of a row differ by at most 1.6%. A run takes 462 s, so the sample count stayed 31 at every set. x86_64 (shared; a third run was disturbed by another job and is kept in the record): `Codomain` 10.67 / 25.97 / 30.38 / 67.51 / 159.36. Tables and records: `docs/BENCHMARKING.md`.
The ratio of the `Codomain` refusal to the accept, where both exist. In time on the Pi: 0.957, 0.950, 0.947. In multiplications plus squarings from the count records: 0.948, 0.950, 0.947. They agree to 0.9% at `p248` and under 0.1% at the other two, so on this device the count predicts the ratio of two runs of the same code to within 1%. It does not predict the time: the counted operations at their measured prices are 77 to 88% of the measured time, more at the larger primes.
Derived, not measured: an accept at `p324` of 201 to 203 ms and at `p664` of 1,224 to 1,237 ms on the Pi, the refusal divided by the three ratios' range. It assumes the ratio there is in that range.
The reviewer's predictions (Derived, in the brief) against the results:
- `p324` on the Pi, about 200 ms: 192.1 ms. Right; the prediction is 4% high.
- `p664` on the Pi, about 1.3 to 1.8 s, given as wide for want of a per-operation cost at eleven limbs: 1.171 s. Below the range, by 10% of its lower end. The measured multiplication at eleven limbs is 1,900 ns, 1.74 times `p500`'s.
- The refusal-to-accept time ratio at the three older sets, 0.96 to 0.97: 0.947 to 0.957. Below the range at all three. The brief also gives 96 to 97% as the ratio in operation counts; the count records give 94.7 to 95.0% in multiplications plus squarings, and the time agrees with the records.
The second reading: verifier against sender. The sender of such a response needs no secret, only a salt of prime degree. A salt whose degree is composite costs 0.82 / 0.98 / 1.12 / 1.48 / 3.68 ms on the Pi and one whose degree is prime 11.1 / 14.4 / 16.7 / 22.0 / 50.4 ms, about fourteen times as much. At the sampled densities (one prime degree in about 75 / 127 / 123 / 167 / 205) the expected search is 72 / 137 / 154 / 267 / 800 ms, against the verifier's 85 / 192 / 220 / 494 / 1,171 ms: the refusal costs the verifier 1.2 / 1.4 / 1.4 / 1.8 / 1.5 times the sender's expected search on the same device. Each density is one sample. At the reviewer's predicted densities (`3.70 / ln q`: one in 92 / 121 / 140 / 186 / 248) the expected search is 86 / 131 / 173 / 297 / 958 ms and the ratio 1.0 / 1.5 / 1.3 / 1.7 / 1.2; the `p248` sample, one in 75, sits well off its prediction (asked for by the reviewer's first pass, and added). Not in the sender's figure: building the two points, once per key. Not said by the ratio: the sender picks its hardware and can search in parallel, and resending the same bytes is free.
An error here, found before the review (coding agent, by a review pass of the branch). The first version of the bench timed one whole search per set and the records divided it by the number of attempts. Because a prime attempt costs fourteen composite ones, that quotient depended on how many attempts the one search happened to need: it gave 1.72 ms per attempt at `p324` (25 attempts) against 1.26 at `p376` (173), the smaller prime looking dearer, and a verifier-to-sender ratio of 0.9 at `p324`. The bench now times each attempt and keeps the two kinds apart; the first session's Pi runs at `351deb4` were repeated at `43d6e3e` for that reason, and their verification and field figures agree with these within 0.9%.
Not claimed: that `verify` accepts anything at `p324` or `p664` (O14 stays open); an idle-device figure (the node was running, as ruled); anything about four cores at once; an x86_64 sender ratio (the search rows there differ by up to 48% between runs).
Checked: both count records change in their source digest line only. No verifier arithmetic changed. The bench's failure path was seen once: with one hex digit of the committed `p248` `Codomain` signature changed, the run printed `set=p248 expected=Codomain found="…"` for that row, no `outcome=` line for it, and exited 1.
Who: Rick ruled / reviewer wrote the brief and the predictions / coding agent (Claude Code) built, ran and wrote this / not yet reviewed.

### 2026-11-16 — The test vectors become one public crate, and leave the verifier's API (PR `lib/vectors`, library part 1)
Question: can every committed test file live in one crate that depends on the field crate alone, with a documented reader for each family, so that the verifier's public API carries no test data, and can the move be shown to have changed no byte?
Why now (Rick, 2026-11-16). Two goals for this repository: a robust pure-Rust reference that any researcher can use and extend, and a complete implementation for Shekyl. Both need a library whose structure says what each piece is. A library design round was ruled that day; this is the first of its five parts and the only one authorized so far. Two of its rulings bind this part: test vectors live in one public crate, `prism-vectors`, out of the verifier's API (L6), and that crate has `#![deny(missing_docs)]` from its first commit (L7). The two stage 0 parts that were still to come, the accept policy and the set identifier, are replaced by the library parts (ledger O12).
What was wrong. The committed data was split three ways. `prism-verify/src/reference.rs` was a public module of the verifier that embedded keys, honest signatures and refusal vectors with their parsers. `prism-fixtures` read the no-corpus files by reaching into `../../prism-verify/testdata/`. Unit tests in `prism-verify` and `prism-isogeny` included files by relative path, some across crates.
Done, in four commits so that each step can be read on its own:
1. `095eaf8`: `prism-fixtures` renamed `prism-vectors` with `git mv`, the missing-docs lint on, six undocumented items documented.
2. `02418d9`: a reader in the crate for each family; every `include_str!` of a data file outside the crate removed; `prism_verify::reference` removed; the isolation check rewritten. The data had not moved yet.
3. `a25d935`: the data moved, 261 files, each a rename with no change of content or name. The only Rust touched is the crate's two path macros and three directory names.
4. `d338336`: README, ledger, lab README, two stale crate descriptions.
The layout. `prism-vectors/data/verify` (what was `prism-verify/testdata`), `data/isogeny` (`prism-isogeny/testdata`) and `data/compare` (`prism-compare/testdata`). The third was not named in the brief: `prism-compare/testdata/unsalted` holds the 113 archived unsalted vectors the comparison replays. "Every committed test file moves" was read to include it, as a third group.
What became a typed reader, and what stayed text. Typed: the honest vectors (`corpus::Vector`, with the six primary files as `corpus::Primary` and the sets that have them as `corpus::WithCorpus`), the identity refusals (`refusals::Refusal`, with the crate's own `Verdict`), the C basis hints (`hints::KeyHint`), and the no-corpus files, which already had readers. Left as documented text, read by the test that uses it: the Weil pairing table, the Sage model's JSON files, the residue known answers, the two chains, the fixed-degree isogeny and the endomorphisms. Each of those tests compares its own intermediate values against the file, so its parsing is part of the test, and rewriting it was out of scope. The accept corpus is walked by path, as before, through `corpus::files`.
What needs verifier logic did not go in. The crate cannot name the verifier's types, so it gives a level string, a hint byte and its own verdict, and each consumer maps them: one small file in the verifier's test support, one function in the bench. `reference::prepared` built a sample whose salt is the first of prime degree under a key. Decision: computed, not committed. Finding it takes the verifier's challenge and primality code, only the verifier's own unit tests used it, and it is not a vector anyone else would want (its points are not on its curve). It now lives in that test module. The honest signatures, the hints and the refusals were already fixed bytes, and are data.
The proof that nothing changed (Ran).
- `prism-vectors/manifest/at_ddbcaf9.sha256`: the SHA-256 and path of each of the 261 data files, from the git objects of the commit before any of this. `prism-vectors/data.sha256`: the same of the files where they are. `python3 scripts/ci/check_vectors_manifest.py --moved` maps the first by directory and requires the second line for line; it passes, and its self-test refuses a changed digest, a dropped file and a renamed file. The comparison is of (path, digest) pairs and not of a bare set of digests, since the salted and unsalted trees share file names. `git` records 261 renames at 100% similarity.
- Both count records differ from `ddbcaf9` in their `# Sources` line only. That digest is over each counted file's bytes and its path, so it moves with any move.
- The bench prints the same 35 rows in the same form as the record of 2026-11-16, each with its pinned outcome.
- `prism-verify`'s public items, by `rustdoc`'s list at both commits: 36 before, 25 after, and the 11 that went are the module `reference`'s. The re-exports removed are the seven named in the brief. Nothing was added.
- No crate includes a file from another crate's directory: the only `include_str!` in the tree are in `prism-vectors`, of its own `data/`.
- Tests: the workspace's release tests passed at `a25d935`, 198 passed, 0 failed, 2 ignored (186 before, and 12 new tests of the readers). The C-reference rebuild, the research signer's regeneration and the whole suite at the head are CI's jobs, and their result is in the PR.
Three gates would have gone quiet and were rewritten. `diff_testdata.sh` looked for directories named `testdata` and would have found none after the move; it is now `diff_vectors_data.sh`, which also refuses an untracked file beside the data and any directory named `testdata`, where a generator with a stale path would have written. `c_vectors_scope.py` took a path as in scope if it had a `testdata` component; it names the vectors crate. `op_counts.sh` kept counting the data because the crate was already in its file list.
One gate changed meaning, and this is the one to look at. `check_sage_fixture.py` compares the digest each Sage file records with the digest of the script. The script's output directory moved, in three lines, and the four files were not written again: a move changes no content and a header is content. So the check lists those three lines, requires each to be in the script exactly once, puts each back and compares. The digest that comes out is the recorded one, `4953…e9fd`, which shows the script differs from the one that ran in those lines and nowhere else. Its new self-test shows that any other edit still fails. The list is emptied at the next regeneration.
Left as it is, on purpose. `data/isogeny/s5_model/REPORT.md` names the old location in its text; it is a data file and is not edited. The four Sage headers record the digest of the script as it ran. One comment in the Sage script still says "the fixtures crate"; changing it would add a fourth line to the list above for no gain.
Corrections (review of this branch, before merge). The line list was the move, kept in the gate. The four files were written again in the pinned image. Each changed in the script-digest line only; the rows are the seeded ones. The digest they record is `7bbe…cb2e`, the script as it is, including the comment that now says `prism-vectors`. `check_sage_fixture.py` hashes that script and no longer rewrites it. The same review made `corpus::Vector` the only reader of a `name value` vector file: the walks are `corpus::files` and `unsalted::files`, a caller generic over a set uses `for_each_corpus_set!`, and a hint or refusal that is not in the file is `Missing` rather than a malformed file.
Found by doing it, not named in the brief: the third data directory (above); and that `prism-bench` and `prism-compare` had to gain `prism-vectors` as a normal dependency, which the brief allows for tools and the old isolation check forbade.
Not done: no front crate, no typed keys, no tagged containers, no instrumentation change, no signer code. Nothing in the verifier's arithmetic changed.
Who: Rick ruled the goals and the design round / reviewer wrote the brief / coding agent (Claude Code) built and ran / not yet reviewed.
Added after the merge (2026-11-16): the design round this part came from. The entry above names two of its rulings and not the round; the round's document reached the builder after the PR merged (`dfaa672`), and this paragraph records it.
- What it found (Ran: a read of `ddbcaf9`). The only way to verify is `verify::<L>` on three byte slices, so a key is decoded and its basis derived again on every call. The verifier's public surface mixes the verifier, test data and instrumentation. Nothing separates the interface from internals: 81 public items in the verifier and 133 in the engine sit at one level. No documentation standard is enforced.
- What the reviewer proposed first, and withdrew. To hide the sets Shekyl does not accept behind a feature flag, or behind a separate crate. Both treated most of the library as something to keep away from its main user, which contradicts the first goal.
- The amendment to S3 (confirmed by Rick, 2026-11-16). S3 said the sets Shekyl does not accept sit behind the research boundary in the verifier. They do not: all five sets are first-class in the library, and which sets a consumer accepts is the consumer's policy and lives with the consumer. "Approved" is an assessment that moves with research and not a mathematical fact, so the library does not encode it.
- The rulings, all accepted as recommended.
  - L1: three tiers. An interface in one front crate; the layer crates (`prism-field`, `prism-isogeny`, `prism-verify`) public, documented and re-exported from it under one named module; supporting crates (vectors, tools, instrumentation) in neither API.
  - L2: the front crate is `shekyl-prism`.
  - L3: the low-level module is `hazmat`. It states that its functions assume invariants only the interface checks in full, and that it may change between versions.
  - L4: typed `PublicKey<S>` and `Signature<S>` are the main API, so a key is decoded once and a key of one set cannot be asked to verify a signature of another. The byte-slice `verify::<L>` stays unchanged as the low-level entry and the regression anchor, and a test is to hold the two equal over the whole corpus.
  - L5: the accept list is a required argument with no default and no constructor that means "all"; a set identifier is `(e, f)`, stating `p = f·2^e − 1`; a tagged key or signature is the identifier followed by the bare encoding.
  - L6: the test vectors in their own public crate, out of the verifier's API. This part.
  - L7: the documentation standard: the missing-docs lint, crate documentation with an example that runs as a doc test, `cargo doc` with warnings denied in CI, and each low-level function stating the invariant it assumes.
- The parts, one PR each, in order: the vectors crate (this entry); instrumentation only under `op-count`; the front crate with the typed API; the tagged API; the documentation standard on the layer crates, one crate per PR. Each needs its own brief. Not in the round: `no_std`, publishing to a registry, and the binding of a set to a Shekyl output, which is Shekyl's to design.
- Review of the part: Rick merged it on 2026-11-16 at head `7c75812` with CI green on that head; the nightly on the same head then concluded success. The review written after the merge found it sound with nothing to fix, and accepted one departure from the brief: the four Sage files written again, each changed in its script-digest line only.

### 2026-11-16 — The counter and the stage names leave the default API (PR `lib/instrumentation`, library part 2)
Question: can the operation counter and the verifier's stage names be absent from a default build's API and documentation, with the marks still written unconditionally in the source, and can it be shown that a default build is the same machine code as before?
Why (design round, tier 3; ruling L1). The library has two readers, `shekyl-core` and researchers, and both learn what the library is from its public API. A default build published two things that are measuring equipment: `prism_field::ops`, the counter's table with empty bodies, and `prism_verify::stage` with the re-exported `Stage`. The old design kept the functions always present so that a caller marks unconditionally. This part keeps that property and moves it inside the crates.
Done.
- `prism-field`: `ops` is compiled only with `op-count`. The field implementations call `tally::tally`, in a module private to the crate that is always compiled; it is empty without the feature and calls `ops::tally` with it. `Kind` and `Op` are defined there, because the call sites name them in every build, and `ops` names them as its own.
- `prism-verify`: a feature `op-count` of its own, which is exactly `prism-field/op-count`. `stage` is compiled only with it. The verifier marks through `mark::Stage`, private and always compiled; its `enter` is empty without the feature. `Stage::Outside`, `ALL`, `slot` and `name` exist only with the feature. No call site gained a `cfg`. The three marks in `lib.rs` now write the path `mark::Stage::…`, because a private import of `Stage` at the crate root made the compiler tell a default consumer that the enum existed and where.
- First cut, discarded: the two public modules kept in every build and made private without the feature. It compiled, and a default consumer was then refused with "module `ops` is private" and a hint to import `prism_verify::stage::Stage`. With the modules not compiled at all the refusal is "no `ops` in the root", with the compiler's own note that the item is behind the `op-count` feature, which is the answer a reader needs.
- The `op_counts` example declares `required-features = ["op-count"]`.
- `ops::ENABLED` is kept, since the brief holds the API with the feature on to what it was. It is `true` wherever it can be named and nothing reads it now; it can go when that API is next opened.
The spelling: `--features prism-verify/op-count`, in `scripts/op_counts.sh`, in CI's lint pass of the counter, in the example's header, and in `docs/BENCHMARKING.md` and `docs/PRISM_CI_DESIGN.md`. One exception, stated where it is: the counter's own test builds the field crate alone, and cargo refuses `-p prism-field --features prism-verify/op-count` ("the package 'prism-field' does not contain this feature"), so that one command names `prism-field/op-count`. The nightly passes the feature nowhere.
The hazard the brief named, a build that passes the field crate's feature only: the counter runs, the verifier marks nothing, every count lands in slot 0 and the totals still look right. It no longer builds: `cargo check -p prism-verify --example op_counts --features prism-field/op-count` stops with "target `op_counts` requires the features: `op-count`" (Ran).
The check. `scripts/ci/check_op_count_isolation.py` is rewritten. It reads the manifests as tables and does not count strings (the verifier's manifest names the feature three times, all allowed). `prism-field` declares `op-count = []`, `prism-verify` declares it as exactly `["prism-field/op-count"]`, no other manifest declares it, and nothing enables it: no default set, no other feature, no dependency's `features`, in any table including the workspace's and target-specific ones. Every member's resolved graph over all edge kinds lacks it, and it is on both crates when requested. Then it compiles an isolated consumer: a default build must fail on `prism_field::ops`, `prism_verify::stage` and `prism_verify::Stage` with the compiler's code for an unresolved import (`E0432`) and no other, and on the two private modules in both builds with the code for a private item (`E0603`); a build that enables only `prism-verify/op-count` names the whole counter API and the stages. The consumer starts from a copy of the tree's lock file, so it resolves to the versions the tree is locked to. Its self-test plants 19 breaches of the manifest rules, two of them a feature list written as a string. The codes, the lock file and the two string cases answer three review comments on the PR at `ad42f63`. The fuzz crate's graph is not resolved by the check (it is its own workspace); its manifest is read.
The proof that nothing changed (Ran, on the build VM, base `dfaa672` against this branch).
- Machine code. The `.text` section of the default release bench binary is byte for byte the same before and after: 1,226,998 bytes, SHA-256 `3177dc7d…2043` both times. This is the strong form of "no measurable change": there is no change to measure.
- No counter in a default build. `nm -C` on the default bench binary finds no symbol of `prism_field::ops` and its `.tbss` is 0x30 bytes; the same search on the counted example finds the table (`ops::table::TABLE`, `ops::table::CURRENT`, `ops::take`) and its `.tbss` is 0x538 bytes. The search has a subject: it hits where the counter is.
- Bench, default build, x86-64, three runs each, interleaved base, head. Median of the three run medians, ms, base then head: accept 44.03 / 36.39 (`p248`), 85.24 / 79.13 (`p376`), 176.76 / 174.96 (`p500`); `Codomain` refusal 27.01 / 26.90, 65.05 / 65.20, 75.24 / 75.16, 167.01 / 166.03, 375.21 / 374.61 at the five sets; `Kernel` refusal 13.47 / 13.41, 28.70 / 28.93, 33.03 / 32.99, 68.41 / 68.78, 153.44 / 152.32. Eleven of the thirteen rows differ by 1.0% or less, in both directions. The two that differ more are the first rows the bench prints, the `p248` and `p376` accepts (17% and 7% lower at the head); the base's own three runs of the `p248` accept span 37%, its first having started as the builds ended. The code that ran is identical, so this is the machine and not the change. The VM's cores are not known to be pinned; it was claimed quiet, load about 1.1 throughout.
- Count records. Both differ from `dfaa672` in the `# Sources` line only, so every per-stage row is the same and not only the totals: the marks fall where they did.
- Public items, by `rustdoc`'s file list. Default build: 95 before, 83 after; the 12 that went are the ten of `prism_field::ops` and the two of `prism_verify::stage`. (`prism_verify::Stage` is a re-export and has no file of its own; the consumer check is what shows it gone.) With the feature: 95 before, 98 after, and the three new files are redirects that `rustdoc` writes for a type defined in a private module and shown at its public path (`tally/enum.Kind`, `tally/enum.Op`, `mark/enum.Stage`, each a redirect to `ops/…` or `stage/…`). Every public path of before is there, and no new one.
- Documentation. `cargo doc` for both crates, default features, warnings denied, builds, and neither module is in it.
Found by doing it, not named in the brief. `cargo doc` with warnings denied failed on `prism-verify` at `dfaa672`, before any of this: the crate documentation linked to the private module `prime` and to `checked`, a function that no longer exists. Fixed in a commit of its own (`f588077`); no CI job builds the documentation of the layer crates yet, which is part 5's.
Outside the two crates, what used `ops` or `Stage`: nothing. The one user is the reporter, `prism-verify/examples/op_counts.rs`. The fuzz crate, the bench, the comparison, the signer and the scripts do not name either. Nothing under `prism-isogeny/src` marks a stage, and nothing there changed.
Tests (Ran, on the build VM at `f588077`, every CI job's own run steps read from the workflow in the tree). 43 steps. 34 exited 0 at the first pass. Eight failed at once for want of the submodules in the VM's clone, which was the runner's fault: the pin check, the C-reference rebuild and the native signer. They were run again with the submodules there, with the two steps between them, and all ten exited 0. The ninth is the aarch64 job's assertion that its runner is aarch64, which fails on an x86 host as it should; that job's other steps ran, on x86. Workspace tests: 199 passed, 0 failed, 2 ignored, in debug with overflow checks and in release. The counter's own test: 3 passed. The 1,000-pair pairing check and the research-width test passed. `op_counts.sh --check` passed twice. The bench printed every row with its pinned outcome. The C-reference rebuild changed no committed vector; the native signer's deterministic signing, its research-equals-production test and the collision replay passed. Not run on the VM: anything on an aarch64 machine, CodeQL, and the nightly's jobs.
Not done: no front crate, no typed keys, no tagged containers, no signer code. No verifier arithmetic changed.
Who: Rick ruled the design round / reviewer wrote the brief / coding agent (Claude Code) built and ran / not yet reviewed.

### 2026-11-16 — A front crate, and keys and signatures as typed values (PR `lib/front-crate`, library part 3)
Question: can the library have one interface crate in which a public key and a signature are values that are valid by construction, with the key's basis searched for once, while `prism_verify::verify` on byte slices stays exactly what it was, and can the two entries be held equal on every committed input?
Why (design round, tier 1; rulings L1 to L4 and L7). Until now the only way to verify was `prism_verify::verify::<L>(&[u8], &[u8], &[u8])`, one public item among 81 at one level, with the key decoded and its basis re-derived on every call.
Release posture (Rick, 2026-11-16). The repository is in alpha on `dev` until it has a solid Rust verifier and a Rust signer; then a beta goes to `main`. So this interface may still change between parts. The README's status section and the front crate's documentation both say so.
Done.
- `shekyl-prism`, a new workspace member: `PublicKey<S>` and `Signature<S>` with `from_bytes`, `as_bytes`, `to_bytes` and a `LEN` constant each, and `PublicKey::verify`. It depends on the three layer crates and takes `prism-vectors` as a dev-dependency only. `#![deny(missing_docs)]` and `#![forbid(unsafe_code)]` from its first commit. It declares no feature.
- `prism_verify::prepared`, the low-level additions the typed path is built on: `PreparedKey<L>` (`prepare`, `as_bytes`, `coefficient`, `hint`), `CheckedResponse<L>` (`response`), `checked_response` and `verify_prepared`. These, with their re-exports at the crate root, are the whole difference in `prism-verify`'s public API from `1d1d05d`; nothing is removed. Both types have private fields and one constructor each, and `verify_prepared` takes only those two types.
- The basis index is threaded through `relation`: `relate_points` still searches, in the same stage, and passes the index to a function both entries share; the prepared entry passes the index the key carries. `verify` itself is not touched.
- `shekyl_prism::hazmat` re-exports the three layer crates as `field`, `isogeny`, `verify`, and says what using them means.
- Crate documentation with four doc tests: a committed vector verified; one byte changed (`Signature::from_bytes` refuses, `Canonical`) and another message (`verify` refuses, `Composite`); a function at one set that compiles; the same function with the signature at another set, `compile_fail`. Two example programs, `verify` and `read_vector`.
- README opening rewritten: what this is, status, quick start, the crates in three tiers. Every caveat and link is kept.
Differences from the brief's sketch. Both types have `as_bytes(&self) -> &[u8]` beside `to_bytes`, and a `LEN` constant, so most callers need not import `ParameterSet`. `Signature` keeps its bytes beside the decoded response. Nothing else differs.
What each trait does (hazard: an invalid value that exists). `Clone`: derived, of a valid value. `Debug`: written by hand, the set's name and the encoding in hex. `PartialEq`, `Eq`, `Hash`: written by hand over the encoding, because the field element's own `==` is not a comparison of values; a test holds that a value hashes as its bytes do. No `Default`, no `From`, no `TryFrom`, no public field, no public constructor but `from_bytes`.
The regression anchor (Ran, on the build VM at `2d17d41`; the commits after it change two documentation comments and the source digest, and at that later tree `op_counts.sh --check`, the doc builds, the doc tests and the op-count isolation check were run again and pass).
1. Count records. `op-counts.txt` and `negative-verdicts.tsv` differ from `1d1d05d` in the `# Sources` line only: every per-stage row is unchanged. `op_counts.sh --check` passed twice. The digest moved because `Cargo.toml`, `Cargo.lock` and files under `prism-verify` changed.
2. Tests. `cargo test --workspace --locked`: 210 passed, 0 failed, 2 ignored, in debug and in release (199 at `1d1d05d`; the eleven new are three in `entries_agree.rs`, four in the front crate's `values.rs` and its four doc tests). All 113 honest vectors are `Ok(())` through both entries.
3. Equivalence. `prism-verify/tests/support/entries.rs` runs `prism_verify::verify` and then the typed path (key, then signature, then verification) on the same bytes and fails unless: the typed path accepts exactly when `verify` accepts; if `PublicKey::from_bytes` succeeds, the two refusals are equal; if it fails, `verify` refuses too. The acceptance, identity-refusal and no-corpus tests call the verifier through it. Counts: 113 honest, all accepted by both; 2,724 negatives derived from the six primary vectors (the brief said 2,714; 2,724 is what the generator makes and what `negative-verdicts.tsv` holds at the three sets), none accepted, the key valid in 2,718 and both refusals equal in all; the 10 committed identity refusals, equal in all. Inputs where `PublicKey::from_bytes` fails: 104 over the four test files. Of those, 6 are the `key-zero` negative, 60 are built in `entries_agree.rs` (a faulty key with a faulty signature, four key faults by three signature faults at five sets), 4 a faulty key under a valid signature, and 34 are built by the no-corpus tests. The entries name different refusals on 17 of the 104: 15 of the 60 and 2 in the no-corpus tests, and every one is the byte-level `Length` for a signature of the wrong length against the typed path's `Canonical`, `Origin` or `Singular` for the key. That is what the rule predicts. No case outside the rule appeared.
   Not run: a key refused as `Basis` with a faulty signature, where the byte-level entry would name the signature's fault first. No such key is known (the search fails with probability about `2^-63`); this half is read from the order of the code.
4. Operation counts of the typed path. The reporter counts each honest vector through `PreparedKey::prepare`, `checked_response`, `verify_prepared` and `basis_hint` alone, and fails unless the three parts plus one search equal the byte-level total in every field. It holds on all 113. Expected (reviewer): lower by exactly one basis search. Result: exactly that. New record `docs/benchmarks/op-counts-typed.txt`, written and checked by `op_counts.sh` with the other two.
What the split shows. One basis search is 2 to 14 extension-field multiplications, 1 to 7 squarings and 2 to 8 residuosity tests over the 113 keys, against about 232,000 products for a verification at `p248` and 491,000 at `p500`. Keeping the index saves under one part in ten thousand. The key's construction is the search and one squaring; the signature's is 6 multiplications, 3 squarings, 3 inversions and 3 square roots on every vector. So the typed interface is worth having for what the types hold, and not for speed. Derived, not measured: the key's share of the `torsion` and `pairing` stages is in the order of 8% of a verification, which is what a key that kept its basis and pairing value could save; that is a later part's question and nothing of it is built.
Where the equivalence test lives, and why. The generator of the negatives and the builders of the no-corpus refusals are `prism-verify`'s test support. To run the real typed interface on those inputs, `prism-verify` takes `shekyl-prism` as a dev-dependency: a cycle through a dev edge, which Cargo allows, used by the integration tests only. The alternative was for the front crate to include the other crate's test files by path. Each input is verified once by each entry, so the corpus walk costs twice what it did and not three times.
Cost in CI (Ran, build VM, 16 cores, sum of the test binaries' own times). Workspace tests in debug: 146.9 s at `1d1d05d`, 154.8 s here. In release: 72.9 s before, and 125.2 s and 116.8 s in two runs here. `prism-verify`'s tests alone in debug: 91.9 s before, 98.0 s after; the nightly's mutants run that crate's tests in the same profile, and no nightly has run on this change. No new job. The lint job gains one step, `cargo doc` for two crates, 6 s on the VM. `cargo doc -p prism-verify` with warnings denied also builds, run by hand; CI does not run it until part 5. These are VM seconds and not runner minutes; CI's own figures are on the PR.
Isolation checks. `check_vectors_isolation.py`: the front crate is a library crate and may name the vectors crate only as a dev-dependency, and the vectors crate may not name the front crate; two planted cases added (9). `check_research_boundary.py`: the front crate declares no feature and the verifier in its build graph has the research feature off, with the reader shown to see the feature when requested. `check_op_count_isolation.py`: its graph rule already walked every member, the consumer now also fails on `shekyl_prism::hazmat::field::ops` and `hazmat::verify::stage` by default and names them with the feature, and two planted cases are added (21).
Not changed in the nightly: mutants still run on `prism-verify` and `prism-field`, and the front crate is not added to that list or to the fuzz targets.
CI's own steps (Ran, build VM at `2d17d41`, read from the workflow in the tree): 44 steps, 43 exit 0; the one that does not is the aarch64 job's assertion that the runner is aarch64, on an x86_64 host. The C-reference rebuild changed no vector and the native signer's tests pass. The fuzz crate compiles.
Reviewer's requests at `d5cb6cc` (2026-11-17), in this PR. (1) The signature's checks in a type inside `prism-verify`, as the key's are. Before, `checked_response` returned a plain `Response` with public fields and `verify_prepared` took any `Response`, with a documented "not specified" for an unchecked one; the sign rule and the model check are what make an accepted signature's bytes unique, so that was a hole in the low-level entry. Done: `CheckedResponse<L>`, one private field, made only by `checked_response`, required by `verify_prepared`; `shekyl_prism::Signature` wraps it. (2) One definition of each shared step. Before, `open` and `checked_response` each spelled out decode, sign rule and model check, and `accept` and `verify_prepared` each spelled out primality then relation, so the two entries could drift wherever the corpus had no witness. Done: `prepared::response_checks` is the signature's checks and `open` calls it after its length checks and the key's decoding; `prime_then` is primality followed by a relation and both entries end in it. Stop condition: a count that moves. Result (Ran, build VM, this commit's tree): none moved. `op_counts.sh --check` passes with all three records changed in their `# Sources` line only, so every per-stage row of the byte-level entry and every row of the split entry is what it was; 210 tests pass, 0 fail, 2 ignored, in debug and in release; the research-width test, the doc builds of the three crates with warnings denied, and the op-count and research isolation checks pass.
Why release test time rose more than debug (reviewer's question). The acceptance test binary runs its four tests on four threads, so its time is its slowest test. In debug that is the salt-bit test, about 55 s of hashing and Baillie–PSW that this part does not touch, and it hides the negatives walk, which doubled underneath it (acceptance: 57.0 s before, 55.4 s after). In release the negatives walk is the slowest and its doubling shows (26.9 s before, 39.2 and 44.3 s after); the identity and no-corpus tests doubled the same way. So the CPU cost rose in both profiles and the wall time mostly in release.
The brief's figure of 2,714 negatives was the reviewer's, carried from before twelve were added; 2,724 is right.
Not done: no set identifier, no tagged containers, no accept list; no `missing_docs` on the layer crates; no signer code; nothing of the key cached beyond the index.
Who: Rick ruled the design round and stated the release posture / reviewer wrote the brief / coding agent (Claude Code) built and ran / not yet reviewed.
Correction (2026-11-17). At the sentence above, the coefficient was still stored beside the bytes. Both were private and set together by the only constructor, `prepare`, so they could not disagree. The entry of this date stores the bytes alone and decodes the coefficient from them: it made one stored fact of two, and it did not fix a defect. The index remains the only cached fact, which is what "nothing of the key cached beyond the index" now describes.

### 2026-11-17 — A prepared key is its bytes and its basis index
Question: can `PreparedKey` stop storing the decoded coefficient beside the bytes, so the challenge and the relation cannot see two coefficients, without a per-stage count moving?
Expected: the coefficient is the decode of the stored bytes, and `verify_prepared` uses that one decode for both the challenge and the relation. The read does not call `KeyIdentity::decode` again: that function's singular test squares, and a second squaring would move the typed entry's cost. The checks stay in `prepare`. The basis index stays cached, because the search is the check a sender can lengthen. The byte-level entry still searches twice; that second search is part of its pinned cost, and `Opened` does not keep the index. The parameter set stays in the type by a marker: the bytes do not name it, and `prepare` checked them against the set. A key of coefficient 3 prepares, its coefficient compares `same` to a fresh decode, and its index is that coefficient's search. The per-stage rows of the three count records stay; the Sources digest moves because `prism-verify` changed.
Done: this commit. `cargo test --locked -p prism-verify --lib the_coefficient_is_the_bytes_and_the_index_is_that_search`. `scripts/op_counts.sh`, then `--check`.
Result: Ran. The unit test passed. `scripts/op_counts.sh` then `--check`: the three records change in the `# Sources` line only (digest `e8c838d4b047809a2e807cc6603a3e1dcb80619c3a7240aadfe3217f0f314ffd`). Every per-stage row and every typed-path row is unchanged, so the second read of the coefficient adds no counted field operation.
Conclusion: the coefficient is a function of the bytes. The index is the only cached fact. The set is part of the type.
Who: review of `4d05f0f` proposed the representation / coding agent (Grok, xAI, in Grok Build) implemented it / the unit test checked the invariant, and `op_counts.sh` checks the counts.

### 2026-11-17 — Where the tests live: a testkit, and no edge that points up
Question: PR #29 made `prism-verify` take `shekyl-prism` as a dev-dependency so its tests could run the typed interface on the negatives. Cargo allows that loop. Can it be removed with no test lost, no count moved and no source of the four library crates changed?
Ruling (Rick, 2026-11-17): the tests go in the best position, with no dependency loop, and available where they are needed.
Standing rule from this part. A test lives in the lowest crate that contains everything it exercises. Shared test inputs are a library, documented like one. Every dependency edge, dev edges included, points down. The order is `prism-field`, `prism-vectors`, `prism-isogeny`, `prism-verify`, `prism-testkit`, `shekyl-prism`, and `scripts/ci/check_no_upward_edge.py` holds it.
Why a crate of inputs cannot sit under the verifier. The builders use the verifier's own types (`Response`, `basis_hint`, `ChallengeScalar`, `canonical_sign`), so `prism-verify` cannot take them as a dev-dependency either: that is the same loop one level down. The loop goes away only when the tests that need the builders sit above the verifier.
Done.
- `prism-testkit`, a new unpublished member in the supporting tier, with `deny(missing_docs)` and `forbid(unsafe_code)`. It holds what was `prism-verify/tests/support/` apart from the rule of the two entries. Public API: `negatives::<L>(text) -> Vec<Case>` and `Case { name, key, message, signature, allowed }`; `identity_response::<L>(coefficient, message, form) -> IdentityResponse<L>`, `Form { NegatedQ, Difference }` with `ALL`, `name`, `allowed`, `first_prime_salt_counter`, `salt_of` (also as the module `identity`); the module `refusal_vectors` with `Row`, `rows()`, `file()`; `vector::<L>(text)`, `set(text)`, `primary()`, and `files`, which is `prism_vectors::corpus::files` re-exported; `error_of(Verdict) -> VerifyError`. No `#[allow(dead_code)]` is left: every item is used or public. One doc test derives the negatives of `s5_lvl1.txt` and counts them, 326. The name is the brief's.
- It builds inputs and does not decide verdicts. The expected refusal of an input is data the input carries (`Case::allowed`, `Form::allowed`), and the crate documentation says so.
- Moved to `shekyl-prism/tests/`, which takes the testkit as a dev-dependency: `support/entries.rs` (the rule), `acceptance.rs` (the two walks), `entries_agree.rs`, `no_corpus_refusals.rs`, and of `identity_refusals.rs` the one test that verifies. Pinned counts are as they were: 113; 2,724 with 6 keys refused; 10; 12 inputs and 3 different at each of five sets. The four test files still include `support/entries.rs` by `#[path]`, inside the one crate, and that file keeps four `#[allow(dead_code)]`: each test binary uses a different part of it.
- Moved to `prism-testkit/tests/refusal_vectors.rs`, by the rule: four tests that call no verifier and hold built data to committed data (`the_file_is_what_the_builder_renders`, `the_reader_returns_the_builders_rows`, `every_set_has_each_case_once_with_its_stated_verdict`, `the_committed_refusal_vectors_are_the_counted_negatives`). Their lowest crate is the testkit.
- Kept in `prism-verify`, in a new `tests/committed.rs`: `one_bit_salt_mutations_split_between_composite_and_prime`, which needs the verifier's hash and the vectors and nothing else, and two new tests, `verify_accepts_every_committed_honest_signature` (113) and `verify_returns_the_pinned_error_on_the_committed_identity_refusals` (10 rows, `verify_set`). The errors of the two cases are stated in the test and not read through the testkit's `error_of`. The file reads vectors through `prism_vectors::corpus::Vector` directly. One two-line function is the same in this file and in the testkit: `set`, which gives a vector's level label to `prism_verify::CommittedSet::from_label`. It could not move to `prism-vectors`, which does not know the verifier's `CommittedSet` (the label of a set is the verifier's, ledger O12), and it could not move into `prism-verify/src`, which this part does not change and which should not carry a reader of vector files (D14). The reader is `Vector::level` and the mapping is `from_label`; each has one definition, and what is repeated is the call of one on the other.
- `prism-verify` drops the `shekyl-prism` dev-dependency. No manifest has an edge that points up.
- The three tools are examples of `prism-testkit` and use it as a dependency, with no `#[path]`: `op_counts`, `verify_once`, `identity_refusals`. One home, and the testkit rather than `prism-bench` because all three exist to use the builders and the bench crate carries the one `unsafe` exception of the workspace. `scripts/op_counts.sh`, `scripts/peak_heap.sh` and `docs/BENCHMARKING.md` name the new package. The count reporter has `required-features = ["prism-verify/op-count"]`: a default build skips it, the feature is still enabled by no manifest, and `check_op_count_isolation.py` now requires that line (five more planted cases, 26).
What each crate's own test run now holds (the brief's 3.3; `cargo test --workspace --locked -- --list`, build VM).
- `prism-field`: 18 unit tests, 2 in `tests/square.rs`. Unchanged.
- `prism-vectors`: 22 unit tests. Unchanged.
- `prism-isogeny`: 40 unit tests (one ignored), 3 in `tests/chain_kat.rs`. Unchanged.
- `prism-verify`: 63 unit tests and 6 in its binaries, unchanged; `no_corpus_curves.rs` 12 and `no_corpus_field.rs` 6, unchanged; `committed.rs` 3. `cargo test -p prism-verify --locked` passes with the front crate and the testkit not built.
- `prism-testkit`: 4 in `tests/refusal_vectors.rs`, 1 doc test.
- `shekyl-prism`: `acceptance.rs` 2, `entries_agree.rs` 3, `identity_refusals.rs` 1, `no_corpus_refusals.rs` 18, `values.rs` 4, 4 doc tests.
- `prism-signer` 2 and 1 ignored, `prism-compare` 1, unchanged.
The regression anchor (Ran, build VM, 16 cores, at the tree of `257b4bb`; the commit after it changes the nightly workflow and one row of the CI design).
1. Count records. `sh scripts/op_counts.sh --check` passes. `op-counts.txt`, `negative-verdicts.tsv` and `op-counts-typed.txt` differ from `20d37ab` in the `# Sources` line only. The digest now covers `prism-testkit` as well as the three verifier crates, the vectors crate with its data, and the three files that pin dependencies: the testkit's generator decides which negatives there are, and its example is the reporter, so a change to either is a change to what was counted.
2. Nothing lost. Test names listed before and after: 213 at `20d37ab`, 216 here. Every name before is present after. Five moved to another binary (the four to the testkit and the salt split to `committed.rs`); the rest of the moved tests keep their binary's name in their new crate. Three are new: the two of `committed.rs` and the testkit's doc test. `cargo test --workspace --locked`: 214 passed, 0 failed, 2 ignored, in debug and in release (211 and 2 before).
3. The refusal file. `cargo run --release --locked -p prism-testkit --example identity_refusals` equals the committed file byte for byte. Against the file at `20d37ab` one line differs, the second line of the header, which names the command that writes the file and so names the tool's new package. No row differs. `prism-vectors/data.sha256` has the one changed digest.
4. Sources. No file under `prism-verify/src`, `prism-isogeny/src`, `prism-field/src` or `shekyl-prism/src` changed. That leaves one stale comment: `prism-verify/src/prepared.rs` still says `tests/support/entries.rs` holds the rule; the file is now `shekyl-prism/tests/support/entries.rs`. The brief asked for every such comment to be updated and for no source change in one sentence each; the comment was left and raised with Rick.
5. No new external dependency. `Cargo.lock` gains the one workspace package.
6. Equivalence, counted again. Inputs where `PublicKey::from_bytes` fails: 104 before and 104 after; the entries name different refusals on 17 of them, before and after.
The no-upward-edge check (Ran). Self-test: 11 planted manifests refused, and the graph reader sees a dev edge. On the manifest of `prism-verify` as PR #29 merged it, the check says: `prism-verify names shekyl-prism under [dev-dependencies]: that edge points up`. On this tree it prints what each crate names and passes. The research check holds the testkit to no feature table and a verifier without the research feature. The vectors check is unchanged: the testkit is not a library crate and takes the vectors crate normally, as the bench does.
Nightly. `cargo mutants -p prism-verify -p prism-field` ran each mutant against the tests of those two packages (its log at `20d37ab` shows `cargo test --package=prism-field --package=prism-verify`). The tests that kill most verifier mutants are now in the testkit and the front crate, so the job passes `--test-package` for `prism-field`, `prism-verify`, `prism-testkit` and `shekyl-prism` (supported by the pinned 27.1.0, read from its `--help`). That the flag took effect was read from a mutant's log on the build VM at this tree: `cargo test --package=prism-field --package=prism-testkit --package=prism-verify --package=shekyl-prism`, and a missed mutant's log runs through the doc tests of all four. The shard flags are unchanged, so shard k holds the same mutants. A dispatch input `mutants_shard` runs one shard and no other job, and the job prints the tool's last lines to its log, because a step summary cannot be read back.
Mutation shard (Ran). Shard 0 of 8, the same flags apart from `--test-package`, so the same 105 mutants. Before, at `20d37ab`, on the build VM: 105 tested, 54 caught, 20 missed, 31 unviable, no timeout. After, at `e39ad53`, dispatched on a GitHub runner (run 44122458728): 105 tested, 54 caught, 20 missed, 31 unviable. The 20 missed are the same 20, line for line. The caught figure did not drop, so the move lost no mutation coverage on this shard. Time on the runner: 50 min 26 s of the 90-minute limit; the scheduled nightly of the same day ran shard 0 at `20d37ab` in 52 min 0 s. The other seven shards were not dispatched. The figures before are from the VM because the nightly wrote them to a step summary only; from this part on they are in the job's log.
Coverage (Ran, build VM, `cargo llvm-cov --workspace --locked --summary-only`, pinned 0.9.1). Every source file listed at `20d37ab` has the same region and line figures here. Five files are added, the testkit's. Lines covered: 85.00% before, 85.69% after; the rise is the testkit's files and nothing else.
Time (Ran). CI's test jobs, step times on the runners, at `20d37ab` and at `aa01a94`: x86_64 debug 95 s then 165 s, release 86 s then 150 s; aarch64 debug 106 s then 133 s, release 107 s then 132 s. The x86_64 runner gave 77 s and 75 s for the same steps at `91a88e9`, the tree `20d37ab` merges, so the same steps on the same sources differ by about 20 s from one x86_64 runner to another. On the build VM, sum of the test binaries' own times: debug 145 s before and 215 s after, release 115 s before and 155 s after; the after figures were taken while a coverage run used the same machine. Where it goes: `prism-verify/tests/committed.rs` is a new binary of 56 s in debug and 26 s in release. Before, the salt-mutation split ran beside the two walks inside `acceptance.rs` and the binary took as long as its slowest test. Now the split and the new direct walk of the 113 are one binary and the two walks through both entries are another, and Cargo runs binaries one after another. The testkit's four tests add 9 s in debug and its doc test 12 s in release. This is the price of `cargo test -p prism-verify` proving something by itself. No test does more work than it did, apart from the 113 honest vectors, which `verify` now walks once more.
Review of the PR (Copilot, 2026-11-17). The new check read a dependency's table key, so a rename inherited from `[workspace.dependencies]` hid the package, and `cargo tree` resolved for the host only, so the same edge in a table for another platform was not in the graph. Valid. Both edge checks now resolve the alias through the root manifest and ask for every target; each self-test plants the case (12 and 10). `check_vectors_isolation.py` had the same reader and the same gap.
Not run: the seven other mutation shards; CI's own steps on the build VM (the workflow itself ran on the PR and passed, 16 jobs, at `aa01a94` and at `2995658`).
Not done: no set identifier, no tagged containers, no accept list; no `missing_docs` on the layer crates; no change to what is tested.
Who: Rick ruled / reviewer wrote the brief / coding agent (Claude Code) built and ran / Copilot's review found the gap in the edge check / not yet reviewed by the reviewer.
Correction to "Mutation shard" above (2026-11-17, later, from the same shard run on the build VM at both trees). (1) Figures: the VM run at this tree also gives 54 caught, 20 missed, 31 unviable, and its missed list equals the one at `20d37ab` by `diff`. (2) Time: the runner figures above compare two different runners and hide a real rise. On the VM a mutant that no test kills took 89 to 99 s of tests at `20d37ab` and 174 to 186 s here, because its run now includes the front crate's tests (`acceptance` 46 s, `values` 25 s, `no_corpus_refusals` 15 s) and the testkit's. The whole shard took 50 min before and 88 min after on the VM; the first 18 minutes of the second ran beside the first, so 88 overstates it. Today's scheduled nightly at `20d37ab` ran its eight shards in 27 to 57 minutes on runners. Whether the slowest stays under 90 minutes after this change is not established by one dispatched shard of 50 minutes. (3) The tool's unmutated baseline runs the tests of the two mutated packages only (68 s on the VM) and each mutant's time limit is five times that by default, while a mutant's run over four packages is about two and a half times the baseline; on the runner the limit was 159 s against 79 s used. The job now passes `--timeout-multiplier 12`. No mutant timed out in any run here.

### 2026-11-17 — The set identifier, tagged containers and the accept list
Question: The typed interface serves a caller that names the prime in its source. Can a caller that learns the prime from the bytes be served, with the consumer's choice of primes a required argument, without touching the byte-level entry, the transcript or the three layer crates?
Rulings in force: a parameter set is a prime, all five are first-class, and which a consumer accepts is its policy (S3 as amended, 2026-11-16); the identifier is in the containers and in the message the caller supplies, and the transcript does not change (P4 as amended, 2026-11-14); the accept list is required, with no default and no "all", `SetId` is `(e, f)`, and the tagged container is `SetId ‖ bare` (L5).
Done, all in the front crate `shekyl-prism`.
- `SetId`: `(e, f)` of `p = f·2^e − 1`, `e` then `f`, each a little-endian `u16`, four bytes. `SetId::of::<S>()`, `from_bytes([u8; 4]) -> Result<SetId, UnknownSetId>` (the error carries the `e` and `f` read), `to_bytes`, `e`, `f`, `name`, `tagged_public_key_len`, `tagged_signature_len`, `LEN`. The values are `ParameterSet::E` and `ParameterSet::COFACTOR` of each set, checked at compile time to fit two bytes; there is no second table in code. `of` is evaluated at compile time, so a type that implements `ParameterSet` and is not one of the five does not compile there.
- How it relates to `prism_verify::Set`: a `SetId` holds a `Set` and nothing else. It is that value with the encoding added and `Set::ALL` and `FromStr` taken away. `Set` could not be re-exported as the interface's name because it carries the list of all sets. There is no public conversion from `Set` to `SetId`, since `Set::ALL.map(..)` would then be a one-line "all" through the low-level tier; and none the other way, which would put a type with no promise of stability in an interface signature. No code of `prism-verify` is changed.
- `AcceptList::new(&[SetId]) -> Result<AcceptList, EmptyAcceptList>` and `contains`. An empty list is refused. A set written twice is in the list once and the order written does not matter: two lists are equal exactly when they accept the same sets. No `Default`, no `all`, no `From`, no `FromIterator`; four `compile_fail` doc tests hold that, and one holds that `SetId::ALL` does not exist.
- Tagged containers: `PublicKey::<S>::{TAGGED_LEN, to_tagged, from_tagged}` and the same on `Signature<S>`. `from_tagged` refuses, before any check of the bare bytes, an input under four bytes, an identifier that names no set, and an identifier of a set other than `S`.
- `verify_tagged(accept, public_key, message, signature) -> Result<SetId, TaggedError>`, with the signature of the brief. `TaggedError` is `TooShort { container, len }`, `UnknownSet { container, id }`, `Mismatch { public_key, signature }`, `WrongSet { expected, found }` (the typed readers alone), `NotAccepted(SetId)` and `Verify(VerifyError)`. `VerifyError` is unchanged. After the tag layer the bare parts go to `prism_verify::verify_set`, which is `verify::<S>` at that set.
- Differs from the brief: nothing that was fixed. Added beyond it: `Container` (which input an error is about), `WrongSet` for the typed readers, the two tagged lengths on `SetId`, and within "too short" the key is reported before the signature.
- A run-time key or signature value was not needed and was not added.
Tests (Ran, build VM, at the tree of `7fc01cd`). `cargo test --workspace --locked`: 239 passed, 0 failed, 2 ignored, debug and release; 241 names listed, against 216 before. The 25 new: 12 in `shekyl-prism/tests/tagged.rs`, 2 unit tests of `SetId`, 11 doc tests. Every name listed before is listed after.
1. The count records. `sh scripts/op_counts.sh --check` passes, twice. The three records differ from `ae369f8` in the `# Sources` line only. No code under the digest's paths changed; one comment did (next line).
2. Tagged equals bare. `shekyl-prism/tests/support/entries.rs` runs `verify_tagged` on every input it is given, and the pinned counts of the tests that go through it are as they were: 113 honest accepted; 2,724 negatives; 10 committed identity refusals; the refusals built without a signer at all five sets.
3. Ordered pairs of sets: 25, with a list of the two and with a list of all five. 20 refused as `Mismatch` naming both; the 5 equal pairs pass the tag layer.
4. A tag over another set's bytes: 20 pairs, for the key, for the signature and for both, all `Length`. The six honest primary vectors, each under the four other identifiers (24 inputs), all `Length`.
5. The list: for each set, a list of the other four and each list of one other set refuse it as `NotAccepted`; a list of it alone and a list of all five do not refuse at the tag layer. An empty list is `Err(EmptyAcceptList)`.
6. Identifiers that name nothing: 37 (all zero, all `0xff`, and for each set `e` and `f` swapped, `e + 1`, `e − 1` and its `e` with each of the four other `f`), on the key and on the signature and through both typed readers, each refused with the pair read.
7. Truncation: lengths 0 to 3, key and signature, at five sets (40 inputs), and through the typed readers.
8. The order, with two faults at once: both inputs short names the key; a short signature with a key that names nothing is `TooShort`, at each of the four lengths; two identifiers that name nothing names the key's; a key of a built set with a signature that names nothing is `UnknownSet` for the signature; a mismatch with neither set in the list is `Mismatch`; a set not in the list with bare bytes of another set's length, or none, is `NotAccepted`, and the same bytes with the set in the list are `Length`.
9. Zero field operations. `shekyl-prism/tests/tag_layer_counts.rs`, linted by the counter's clippy pass and built with `--features prism-verify/op-count`: 18 tag-layer refusals built over an honest `p248` key and signature (eight truncations, two unknown identifiers, a mismatch, the whole honest input under a list without its set, six through the typed readers) each count 0. Two controls on the same bytes count: accepted, 231,868 operations; refused by the verifier as `Composite`, 21. The test requires the feature in the manifest, a plain `cargo test` skips it, the `op-counts` job runs it, and `check_op_count_isolation.py` holds the `required-features` line (29 planted manifests refused).
10. Lengths name the set: the five bare key lengths are pairwise different and so are the five bare signature lengths.
Also: tagged bytes read and written again are the same bytes, on the six primary vectors, and one byte more is `Length`; each typed reader at each of five sets refuses the four other identifiers as `WrongSet` before the bare bytes.
The stale comment. `prism-verify/src/prepared.rs` named `tests/support/entries.rs` as the file that holds the rule of the two entries; since part 3b that file is `shekyl-prism/tests/support/entries.rs`. Part 3b left it and raised it, because that brief also asked for no source change. The review of this PR recommended fixing it here and Rick passed the review on, so it is fixed: one comment, two lines. It is the only change under `prism-field`, `prism-isogeny` or `prism-verify`, and it is why the digest line moved.
Retagging. The identifier is not in the transcript. What refuses a key and signature of one set under another identifier is the length (tests 4 and 10). A set added with a repeated length makes test 10 fail and reopens the transcript question; that is ledger O16 and is stated in `docs/VERIFIER_SPEC.md`.
The CI job `accept-list` checks that accept vectors have recorded verdicts and is not this list. It is renamed `accept-verdicts`. The ruleset on `dev` requires `ci-pass` alone, so no required check name changed.
CI jobs' own steps (Ran, build VM): every step of every job passes but the aarch64 job's check of the machine, which cannot pass on x86_64. Time was not taken: a mutation shard was running beside it.
Mutation shard 3 after part 3b (Ran, runner, run 44147997279 at `e9b8739`, the head of PR #30): 104 mutants, 58 caught, 20 missed, 26 unviable, no timeout, 63 min 23 s of the 90-minute limit, with the time limit of a mutant set to 447 s by `--timeout-multiplier 12`. The scheduled nightly at `20d37ab`, before the move, ran shard 3 in 57 min 7 s. Shards 0 and 3 are the two run after the move (50 and 63 minutes); neither is within ten minutes of the limit. The caught figure of shard 3 before the move was not in the nightly's log, so the same shard was run at `20d37ab` on the build VM.
Shard 3 before the move (Ran, build VM, beside this part's test passes for most of its 86 minutes, so its time is not a figure): 104 mutants, 56 caught, 20 missed, 25 unviable, 3 timeouts. The 20 missed are the same 20 as after the move, by `diff`. The three timeouts are in `prism-verify/src/prime/mod.rs` (`partial_cmp -> None` at 77:9, `>>` to `<<` in `shr1` at 200:50, `||` to `&&` in `add_mod` at 211:18). Each was run again alone on the quiet VM and each ran to the time limit of 482 s again: before the move those three mutants hang the two packages' tests, and are neither caught nor missed. After the move the runner reports no timeout and 58 caught, 26 unviable. So the caught figure did not drop at the move (56, then 58), and the three that hung no longer do; which of the 58 and 26 they became was not read, since the job logs the last 80 lines of the tool's output. The nightly reports the tool's exit code and does not fail on it, which is why a timeout before the move did not show as a red shard.
Mutation shard 3 at this part (Ran, runner, run 44169412575 at `1c006c5`): 104 mutants, 58 caught, 20 missed, 26 unviable, no timeout, 70 min 7 s of the 90-minute limit; time limit of a mutant 451 s. The 20 missed are the same 20, by `diff`. A mutant that no test kills took 96 to 269 s of tests after part 3b and 111 to 294 s here: the tagged entry now runs once more on every input of the shared helper. Shard 3 is 7 minutes slower for it and 20 minutes clear of the limit. The other seven shards were not dispatched; the first scheduled nightly after the merge gives all eight.
CI on the head (Ran, run 44171122541 at `cb33598`): 16 jobs, all pass. The new counted step took 6 s on the x86_64 runner and 5 s on aarch64. Test steps: x86_64 105 s debug and 102 s release; aarch64 151 s and 145 s. At the head of PR #30 they were 165 and 150, and 133 and 132, on other runners; the x86_64 pair being faster here with more tests says the runners differ by more than this part adds.
Not covered: the nightly mutates `prism-verify` and `prism-field`. The tag layer is in `shekyl-prism/src` and no mutant of it is made. The review recommends adding it as its own change after this merges.
Who: Rick ruled (the brief of 2026-11-17) / agent implemented.
Correction (2026-11-17, structure, `b0dee9c`). The review of the structure asked for the repeated lists of the five sets to go. `parameters` is the one match from a `Set` to `(e, f)` and the two bare lengths, each taken from `ParameterSet`. `built` searches `Set::ALL`, so a set added to that list is an identifier once the match names it. `SetId` orders by that pair and then the set, which agrees with `Eq`. `AcceptList` stores a `BTreeSet` of them: two lists are equal when they hold the same sets, and `Debug` prints that order without a sort in the constructor. The entry's behavior is unchanged. Tests (Ran): `cargo test -p shekyl-prism --lib --locked -- set_id`, `cargo test -p shekyl-prism --doc --locked` and `cargo test -p shekyl-prism --test tagged --locked` passed. Fmt and the three clippy passes CI runs passed.
Who: the code-quality review proposed the shape / coding agent implemented / the tests above.

## 2026-11-18 — Mutation coverage of the front crate, and a nightly that keeps what the tool found

Question. Does a test fail when the accept-list check, the mismatch check, the unknown-identifier check or a typed reader's wrong-set check is removed? And what does the mutation job find as a whole, which its 80-line tail never showed?
Change. A CI change and two tests; no source file of any crate changes. `mutants-front` mutates `shekyl-prism` against its own tests. `mutants` goes from eight shards to sixteen. Each shard uploads the tool's output directory and prints the four counts and its whole missed and timeout lists; `mutants-summary` merges the shards' lists by job and by file (`scripts/ci/mutants_report.py`). A shard is red when the tool did not test its mutants; missed mutants and timeouts stay report-only. `docs/PRISM_CI_DESIGN.md` has the jobs, the shard rule, what is kept and what is red.
Exit codes (Ran: read from `book/src/exit-codes.md` and `src/exit_code.rs` of cargo-mutants at the tag `v27.1.0`). 0 every mutant caught, 1 usage error, 2 mutants missed, 3 tests timed out, 4 the unmutated baseline fails or hangs, 5 and 6 errors of the diff filter, 70 internal error. 0, 2 and 3 pass; every other code is red, and so is a code not in that list.
Exit codes seen (Ran). On the build VM, 27.1.0 returned 1 for `--shard 99/16` and for `--shard 3/2`, leaving no output directory, and 4 for an unmutated tree with a failing test, leaving empty lists; `mutants_report.py verdict` failed on each. On a runner, a dispatch with `mutants_shard=99` (run 44243686079) gave a red `mutants (99/16)`, a kept `shard.json` with exit 1, the summary line "cargo-mutants exit 1: usage error", and no issue, since a dispatch reports only when asked. Codes 2 and 3 are those of the shards of the full runs. 5, 6 and 70 were not produced.
Front crate (Ran, build VM at `4a1ca05`, then runners). 107 mutants. First run: 71 caught, 7 missed, 29 unviable, no timeout. The seven: the body of `TaggedError::source` replaced by `None` and each of its two arms deleted; and the `Display` bodies of `EmptyAcceptList`, `UnknownSetId`, `Container` and `TaggedError`, each replaced by a body that writes nothing. None is equivalent: a caller walking the error chain, or an operator reading the reason for a refusal, sees the difference. Two tests were added to `shekyl-prism/tests/tagged.rs`. `an_error_names_the_error_under_it_and_only_where_there_is_one` kills the three of `source`. `every_refusal_says_what_was_refused_and_carries_what_it_read` kills the four of `Display`. After them (runners, run 44228767682 at `8a21922`): 78 caught, 0 missed, 0 timeout, 29 unviable.
The four checks (Ran, from the kept lists). Accept list: `delete !` at the check in `verify_tagged`, and `AcceptList::contains` replaced by `true` and by `false`, all caught. Mismatch: `!=` to `==` in `verify_tagged`, caught. Typed readers' wrong set: `!=` to `==` in `bare_of` and its three replaced bodies, caught. Unknown identifier: the tool makes one mutant of `named` (`Ok(Default::default())`), and it does not compile because `SetId` has no default, so that function has no viable mutant. The check is `SetId::from_bytes`, whose lookup `built` has two viable mutants (`<` to `<=`, `&&` to `||`), both caught; the six replaced bodies of `split` are caught too.
Test order (Ran). Cargo runs the front crate's test binaries in name order and stops after the first that fails. `acceptance` is first and walks the corpus, and it is what killed the accept-list mutant: a caught mutant took a median of 105 s on the VM against 137 s for a missed one. Nothing was renamed or filtered; the job is sized for that cost.
Shard counts (Ran). Front crate: one shard of four took 14 min for 27 mutants (run 44204355393), so two shards were chosen. They took 33 min 2 s and 19 min 17 s in run 44228767682, and 32 min 45 s and 29 min 32 s in run 44208264477. Layer crates at twelve shards (run 44208264477 at `85f165a`): 34 min 49 s to 61 min 11 s, the slowest over the 60 minutes the job is sized for. The runners differ: the unmutated baseline took 37 to 69 s across the twelve, and a shard's time follows it. The kept time of each mutant, scaled to the slowest baseline and dealt again round-robin, gives a worst shard of 71 min of mutants at twelve, 66 at fourteen and 53 at sixteen (Derived). At sixteen (run 44228767682): 23 min 54 s to 52 min 18 s, baselines 38 to 69 s.
Layer crates, the whole list (Ran, run 44228767682; the merged lists of run 44208264477 at twelve shards are the same, by `diff`). 835 mutants: 454 caught, 147 missed, 6 timeout, 228 unviable. Missed by file: `prism-verify/src/bin/even_basis.rs` 28, `challenge.rs` 25, `prime/mod.rs` 20, `prism-field/src/ops.rs` 20, `bin/degree_check.rs` 12, `bin/verify_bytes.rs` 8, `bin/s5_vector.rs` 5, `relation.rs` 5, `accept.rs` 4, `set.rs` 4, `stage.rs` 4, `bin/s5_challenge.rs` 3, `prism-field/src/width.rs` 2, `research.rs` 2, and one each in `prism-field/src/lib.rs`, `prism-field/src/tally.rs`, `basis.rs`, `mark.rs` and `prepared.rs`. The five tool binaries hold 56 of the 147. The list is not triaged here.
Against the last scheduled nightly (run 44118707975 at `20d37ab`, eight shards). Its per-shard figures were written to step summaries, which cannot be read back, and its log had no tail yet. Two of its shards are known from later runs at eight (entries above): shard 0 with 54 caught, 20 missed, 31 unviable, and shard 3 with 58, 20 and 26. The kept outcome of each of the 835 mutants, dealt again round-robin by eight in the tool's list order, gives those two shards exactly (Derived), and for the eight in order 20, 21, 19, 20, 19, 16, 14 and 18 missed: 147, with the six timeouts in shards 2, 4, 5 (two) and 7 (two). So eight shards of 20 would have been 160, and the whole is 147 because the other six shards hold fewer; no timeout falls in the two shards that were seen without one.
Timeouts (Ran). Six, the same six in both full runs: `prism-field/src/lib.rs` `Cofactor::value` replaced by 0 and `||` to `&&` in `is_odd_prime`; `prism-verify/src/prime/mod.rs` `Nat::is_zero` replaced by `false`, `+` to `*` in `bit_len`, `+` to `*` in `shr1`, and `<` to `>` in `rem`. Each ran to the limit the tool set, twelve times the baseline's test time (about 300 to 500 s by runner). The three that timed out in shard 3 before the test move (`partial_cmp` replaced by `None`, `>>` to `<<` in `shr1`, `||` to `&&` in `add_mod`) are all caught now. Whether a timeout is red is not ruled; it is report-only.
Coverage (Ran). In run 44208264477 the `coverage` job was cancelled at its 30-minute limit inside the front crate's `acceptance` test. Instrumented, the workspace's tests took 45 min 13 s on the build VM at `85f165a` and passed, `acceptance` 20 min 42 s of it: the walk verifies each input through three entries since the tagged one was added. The scheduled run before that took 15 min. The limit is now 120 minutes and no test changed; in run 44228767682 the job took 37 min 38 s. `big-endian` took 33 min 42 s and 31 min 0 s of its 90.
Runner minutes of the nightly (Ran, sum of the jobs' run times). Before, run 44118707975: 482, of which mutants 360. After, run 44228767682: 797, of which the layer mutants 595, the front crate's 52, coverage 38.
Kept (Ran). One downloaded shard artifact holds `caught.txt`, `missed.txt`, `timeout.txt`, `unviable.txt`, `mutants.json`, `outcomes.json`, `shard.json`, and a diff and a test log for each mutant; a front-crate shard's is 118 kB, and the sixteen layer shards' are 225 to 394 kB. Shard artifacts are kept 30 days, the merged lists (`missed-mutants`) 90.
One shard alone: a dispatch with `mutants_shard` (0 to 15) or `mutants_front_shard` (0 or 1) runs that shard and `mutants-summary`, which then says how many shards it has.
Not done: a first full run at `2eb0ab6` (run 44206794951) was cancelled after about twenty minutes, when the review asked for the `Display` test, so that every figure is at one tree. Nothing of it is used.
Who: Rick ruled (the brief of 2026-11-17, and the review's points on the `Display` test, sixteen shards and the coverage limit) / agent implemented / the runs above.
Correction (2026-11-18, structure). The review asked for one procedure, one finished-shard predicate, and a dispatch the other jobs do not each name. `mutants` and `mutants-front` call `.github/workflows/mutants-shard.yml`. The shard counts are `MUTANT_JOBS` in `scripts/ci/mutants_report.py`, and `plan` is what the nightly asks for the indexes. `only` empty runs the nightly; `only` set to one job runs that job and the summary; `shard` selects one index of it. `gather` uses `verdict`: a present shard that fails it is named, left out of the figures, and fails the summary. An absent shard is named and does not, by itself. `missed-mutants` is uploaded only from a full run whose every shard was present and accepted. The source test reads `source` off the value, and the match is exhaustive, so a new variant does not compile until it says whether it carries an error. Tests (Ran): `cargo test -p shekyl-prism --test tagged --locked` passed, 14 tests. `cargo fmt --all --check`, the fuzz manifest's fmt check, and the three clippy passes CI runs passed. `mutants_report.py --selftest`, `check_action_pins.py`, and `actionlint` on the two workflows passed.
Who: the code-quality review proposed the shape / coding agent implemented.
Correction (2026-11-18, review findings). Three findings of the automated review were valid. (1) A shard that reached the job's 90-minute limit was cancelled with nothing kept: the tool's step now stops at 80 minutes. (2) The report, upload and verdict steps were skipped for a shard cancelled while the tool ran: they now run whenever the tool was started. (3) A `mutants.json` cut short raised in the verdict and stopped the summary of every shard, and an unreadable `shard.json` did the same: each now rejects its own shard and the others are summed. Ran: the front-crate job alone through the shared shard workflow at `d316102` (run 44252352442) gave 107 mutants, 78 caught, 0 missed, 0 timeout, 29 unviable, and wrote no merged lists, being a partial run. A dispatch with `only=mutants shard=99` was refused in the `dispatch` job (run 44252267305). One front-crate shard at `796b3af`, cancelled by hand five and a half minutes in (run 44254806547), uploaded its output: `shard.json` with exit -1 and lists holding the six mutants it had finished; `mutants-summary` then failed, naming a shard that did not test its mutants. The 80-minute stop was not produced on a runner: no shard runs that long.
Who: the automated review found / agent verified, fixed and ran the checks above.

## 2026-11-18 — Mutant triage T1: the shipped verifier's 38 missed mutants and 6 timeouts

Question. Run 44228767682 left 147 missed mutants and 6 timeouts in `prism-verify` and `prism-field`. Of those, 38 missed and all 6 timeouts are in code the verifier ships (eight files). For each: is a test missing, is the code written so that the mutant need not exist, or does the mutant change nothing?
Rule (the brief of 2026-11-18). Each ends as (1) a test that states a property and kills it, (2) a change after which it does not exist, or (3) a reason in `docs/lab/MUTANTS.toml` that it cannot be killed. None is excluded from the tool.

Disposition, all 44 (line numbers are those of `8a21922`):

| File | Mutant | Rule | Test, change or reason |
| --- | --- | --- | --- |
| `prime/mod.rs` | `miller_rabin_base2 -> true` | 1 | `each_half_refuses_a_composite_the_other_passes_and_the_sieve_does_not_see` |
| `prime/mod.rs` | `is_perfect_square`: whole body `false`; `-` to `+`, `-` to `/`; `&` to `^`, `&` to `\|`; `delete !` three times; `&&` to `\|\|`; `>=` to `<` (10) | 2 | the function is removed; `a_perfect_square_is_refused_by_the_lucas_half` holds what replaces it |
| `prime/mod.rs` | `rem`: `<` to `<=`, `<` to `==` (2), and `<` to `>` (timeout) | 2 | the early return is removed; `the_remainder_is_u128s_on_both_sides_of_the_modulus` |
| `prime/mod.rs` | `selfridge_discriminant`: `>` to `>=` | 2 | the sequence is written from its index; `the_discriminant_is_the_first_of_the_sequence_with_symbol_minus_one` |
| `prime/mod.rs` | `to_le_bytes`: `>` to `>=` | 1 | `the_bytes_of_an_integer_drop_its_high_zeros_and_zero_keeps_one` |
| `prime/mod.rs` | `Debug for Nat`: body, and `!=` to `==` (2) | 1 | `an_integer_prints_as_big_endian_hex` |
| `prime/mod.rs` | `sub_mod`: `<` to `<=` | 3 | at `self == rhs` both branches give zero |
| `prime/mod.rs` | `rem_u32`: `\|` to `^` | 3 | the operands share no set bit |
| `prime/mod.rs` | `jacobi`: `<` to `<=` | 3 | differs at `a == 0`, whose symbol is `Zero`, and `Zero` negated is `Zero` |
| `prime/mod.rs` | `is_zero -> false` (timeout) | 2 | every loop is counted; the mutant is caught |
| `prime/mod.rs` | `shr1`: `+` to `*` (timeout) | 2 | every loop is counted; the mutant is caught |
| `prime/mod.rs` | `bit_len`: `+` to `*` (timeout) | 3 | not a hang: right and up to 64 times as slow; ten tests fail on it when run alone |
| `relation.rs` | `order_e -> true`; `&&` to `\|\|` in `order_e` (2) | 1 | `a_signature_whose_points_are_not_a_basis_of_the_torsion_is_refused_as_kernel` |
| `relation.rs` | `\|\|` to `&&` in `relate_with`, three places (3) | 2 | one predicate `basis_e` for both pairs; its own mutants are caught by the same test |
| `accept.rs` | `same_x`: `&&` to `\|\|` twice, `\|\|` to `&&` (3) | 1 | `two_x_only_points_are_the_same_up_to_scale_and_the_null_pair_is_none` |
| `accept.rs` | `Doublings::times`: `>` to `>=` | 2 | the length comparison is gone: a set bit the table lacks sends the scalar to the ladder |
| `set.rs` | `Set::salt_len` and `CommittedSet::salt_len`, each `0` and `1` (4) | 1 | `the_salt_length_is_the_exponent_rounded_up_to_128_bits` |
| `width.rs` | `<` to `<=` in `degree_limbs` and in `torsion_limbs` (2) | 3 | at equality both branches return the same number |
| `prism-field/src/lib.rs` | `is_odd_prime`: `+=` to `*=` | 1 | `an_odd_prime_is_a_prime_other_than_two` |
| `prism-field/src/lib.rs` | `is_odd_prime`: `\|\|` to `&&` (timeout) | 3 | makes 1 a prime, and `Cofactor::new`, a `const fn` run when a set is compiled, divides by it for ever |
| `prism-field/src/lib.rs` | `Cofactor::value -> 0` (timeout) | 1 | the hang was the test helper's own division loop; it asserts `f` is odd first, and the mutant is caught |
| `basis.rs` | `to_c_byte`: `\|` to `^` | 3 | the operands share no set bit |
| `prepared.rs` | `Debug for CheckedResponse`: body | 1 | `a_checked_response_prints_its_set_and_its_encoding` |

Rule 1: 15 missed and 1 timeout. Rule 2: 17 missed and 3 timeouts. Rule 3: 6 missed and 2 timeouts. That is 38 and 6.

What the triage found that is more than a missing test.
(a) The order test alone stands between a malleated signature and acceptance (Ran). An honest signature with a point of odd order added to `P` or to `Q` is on the curve and passes the span test. With `order_e` replaced by `true`, the verifier accepts it on the first primary vector of `p248` and refuses it as `Pairing` on the other five; why is the next paragraph. The shipped verifier refuses it as `Kernel` on all six. No test had a pair of points that is on the curve and not a basis; six such pairs at each set with a corpus are now refused as `Kernel` in a test of the relation, which shows which of the order and span tests sees each kind. Three of them are also in the testkit's negatives (`p-plus-odd-order`, `q-plus-odd-order`, `q-beside-p`), so they run through the byte-level, typed and tagged entries on all six primary vectors: 2,742 negatives, where there were 2,724, and 18 new rows of `negative-verdicts.tsv`, all `Kernel`. That is the one way the record of verdicts changes beyond its digest line. What is shown and what is not, check by check. On the signature's pair: the order test refuses inputs the span test passes, and the span test refuses inputs the order test passes; neither is redundant. On the key's pair: every refused key found failed the order test of both points and passed the span test, so that the order test of the difference or the span test ever refuses a key alone is not shown. The three are one predicate now, the same as the signature's, and none is recorded as redundant.

Why the first `p248` vector was the one accepted (Ran, build VM, a scratch test at `42db5c3` with `order_e` returning true, not committed; Derived for the two sets without a corpus). It is not the set. The relation uses the signature's two points only through `[s]P` and `[s]Q`, `s` the challenge scalar: `lift` multiplies both by `s` before the pairing and nothing later reads the points themselves. So for a point `U` of odd order, `P + U` is the honest `P` to everything after the order test exactly when `[s]U` is zero, which is when the order of `U` divides `s`. Otherwise `[s](P + U)` is not in the `2^e`-torsion and the pairing identity fails. Tried on all 113 honest vectors, `U` of each order above one that divides the cofactor, added to `P` and to `Q`: 290 cases, 41 with the order of `U` dividing `s` and all 41 accepted on both points, 249 without and all 249 `Pairing` on both. A case is one vector and one order; the point found on a vector's curve has some order dividing the cofactor, and the orders tried are those of its nonzero multiples, so a vector whose point has less than the full order gives fewer cases. By set and order, accepted of tried: `p248` (cofactor 5, 22 vectors) order 5, 6 of 22; `p376` (65, 49 vectors) order 5, 7 of 50, order 13, 4 of 48, order 65, 0 of 48; `p500` (27, 42 vectors) order 3, 19 of 42, order 9, 5 of 42, order 27, 0 of 38. The first run used the point as found, of the cofactor's full order in every primary vector, and `s` is a multiple of 5 in `s5_lvl1.txt` (in `s5_lvl1b.txt` it is 1 modulo 5); that is all that set `p248` apart. What the order test is worth is therefore the same at every set: without it, an honest signature whose `s` is a multiple of a prime of the cofactor has other encodings that verify, one for each point of that order added to `P` or to `Q`. That is about one honest signature in five at `p248`, one in four at `p376` (a multiple of 5 or of 13: 17 residues of 65) and one in three at `p500`. At `p324` the cofactor is 3, so one in three; at `p664` it is 17, so about one in fifteen: the degree is `2^(2e−5) − s²` and `2^(2e−5)` is 8 modulo 17, so a prime degree rules out `s` of ±5 modulo 17 and leaves fifteen residues, zero among them. At the other four sets no residue of `s` modulo a prime of the cofactor is ruled out (`2^(2e−5)` is not a square modulo 3, 5 or 13 there). No one chooses `s`: it is hashed from the key, the message and the salt, so this is a second encoding of a signature that exists and not a signature on a new message. The doc comment of `basis_e` said "at `p248`" and now gives this reason.

The C reference on the same input (Ran, build VM, the pinned `PRISM_v2` at `87fad7d` built as the native-signer job builds it, level 1, a scratch C program, not committed). It refuses. A key and a signature made by the reference's own `protocols_keygen` and `protocols_sign`; the response basis lifted to full points, the point of order 5 added to `P` or to `Q`, and the three abscissas written back with the difference recomputed. `protocols_verify` returns 1 on the honest signature and on the basis lifted and written back unchanged, and 0 with the point added to `P`, added to `Q`, and added to `P` after a round trip through `signature_to_bytes` and `signature_from_bytes`: on 47 of 47 keys, each with its own signature. A condition met by one signature in five, as in the paragraph above, would have shown about nine acceptances. Read from `protocols_verify` (Derived): the reference has no order test on the response basis (its three are commented-out assertions) and does not multiply the basis by a scalar, the challenge entering only as the exponent of the last comparison; so there is no case in which the added point vanishes, the basis goes into the kernel of the chain as given, and the chain or the pairing after it fails. The program was started 60 times, the reference drawing its randomness from the system, and 13 starts aborted in the reference's key generation or signing before any verification, with `mpz_div_qr: Divide by zero`; that is ledger C9, the reference's Cornacchia step, and not the verifier.

(b) Neither leg of the primality test was held (Ran). The ten pseudoprimes in the tests (`2047, 3277, 4033, 4681, 8321` and `5459, 5777, 10877, 16109, 18971`) each have a prime factor below 100, so the sieve refused them and the whole test's verdict on them said nothing of either leg. Twelve with none were found by search below 3,000,000 with an independent implementation of both strong tests, and every verdict of the search was checked against `sympy` 1.13.3 (`mr(n, [2])`, `is_strong_lucas_prp(n)`): base-2 strong pseudoprimes `42799, 49141, 88357, 90751, 104653, 130561`, and strong Lucas pseudoprimes with Selfridge's parameters `22499, 25199, 40309, 58519, 75077, 97439`. The search found no composite that passes both. The brief's two candidates, `22499 = 149·151` and `42799 = 127·337`, are the smallest of each kind.
(c) The key's own basis is checked at verification, not when the key is prepared (Ran). `a + i` for `a` from 1 to 199 at `p248`: all 199 decode and pass the index search, and all are refused as `Kernel` by the test of the key's basis, with the order of both points wrong and the span test passing. So a key can pass `PreparedKey::prepare` and never verify. The relation refuses it as `Kernel` for a signature good in itself (the test gives it the points and scalar of an honest one). Through `verify` the challenge is hashed from the key's bytes, so most signatures under such a key are refused as `Composite` before the relation, and one that is not meets the `Kernel`. `prepared.rs`, the front crate's documentation and the table of `docs/VERIFIER_SPEC.md` each say every check on the key alone runs when the key is read. Nothing was changed; ledger O18.

The square filter (Derived, then Ran). The Jacobi symbol modulo `m^2` is the square of the symbol modulo `m`: `0` or `+1`, never `−1`. The search for Selfridge's discriminant is bounded at 256 candidates, so on a square it ends at a shared factor or empty, and the Lucas leg refuses. That holds for every square, not only those of the Wieferich primes; `1093^2` and `3511^2` are the two below `6.7·10^15` that pass the base-2 leg, and both are refused that way (`sympy` agrees on both legs). A challenge degree `2^(2e−1) − s^2` with `s` odd is `7 (mod 8)` and is never a square. `is_perfect_square` was therefore removed and `docs/VERIFIER_SPEC.md` says what refuses a square. It held ten of the missed mutants and the one loop of the file with a search of its own.

Loops of `prime/mod.rs` and what bounds each (Ran: read).
- `is_perfect_square`, `while !bit.is_zero()`: ended on a computed value. Removed with the function.
- `miller_rabin_base2` and `strong_lucas_selfridge`, `while odd_part.is_even()`: ended on a computed value, and did not end on zero. `n − 1` is never zero. `n + 1` is zero for the one `n` with every bit of the width set, which the sieve refuses before the Lucas leg (the width is a multiple of 64, so that `n` is a multiple of three), and which a direct call did not return from. Both are `Nat::split_twos`, counted over the width's bits, and the Lucas leg refuses on the carry.
- `jacobi_nonneg`, `loop` with an inner `while numerator.is_even()`: ended on a computed value. Counted over 64 divisions, more than Euclid's algorithm takes for a numerator below `2^32` (Lamé: fewer than 48); the inner strip is `split_twos`. Running out returns `Zero`, which refuses.
- Already counted, unchanged: `rem` and `pow` over a bit length read once; `Mod::new` over twice the width; `mont_mul` and `checked_square` over the limbs; `lucas_chain` over the bits of `k`; the two `for _ in 1..twos`; `selfridge_discriminant` over 256; `negated_inverse_limb` over six; the sieve over its table; `to_le_bytes` popping a vector it shortens each time.

Not bounded: `Cofactor::new` in `prism-field` strips each prime from the cofactor with a loop that ends because its divisor is at least two, which `is_odd_prime` establishes two lines above. It is a `const fn` run when a set is compiled. It was left as it is, and the mutant that breaks the invariant is the timeout recorded for it.

Cost (Ran, build VM, shared and loaded: load average 8 to 62 during the run and no quiet claim on the host, so the figures are a comparison and not a timing for the record). `degree_check` built in release at `de3eb22` and at `f79e8ea`, the same 20,000 random scalars at `p248` and 4,000 at `p664`, nine runs each, alternating. Verdicts equal on all 24,000 (197 and 22 prime). Minimum of nine: `p248` 8.27 s before and 7.35 s after (0.89); `p664` 6.09 s and 5.59 s (0.92). The medians say the same. The early return of `rem` was reached twice at each step of the Lucas chain; the chain now reduces its two constants once.

Conditions of the brief (Ran, build VM at `f79e8ea`, before the three negatives were added). `cargo test --workspace --locked`: 259 passed, 0 failed, 2 ignored. `scripts/op_counts.sh`: the three records change in the `# Sources` line only, so no verdict of `negative-verdicts.tsv` and no operation count moved. With the three negatives (at `1beb2a5`): the same, and the 18 new rows. `scripts/differential_prime.py`: no disagreement with `sympy` over 10,000 degrees at each of the five sets (seed `37b4fbd52cd135fec61e98e98530dc2d`). No new dependency, no `unsafe`.

Mutation, the eight files (Ran, build VM at `95f5672`, the tool's flags as the nightly's with `-f` for each file, five at a time): 607 mutants, 389 caught, 6 missed, 2 timeout, 210 unviable. The six and the two are the eight entries of `docs/lab/MUTANTS.toml`. Unexplained in the eight files: none.

The kept record. `docs/lab/MUTANTS.toml`, one `[[mutant]]` for each mutant that stays, keyed by file and the tool's words without line and column, with a count. `mutants_report.py gather --explained` prints for each complete job how many missed mutants and timeouts the record explains, how many it does not, by file, and the entries that match nothing. The nightly's summary runs it. The counts are not red. A record that cannot be read is: it fails the summary, and `hygiene` loads the file on every pull request so that it fails there first. `usize::max` and `core::cmp::max` were tried in a `const fn` on the pinned 1.94.0 and are refused ("not yet stable as a const fn"), which is why the two comparisons of `width.rs` stay with a reason.

The full nightly at the branch (Ran, runners, run 44458543732 at `42db5c3`, dispatched). Every job succeeded, `differential-prime` among them. The layer job, all 16 shards: 813 mutants, 470 caught, 115 missed, 2 timeout, 226 unviable; run 44228767682 had 835, with 147 missed and 6 timeouts. Against the record: missed, 6 explained and 109 not; timeouts, 2 explained and none not; entries that match no mutant, none. The 109 are in eleven files and none of the eight: `prism-field/src/ops.rs` 20, `tally.rs` 1, `prism-verify/src/challenge.rs` 25, `mark.rs` 1, `research.rs` 2 and `stage.rs` 4, which are the 53 of T2; and the tool binaries `degree_check.rs` 12, `even_basis.rs` 28, `s5_challenge.rs` 3, `s5_vector.rs` 5 and `verify_bytes.rs` 8, which are the 56 of T3. The front crate, both shards: 107 mutants, 78 caught, none missed, no timeout, 29 unviable. Time: the slowest layer shard was shard 10 at 42 min 48 s and the fastest shard 13 at 18 min 21 s, against the bar of 60; the front crate's two took 32 min 47 s and 37 min 50 s. Runner minutes, sum of the jobs' run times: layer mutants 475 and the front crate's 71, where run 44228767682 had 595 and 52. The shard count is not changed.
Who: Rick ruled (the brief of 2026-11-18) / agent implemented / the runs above.

## 2026-11-19 — Library part 4b: the key's basis is tested when the key is prepared

Question. `PreparedKey::prepare` and `PublicKey::from_bytes` were documented as running every check that depends on the key alone, and did not: the test that the points the basis index names are a basis of `E[2^e]` ran in the relation, at every verification (ledger O18). Can it run once, when the key is built, with the byte-level entry's refusal order, names and counts left exactly as they are?
Rule (the brief of 2026-11-19). The test has one definition and two callers. A refused key gets the existing `Basis`. The byte-level entry does not change; if a count of it moves, stop.

Done. `relation.rs` has two types. `NamedPoints` is the three points an index names on a curve, with nothing known about them, and `KeyBasis` is the same three points after `basis_e` has passed them. `NamedPoints::checked` is the test and the only way to a `KeyBasis`; the fields of both are private to the module. `PreparedKey::prepare` builds a `KeyBasis` after the index search and stores it; `verify_prepared` hands it to the relation, which goes to the signature's points and then the pairing. The byte-level entry builds the same `KeyBasis` by the same two steps, where it always took them: the points as soon as the index is found, the test after the signature's own points. `accept::lift` takes a `KeyBasis` and nothing else, so neither entry can reach the pairing with points that were not tested. A `KeyBasis` holds the coefficient the test was run with, and the relation and the lift read the key's curve from it and are given no other.

Why two steps and not the brief's one constructor that computes and tests. The byte-level entry computes the key's points before it looks at the signature's and tests them after. One constructor has to stand at one of those two places. At the first, every signature whose own points are refused would pay for the key's test before that refusal; at the second, such a signature would no longer pay for the key's points. Either moves rows of `negative-verdicts.tsv`, which is the brief's stop. With the test as the second step of two, no row moves. The type still has one way in.

The anchor (Ran, build VM, at `ef6d62f` and again at `eb79416`, whose sources are the committed ones). `sh scripts/op_counts.sh` regenerated the three records. `op-counts.txt` and `negative-verdicts.tsv` differ from `dev` in the digest line and nowhere else. `op-counts-typed.txt` differs in the key and verification rows of every vector, and its reporter's condition holds on all 113: key, signature and verification add up to the byte-level total less one basis search, in every field.

The family (Ran, build VM). Coefficients `a + i`, `a` from 1 to 199, at each of the five sets: all 199 decode, all 199 have a basis index, and none names a basis; 199 of 199 at `p248`, `p324`, `p376`, `p500` and `p664`. `PreparedKey::prepare` and `PublicKey::from_bytes` refuse every one as `Basis`. The byte-level entry, given each with a committed signature of the set that is good in itself, refuses every one: as `Composite` on 992 of the 995, the challenge being hashed from the key, and as `Kernel` on 3 (two at `p248`, one at `p324`) whose degree is prime. The byte-level relation called directly with the points and scalar of an honest signature refuses such a key as `Kernel`, at the three sets with a corpus; that test is kept, because it is the one place where the key's own test is what refuses on that entry. The `p248` test of PR #34 that held the old behaviour (prepared, then never verified) is replaced by these.

Equivalence (Ran, build VM, every input the front crate's tests run through both entries, counted from the helper's lines). Before, at `6a4d3b0`: 104 inputs with the key refused, 17 of them named differently by the two entries. After: 1,114 and 1,027. The difference is 1,010 inputs, all with the key refused as `Basis` and all named differently: the 995 above, and the `Basis` key now in the faulty-key-with-faulty-signature test, three signatures at five sets. No input is accepted by one entry and refused by the other, and no input whose key is accepted is named differently. One line of each run was interleaved with a test's name and was placed by subtraction.

The rule, restated in `docs/VERIFIER_SPEC.md`. The typed entry accepts exactly when the byte-level entry accepts. When the key is one `from_bytes` accepts, the two name the same refusal. When `from_bytes` refuses, the byte-level entry refuses too and may name another error. That last case used to need a faulty signature as well; a key refused for its basis is named differently whatever the signature is, because the byte-level entry reaches that test only in the relation and calls it `Kernel`.

The count split (Ran; `docs/BENCHMARKING.md` has the table). Key construction was the search and one squaring. It is now 9,043 to 9,061 multiplications and squarings in the extension field at `p248`, 13,755 to 13,773 at `p376` and 18,167 to 18,184 at `p500`, over the 113 honest keys: 3.9%, 3.8% and 3.7% of the products of a byte-level verification, and verification under a kept key is that much less. The brief estimated the test at about `3e` doublings. As written it is about `6e`: each of the two order tests doubles a point `e` times and then again `e − 1` times from the start, and the span test doubles both points `e − 1` times once more. Half of that repeats work, and one pass that kept the point at `e − 1` would do. It is not changed here: `basis_e` is shared with the byte-level entry, and fewer doublings there move the anchor's counts.

Size (Ran). `size_of::<PreparedKey<L>>()`: 480 bytes at `p248`, 704 at `p324` and `p376`, 928 at `p500`, 1,264 at `p664`. Before, it held a vector and the index, which is 32 bytes at every set (Derived, not run at the old tree). The growth is the basis: the coefficient and three projective abscissas, seven elements of the extension field.

`Debug`. `PreparedKey` derived it. An extension-field element does not implement it, so with the basis inside, the impl is written out: the set's name, the encoding in hex and the index. A test holds the text.

The C reference (section 5 of the brief; build VM, the pinned `PRISM_v2` at `87fad7d`, level 1, scratch programs, not committed). Where it checks the key's basis (Derived, from `protocols_verify`): in one line, `assert(test_basis_order_twof(&B_pk_can, &Epk, A_POWER))`, and the release build is compiled with `-DNDEBUG` (read from the generated flags), so a built reference does not check it at all. What it does with a key of the family (Ran): `A = a + i` for 50 values of `a`, the hint computed by the reference's own `ec_curve_to_basis_2f_to_hint`, the key taken through its byte encoding, verified against a signature the reference made for another key. `test_basis_order_twof` on the basis it derives is false on all 50, and `protocols_verify` returns 0 on all 50, with no crash and no hang. That signature was not made for these keys, so the refusal does not show which step refuses, and a signature that would pass the rest cannot be made without a secret for a curve that has none. Ten further starts aborted in the reference's signer before the test, which is ledger C9. So: the reference has no check of the key's basis in a release build and refuses these keys because the chain or the last comparison fails.

Whether the byte-level entry should also refuse such a key earlier, before the challenge (report only, not done). It would name the key `Basis` on both entries and remove the differing names above. It would also put some 9,000 products in front of the primality test on every call, where a composite degree is now refused for almost no field work, and that refusal is the one a sender of junk reaches most cheaply. It changes the anchor's refusal order and counts, and is a separate decision.

Mutants (Ran, build VM, `ef6d62f`, the nightly's flags with `-f` for each file, five at a time). The three files this part touches, `prism-verify/src/prepared.rs`, `prism-verify/src/relation.rs` and `shekyl-prism/src/key.rs`: 102 mutants, 60 caught, 1 missed, no timeout, 41 unviable. The missed one was `NamedPoints::of_starting_curve` replaced by `None`: the relation called directly with the starting curve for the key, which `verify` never does and no test did. Its doc comment said the `E0` vectors call it so; they call the chain helper. A test was added that stated what that call answered (`Pairing`, the curve's fixed basis being one), and the mutant was caught on a rerun. The branch itself was then removed by ruling; see "After the review" below. `docs/lab/MUTANTS.toml` gains no entry.

Not in this part: keeping the key's pairing value or its lifted basis, any change to the byte-level entry, triage T2 and T3 (their gate is now "before the beta", ledger O17), `missing_docs` on the layer crates.

After the review (2026-11-19, at `2ce254c`). Requested: `KeyBasis` holds its coefficient. Before, `relate_prepared` took the coefficient and the basis as two arguments and only its one caller kept them a pair. Done: the coefficient is a field of `KeyBasis`, set by the test, and `relate_prepared`, the shared body after it and `lift` take the basis alone. One field element more in a prepared key; the sizes above are the new ones (they were 416, 608, 608, 800 and 1,088). Ran, build VM: the three count records change in the digest line only, 263 tests pass, `op_counts.sh --check` passes. The departures were accepted as they stand: two steps, the `6e` doublings left alone, the text of `Basis`, the written `Debug`. Ruled by Rick the same day: the starting-curve branch of `relate_points`, which only a test reached, is removed. `relate_points` refuses a zero key as `Origin`, as `verify` does before it; `NamedPoints::of_starting_curve` is gone, and with it the mutant below; the test of that branch is replaced by one of the refusal (`the_relation_refuses_the_starting_curve_as_origin`). The verifier has no path that only a test reaches. The starting curve's basis stays in `prism-isogeny`, where the degree-`q` witness uses it. Ran, build VM: the three count records change in the digest line only, 263 tests pass, `op_counts.sh --check` passes. Mutants of `relation.rs` at this tree: 56, 37 caught, none missed, no timeout, 19 unviable.

Records: ledger O18 closed, O17's gates, C13 restated with these counts, D14; `docs/VERIFIER_SPEC.md` (the two entries' rule, what building a key checks, `Basis` by either cause); `docs/BENCHMARKING.md` (the split).
Who: Rick ruled (the brief of 2026-11-19) / reviewer wrote the brief / agent implemented / the runs above.

## 2026-11-19 — Library part 5a: the documentation standard on `prism-field`, and what its public surface is

Question. The three layer crates are what a researcher reads to understand and extend the algorithm, and none of them was held to documenting what it exports: `prism-field` had 70 public items with no documentation (84 with the counter's feature on) and crate documentation that named three sets where there are five. Can the crate deny missing documentation in both feature sets, with documentation that says something, without changing any behaviour?
Rule (the brief of 2026-11-19). An item that is documented is meant to be public, so the surface is decided before it is documented. Items a foreign macro generates are hidden behind our own documented types, or exempted narrowly with a reason, never at crate level. A sentence that cannot be written truthfully is a finding. The count records move in their digest line and nowhere else.

The surface before (Ran, rustdoc's JSON at `532abcc`, the list read by a script). 547 public items by default and 574 with `op-count`. 420 of the 547 were not ours: `fp2`'s two macros generate a base-field and an extension-field type for each prime, each with that crate's inherent constants and methods (60 and 22 items a set, with the two types 84, five times). They were public because the per-set modules were, and they were the associated types `Base` and `Ext` of every set, so `<P248 as ParameterSet>::Base::decode_reduce`, an inherent `square` the counter does not see, and a constructor from raw Montgomery limbs that checks nothing were all part of this crate's API. The lint counted three of those items per macro call as undocumented, which is 30 of the 70.

Done.
- **The generated types are private.** Each set's `Base` and `Ext` are now this crate's own types, one field wide, over the generated ones. They have the operations of `Field` and are made by the decoders and by `from_u64`, `ext_i` and `ext_from_base`; nothing else. The generated types stay in the per-set module, which is now private. They could not go into a module of their own inside it: some of the methods of the extension type that the crate calls are private to the module the macro is expanded in. No `#[allow(missing_docs)]` was needed anywhere. The `Field` implementations have the bodies they had, on the new types.
- **The surface after.** 106 public items by default, 120 with `op-count`, all documented. Beyond the generated items, what left: the five per-set modules and the five salt types' public paths (no crate named them; the marker is re-exported at the root, and the salt and field types are reached as associated types); `width_bits`, `width::degree_limbs`, `width::torsion_limbs` and the two limb floors, now `pub(crate)` (no crate outside used them; the formulas are on the constants they produce); `Salt::LEN`, removed (nothing read it, and it was a second constant for `ParameterSet::SALT_LEN`); and of the counter, `ops::tally` (now `pub(crate)`, it is the call the field implementations make), `ops::ENABLED` (removed: it was `true` wherever it could be named and nothing read it; the entry of 2026-11-16 kept it because that part held the counter's API fixed) and the re-export of `Kind` and `Op` (no caller of the counter names either).
- **Kept, with the reason.** `FIELD_BACKEND`: the benchmark prints it, and a label that belongs to how this crate builds `fp2` should live here. `Cofactor::new` and `CofactorError`: the tests of `prism-vectors` build cofactors for the curve tables. The four width items at the crate root beside `width::`: the module is where they are explained, the root is where every consumer imports them from. `ParameterSet::fp_zero`: one caller, in `prism-isogeny`; it is the same element as `Field::zero` of the base field, and removing it is a change to that crate.
- **No other crate changed.** The workspace, the counter's feature, the comparison drivers and the fuzz crate all build as they were. Two scripts read what moved: the parameter audit matched each `parameter_set!` call by a pattern that named the generated types (its output is the same twelve lines), and the counter's isolation check listed the counter's API with the feature on (now the five names a caller uses).
- **Sealed.** `ParameterSet`, `Salt`, `Limbs`, `DegreeWidth` and `SetDegree` each require a supertrait in a private module. For `ParameterSet` the reason is the brief's: a foreign type with a built set's `E` and `COFACTOR` would be handed that set's identifier. For `Salt`, a set's salt is part of the set. For the three width traits, the arithmetic built on them indexes exactly `COUNT` limbs and the widths are the four this crate names; `SetDegree`'s own documentation already said a wider one is added in this crate. `Field` is not sealed and cannot be: six test modules of `prism-isogeny` implement it for toy fields to check formulas by hand, and a `Field` alone reaches no verifier.

The documentation. Crate level: five sets, a table of `e`, `f` and the five lengths, a doc test that names a set, reads its sizes, encodes and decodes an element and sees `p` itself and a short string refused, and where the assessment lives. Each derived constant has its formula in `e` and `f`. The decoders say what they refuse. `Field` says what an implementation must hold, that nothing is constant-time, and why it is open. `ops` says it is measuring equipment.

Tests added, for what the documentation says.
- `every_size_of_every_set_is_its_formula_in_e_and_f`: every constant of `ParameterSet` computed from `e` and `f` by the documented formula, at all five sets, and compared with the row of the crate documentation's table. Before, the three sets with vectors had each formula checked and `p324` and `p664` had literals.
- `the_fields_of_every_set_do_what_their_documentation_says`: `i² = −1`; the parts of `a + b·i` are `(a, b)` and the encoding is `a` then `b` (the existing round trip used the same value in both halves, which cannot tell the order); the base field's root is the even one; a root exists exactly when `is_square` says so; zero is a square with root zero.
- A `compile_fail` doc test on `ParameterSet`: a type that takes every item from `P248`.
- Two gaps closed in existing tests: the cofactor 17 in the bit-width test, and `p664` among the stated cofactors.

What the writing found.
1. **Nothing tested that a set's `p` is prime.** The sentence "`p` is prime" was needed for `ParameterSet` and nothing in the workspace backed it: `scripts/security_parameters.py` says of itself that it checks layout and not primality, and `SECURITY_ARGUMENT.md` says "not a modulus primality proof". Fixed here by a test, in `prism-verify` because the primality test is there: `the_modulus_of_every_set_passes_the_primality_test` builds `f·2^e − 1` from `e` and `f`, holds it equal to the modulus the field uses, and runs Baillie–PSW on it, with `3p` as the composite. `sympy` 1.13.3's `isprime` says the same of all five (Ran, build VM). This is a probable-prime test and not a proof. A proof is cheap for these numbers, since `p + 1 = f·2^e` is fully factored, and is not written: ledger O19.
2. **The inherent `square`.** The counter's own test called `Field::square(x)` with a comment that a call on the concrete type would reach an uncounted `square`. That was true of the whole generated API. With the types private the comment is gone and the call is `x.square()`.
3. **Which root.** The base field's `sqrt` returns the even root, and the test above holds it. For the extension field the documentation promises only that the choice is fixed for a given input. `prism-isogeny` takes square roots in six of its files (`torsion.rs`, `theta_step.rs`, `theta_base.rs`, `montgomery.rs`, `jac.rs`, `lib.rs`); whether any of them relies on which root it gets was not examined here and is for part 5b to state at each call.

The anchor (Ran, build VM, at `0e91dd8`, and again in full at `1b52161` and at `c272031` after edits to the field crate's documentation and to the shape of one test; the figures are the same at all three, and the committed records are those of `c272031`'s sources).
- `cargo test --workspace --locked`, and again with `--release`: 268 passed, 0 failed, 2 ignored, in 39 test binaries each time. `dev` at `532abcc` had 263; the five more are the two tests and two doc tests of `prism-field` and the modulus test.
- The counter's own tests with its feature (3 passed) and the front crate's counted test (1 passed).
- `sh scripts/op_counts.sh` regenerated the three records. `op-counts.txt`, `op-counts-typed.txt` and `negative-verdicts.tsv` each differ from `dev` in the digest line and in no other line, and `--check` passes. No operation count moved with the fields behind the crate's own types.
- `cargo doc` with warnings denied: the four crates of the CI step, and `prism-field` with `op-count`.
- A crate outside the workspace that implements each of the five sealed traits for a type of its own: every refusal is `E0277` on the sealed bound. One more line, `impl SetDegree for DegreeLimbs<1>`, is refused by the orphan rule before sealing is asked. So the `compile_fail` doc test fails for the reason it shows (Ran, development machine, `cargo check`).
- No new dependency; `unsafe` stays forbidden.

The code scanner (Ran, runners). The first push was red on one check: the scanner read the expected salt length passed to the size test, in a parameter named for the salt, as a hard-coded salt, five times. The test now takes a set's row of the table as one value. No alert on the head.

Mutation run (Ran, build VM, `cargo mutants -p prism-field` with the four test packages of the nightly, at `0e91dd8` and at `dev` `532abcc`, a 1,200 s test timeout). 63 mutants on each tree: 19 caught, 23 missed, 1 timeout, 20 unviable, and the four lists are the same on both, mutant for mutant. The 23 missed are the 20 in `ops.rs` and the 1 in `tally.rs` that O17 holds for T2 (code behind the counter's feature, which this build leaves off) and the two comparisons in `width.rs` that `docs/lab/MUTANTS.toml` explains; the timeout is the `is_odd_prime` mutant of the same record. Nothing new, and the record gains no entry. A first run let the tool set its own timeout, 20 s from a 2 s baseline that runs the field crate's tests alone, and called 24 slow mutants timeouts; that run is not a result.

Ruled by Rick on the report (2026-11-19). `ParameterSet` is sealed, and the four traits sealed with it stay sealed; `Field` stays open. The modulus test stays in `prism-verify`, where the primality code is. O19 is gated before the beta. The isolation check's shorter list is accepted: the flag kept on 2026-11-16 is gone, and the counter's module existing only under the feature does its job.

Not done here. `prism-isogeny` and `prism-verify` have two documentation errors each with warnings denied, and 158 and 175 undocumented public items: parts 5b and 5c.

## 2026-11-19 — Library part 5b: the documentation standard on `prism-isogeny`, its surface, and its square roots

Question. `prism-isogeny` is the engine, and the crate a researcher most needs to read. It had 88 public items with no documentation, all thirteen of its modules public, types with public fields, and crate documentation that described a 2-isogeny step and did not say what the crate is for. Most of its functions are correct only under conditions their caller must have established. Can each say what it assumes, what happens otherwise, and who establishes it in the verifier, with no behaviour changed?
Rule (the brief of 2026-11-19). For each public item: what it assumes, what happens when the assumption fails (nothing, a wrong result a later check catches, or a wrong result that cannot be told from a right one), and which check in `prism-verify` makes it true. The surface is decided before it is documented. For each square root, whether what leaves the function depends on which root it is; where it does, the choice is part of the protocol. A sentence that cannot be written truthfully is a finding. A failed assumption of the third kind with no check to name stops the work.

The path (Ran, the imports of `prism-verify`'s non-test code at `a86b1fb`). One verification goes through `torsion` (the key's points; the doubling of the order tests), `jac` (the lift to full points; the group law), `pairing` (the scaled signature points; the Weil pairing), `modular` (the challenge modulo `2^e`; the two matrices), `theta_base` and `dual_chain` (the product's theta structure and its change of basis; the two chains, their meeting, the three images). `chain`, `gluing`, `splitting`, `endomorphism` and the 2-isogeny code at the crate root are not on it: only tests reach them. The crate documentation said `chain` "on the salt-PRISM path, splits the codomain". The verifier does not call `chain`; its chains are `dual_chain::DualChain`. The crate documentation is now a map written from the imports, and says so.

The surface (Ran, rustdoc's JSON, the same script as part 5a). Before: 208 public items by default, 210 with `oracle`; 88 undocumented in each. After: 113 and 115, none undocumented. Who used what was found by making each item private in turn and building every crate, every target, the fuzz crate and both feature sets, not by searching for names.
- **Private modules.** `theta_step` (the (2,2) step and its three forms) and `splitting`: nothing outside the crate named either.
- **Private items in public modules.** The gluing's three functions and its two internal types (`gluing` keeps `Couple` and `Kernel`, the input types of `chain`). The theta arithmetic (`hadamard`, `to_squared_theta`, `ThetaConstants`, `double_point`, `double_iter`, `is_product`, `ThetaPoint::coord` and `coords`): `theta` keeps the point type, `from_coords` and `projectively_same`. `montgomery::xdbl`, `xdbl_ac`, `xadd` and `Montgomery::affine_coefficient`. `jac::add_components` and `xdbl_iter`. `torsion::basis_abscissa`, `even_parts_generate` and `odd_parts_generate`.
- **A type closed.** `DualChain` had two public fields beside three private ones. All five are private; the null points are read through `nulls()`. A test in `prism-verify` reads `chain.nulls()` where it read `chain.nulls`.
- **Compiled for the tests alone.** The short-Weierstrass curve, the Vélu 2-isogeny and `split_chain` at the crate root (`Curve`, `Point`, `Iso`, `SplitTwoTwo`, `two_isogeny`, `split_chain`): nothing but their own tests called them, in any crate. They are in `weierstrass.rs` under `#[cfg(test)]`. `Residue::from_dec`: the tests' fixtures alone.
- **Removed.** `BasisChange::zero` and the model's `Point::negated`: no caller at all, tests included. Found by the compiler once the items were private.
- **Kept though nothing outside uses them.** `torsion::difference`: it defines a key's second basis point, and anything that must reproduce a key's basis needs it. `Residue::zero`: a constructor of an arithmetic type whose other constructors are public.
- **Public and off the path.** `chain`, `chain_surface` and their result types; `endomorphism::apply` and `multiply`; `torsion::rational_basis`, `starting_basis`, `has_order_p_plus_one`, `RationalBasis`; `montgomery::a24` and `ladder`; `theta::projectively_same`. The tests of `prism-verify` or of this crate's `tests/` call them. Each says it is off the path.
- **A second type closed.** `RationalBasis` is returned by two searches only after its three properties are tested, and its fields were public. They are private, read through `r()`, `t()`, `difference()` and `even()`, so a value is a tested basis. Two tests in `prism-verify` read it through them.
- **Plain data, and says so.** `Xz`, `Jac`, `Montgomery`, `ThetaPoint`, `gluing::Couple`, `Kernel`, `EvenBasis` and the three result types of `chain` keep public fields: `prism-verify` builds the first four by literal, and `EvenBasis` is what a computation returned before anyone tested it. Each says there is no invariant and what is therefore not checked. No constructor was added, and the accessors copy a field, so no count could move.
- **Through the front crate.** `shekyl_prism::hazmat::isogeny` is this crate re-exported, so its surface shrank with it. No source there changed.

The square roots (Ran). Twelve calls at `a86b1fb`, eight in shipped code and four in tests. Each of the eight was negated in turn on a clone of `dev` on a build VM and the workspace tests run in release, 268 passed and 2 ignored with nothing changed.

| # | Call | What leaves the function | Tests that fail on the other root | The verifier's verdict |
| --- | --- | --- | --- | --- |
| 1 | `torsion::difference` | depends: `x(P−Q)` or `x(P+Q)` | 18, named below | depends on it |
| 2 | `jac::recover_y` (called by `lift_basis`) | depends: `y` or `−y`, so `(P, Q)` or `(−P, −Q)` | none | does not: all 268 pass |
| 3, 4 | `theta_step::isogeny_compute_4`, two roots | depends | 1 each: the committed chain without extra torsion | not on its path |
| 5, 6, 7 | `theta_step::isogeny_compute_2`, three roots | depends | 1 each: the same test | not on its path |
| 8 | `other_torsion` of the 2-isogeny model | depends: the order of the pair | none | not on its path; test-only code now |
| 9 | model test, the siblings | does not: a 2-isogeny sends both siblings to one point | | |
| 10 | `jac` test | does not: compared in `x` alone | | |
| 11 | `montgomery` test | does not: the abscissa of a double ignores the sign of `y` | | |
| 12 | `theta_base` test | does not: the loop runs at the root and at its negative | | |

The 18 that fail with root 1 negated: in `prism-testkit`, `the_committed_refusal_vectors_are_the_counted_negatives`, `the_file_is_what_the_builder_renders`, `the_reader_returns_the_builders_rows`; in `prism-verify`, `both_chains_match_every_sage_null_point`, `a_signature_whose_points_are_not_a_basis_of_the_torsion_is_refused_as_kernel`, `honest_signatures_accept_and_the_old_chain_still_stops_at_step_one`, `verify_returns_the_pinned_error_on_the_committed_identity_refusals`, `verify_accepts_every_committed_honest_signature`; in `shekyl-prism`, `every_committed_honest_signature_is_accepted`, `malleability_and_message_mutations_are_refused`, `the_verifier_returns_the_pinned_error_on_the_committed_bytes`, `the_pairing_is_passed_from_public_data_and_the_chains_refuse` at `p324` and at `p664`, `tagged_bytes_read_and_written_again_are_the_same_bytes`, `every_honest_key_and_signature_round_trips`, and three doc tests. Each stops at its first failed assertion, which for the tests over the corpus is at `p248`; that every honest signature fails is not what was run.

Every one of the eight depends on its root, and each has a comment at the call that says how. Root 1 is part of the protocol. Roots 3 to 7 are held to the reference by the committed chain. Roots 2 and 8 had no test that fails on the other root and each has one now: `recover_y_returns_the_promised_root_at_every_set` (five sets) and `the_other_torsion_is_ordered_by_the_promised_root`. Each was seen to fail, and alone among the crate's tests, with its root negated at this part's head (Ran, build VM). For root 2 the reason nothing failed is that the verdict does not depend on it: the two roots give a basis and its negative, the pairing of the pair and every x-coordinate built from it are the same, and the chain from the negated kernel is the first chain after the automorphism `(−1, 1)` of the product. That argument is in `lift_basis`'s documentation, and the run with the root negated is its evidence.

What changed in `prism-field`. The rule for the root was promised at the base field only; part 5a's entry says the extension field's was not. It is now promised there too, because root 1 needs it: real part even, or imaginary part even when the real part is zero. It is the rule of the C reference's `fp2_sqrt`, read in `external/PRISM_v2/src/gf/ref/lvlx/fp2.c` and not inferred from vectors passing. `the_extension_field_of_every_set_returns_the_promised_root` holds it at five sets on 1,776 elements each: general elements, real ones, and the 24 purely imaginary roots of real non-residues, the only case in which the rule reads the imaginary part and one that part 5a's inputs never met. The promise is on the sets' fields and not on the trait: the toy fields of this crate's tests return `x^((p+1)/4)`. And `ParameterSet::fp_zero` is removed; its one outside caller uses `Field::zero`. Nothing else there changed.

Findings.
1. **The second basis point depends on how the two points are written.** `difference` picks between `x(P−Q)` and `x(P+Q)` by the parity of a root, after scaling by the conjugates of the `Z` coordinates. The scaling does not make the choice independent of the coordinates. A scratch test (Ran, build VM, not committed) took 66 pairs of points on `y² = x³ + 6x² + x` at each of `p248` and `p500` and wrote one point of each pair in 30 other projective scalings: the same point came back for 999 of 1,980 at `p248` and 972 of 1,980 at `p500`. So `Q` is defined by the coordinates the cofactor ladder returns, exactly, and the documentation and `docs/VERIFIER_SPEC.md` now say that. The function's old documentation said "deterministic", which is true and says less than a reader takes from it. Nothing is wrong today. The C reference does what this code does (Read, `basis.c` and `ec.c` of the pinned tree: both points set to `(x : 1)`, each multiplied by the cofactor with the Montgomery ladder over the cofactor's exact bit length, and passed to `difference_point` with nothing between), all 113 committed signatures verify, and the six primary keys' `Q` is compared with the C's. That the two ladders return the same coordinates for every key is observed on those keys and not proved. But a change to the ladder that returned the same point in other coordinates would move `Q` on about half of keys, and the corpus has six. Ledger O21.
2. **The engine's x-only chain is not the verifier's chain**, and three of its formulas' roots, the splitting and the gluing are held to the reference by one committed chain of 160 steps at `p248`. Stated in the crate map.
3. **Dead code.** The 2-isogeny model at the crate root was public, documented in the crate's first sentence, and called by nothing. It is compiled for its tests alone now. Whether it stays is Rick's.
4. **A corrupted sentence.** `theta_base`'s module documentation began "ParameterSet-2 theta coordinates". The rename of 2026-11 that took the level label out of the code (`922bb33`) rewrote "Level-2", which is the level of the theta structure and not a security level. It says "Level-2" again. No other file has the pattern.
5. **`isogeny_compute_2` does not read its kernel.** The 2-torsion form is computed from the domain's null point alone; the kernel argument is stored and never read, as in the reference. Its documentation says so. `IsogenyStep`'s two kernel fields are read by nothing and are kept as the reference keeps them, marked.
6. **The oracle check does not read the front crate's manifest.** `scripts/ci/check_oracle_isolation.py` reads the workspace manifest, the fuzz crate's and `prism-*/Cargo.toml`. `shekyl-prism/Cargo.toml` depends on `prism-isogeny` directly and is not matched by that pattern, and the feature-graph half of the check looks at `prism-verify`'s graph. So the feature named in the front crate's manifest would not be caught. It is not named there. Not changed here, as the brief says. Ledger O22.
7. **No paper section for most of the engine.** ePrint 2026/443 defines the verification in section 5 and Algorithm 3 and says "try to compute the isogeny" where the engine does its work; it has no section for theta coordinates, gluing or the pairing. The crate map gives the two correspondences there are (Algorithm 3 line 3 and lines 4 to 5, and section 2.2) and says the rest are ports of reference code named in each file.
8. **Sentences that could not stand as written.** `EvenBasis`: "each of order dividing `2^e`" is true only on a curve whose group order is `(p+1)²`; the type now says a value promises nothing about orders. `ladder`: "scalar little-endian bits, high bit first" contradicted itself; the bits are most significant first. `recover_y`: "`None` when the point is not on the curve" is `None` when the abscissa is a twist point's. `theta`: no in-tree source names the theta characteristic of each coordinate, so the documentation gives the order by what the code computes for a product point and claims no more.

Section 5 of the brief.
- *Mutation coverage.* The nightly does not mutate this crate. `cargo mutants --list -p prism-isogeny` gives 1,048 mutants at this part's head (Ran, build VM, cargo-mutants 27.1.0; 1,076 at `a86b1fb`, the difference being the model now compiled for tests alone and the items removed, less the accessors added): `theta_base.rs` 165, `modular.rs` 145, `dual_chain.rs` 107, `chain.rs` 96, `torsion.rs` 106, `jac.rs` 94, `pairing.rs` 86, `gluing.rs` 65, `splitting.rs` 55, `theta.rs` 35, `theta_step.rs` 34, `endomorphism.rs` 33, `montgomery.rs` 27. That is more than the 835 of the two crates the nightly mutates now. Not added to the nightly here. Ledger O20, beside O17, gated before the beta.
- *Loops whose end depends on a computed value.* None ends on a field element. Seven end on an integer computed from an argument, and one on its caller: `chain::run`, three (`while todo[current] != 1`, `while let Some(at) = current`, `while todo[at] != 1`), on the step counts of the doubling strategy, each strictly decreasing because a step of zero or of the whole remainder is refused; `DualChain::new`, two (`while jac.last()?.1 != 0`, `while stack.last()?.1 != 0`), on the remaining count, which each pass reduces by `⌈n/2⌉ ≥ 1`; `endomorphism::mul_le`, one (`while bits.first() == Some(&false)`), stripping leading zero bits, bounded by the scalar's length; `Residue::inv`, one (`while correct < L::E`), a count fixed by the set; and `montgomery::ladder`, which runs until its caller's iterator ends. Listed, not changed.
- *A failed assumption of the third kind with no check to name.* None found on the verifier's path. The cases of that kind and what is named for each: an abscissa of the twist or `(0 : 0)` in x-only arithmetic (the order tests `order_e` and `span_e`, which need a multiple that is not infinity; `recover_y` in the lift; `response_points` for the signature); a curve passed with `C ≠ 1` to arithmetic that ignores `C` (the verifier builds every curve normalized; `weil` refuses); a wrong difference in `lift_basis` (`weil`'s on-curve test, before either chain); dependent points in `weil` and `canonical_four` (`span_e`); `product_null` and `base_change_theta` on inputs that are not what they assume (true by construction in `accept::build`, with the test that both chains reproduce every theta null point of the Sage model as evidence, and the verifier's final comparisons whatever the inputs were); a chain from a wrong kernel (`accept::check`: the two chains meet and three points land on their expected images, which is the protocol's own test). Two of those are "by construction and a test" and not a check at run time; they are named as such where they are documented.

Anchor. (Ran, build VM, at `ae8a73a`, the head of the source changes; the commit after it changes `docs/` alone.) `cargo test --workspace`: 272 passed, 0 failed, 2 ignored, in debug and again in release; `dev` at `a86b1fb` has 268, and the four more are the three tests named above and the crate's doc test. The ignored comparison of 1,000 random pairs a set between the pairing and its affine reference: passed. The counter's tests: 3 and 1 passed. The reduced-width test: passed. The counter's isolation check: passed. Documentation with warnings denied, by default and with `oracle`: built. The three count records regenerated and then checked: the digest line of each and nothing else. No count moved, so no constructor or accessor added a field operation. Clippy with warnings denied in CI's three configurations and for `oracle`, the fuzz crate's build, and `cargo fmt --check`: clean (dev box). Other crates: `prism-verify`, three tests read through the new accessors (`chain.nulls()`, and a `RationalBasis` in two places); `prism-field`, as above; no other source changed. No new dependency and no `unsafe`.

Not done here. `prism-verify` (part 5c). Mutation coverage of this crate. A test of the verdict's independence of root 2 inside `prism-verify`, where the lifted pair can be negated directly: that crate's tests are not this part's to add to, and the run above is the evidence until then. Whether a `difference` that does not depend on the coordinates is wanted is a protocol question and not a documentation one.

Reviewer's requests at `a14ed24` (2026-11-20), before the merge, with Rick's rulings of that day. This addition replaces what the entry above says in three places: the model is no longer compiled for its tests alone (the surface list, row 8 of the square-root table, finding 3), finding 6 is fixed, and the mutant count is 1,092.

- *Ruled.* The 2-isogeny model stays: this is also a research library, another researcher may want to use or check it, and it keeps the link to what the engine was first imagined as. O21 is decided at the design round for the signer's key generation: build to the specification as it stands first, then try the options, and decide from the results. O22 is fixed here, because the model puts more code under `oracle`. O20 stays gated before the beta. The specification's paragraph on coordinates stays.
- *The model under `oracle`.* `weierstrass` is a public module compiled under `#[cfg(any(test, feature = "oracle"))]`, as `pairing::oracle` is. A default build does not contain it: the default surface is the same 113 items, line for line (Ran, rustdoc's JSON, the same script). With `oracle` the surface is 134 items where it was 115, none undocumented; the 19 more are the module, `Curve` with its two fields and three methods, `Point` with its two fields, `two_isogeny`, `Iso` with two methods (its four fields are private and `two_isogeny` is its only constructor), `SplitTwoTwo` with its two fields and `new`, and `split_chain`. `other_torsion` stays private. Its tests run in the crate's test build as before, with and without the feature.
- *Its documentation.* To the crate's standard, and the module says once that no check in the verifier establishes anything for it, because nothing calls it. The paper: ePrint 2026/443 has no section the model corresponds to; Vélu's formulas appear in its section 4.4 alone, as the cost of an attack, and the module says so and says the other papers in `docs/papers` were not searched. Sentences that did not stand and were rewritten: `Iso::image` said `None` was the point at infinity, and it is also what an off-curve point gives; `split_chain` spoke of "siblings" and reads `siblings[0]` alone, and that only from two steps on; the square-root comment said the choice was only that of `Field::sqrt`, which for a public generic function means the walk depends on the caller's field from its second step. What nothing in the model tests, and it now says: that a curve is nonsingular. No code in the model changed but visibility.
- *One test added.* `two_steps_from_the_starting_curve_follow_the_promised_root`: from `y² = x³ + x` the second curve of the walk is `y² = x³ − 44x − 112`, by the root 4 of 16 that the extension field's rule names; the other root gives `+112`, an equation of an isomorphic curve, so the documentation says a different equation and not a different curve. Seen red (Ran, build VM): with the root in `other_torsion` negated, this test and `the_other_torsion_is_ordered_by_the_promised_root` fail and the crate's other 40 pass.
- *The isolation check (O22).* It reads every `Cargo.toml` git tracks, 11 today, and fails unless the workspace's, the owner's, the fuzz crate's and the front crate's are among them; its graph rule runs for `prism-verify` and for the front crate; its self-test plants five manifests, one of them the front crate asking for the feature, and a set missing each required manifest. Shown on the tree (Ran, dev box): with `features = ["oracle"]` on the front crate's `prism-isogeny` line the check exits 1, "shekyl-prism/Cargo.toml names oracle 1 times, expected 0", and the check as it was at `a14ed24` exits 0 on the same tree; with the manifest restored the new check exits 0.
- *Mutants.* `cargo mutants --list -p prism-isogeny` gives 1,092 (Ran, build VM): the 1,048 above, file for file, and 44 in `weierstrass.rs`, which the tool skipped while the module was `#[cfg(test)]`.
- *Anchor.* (Ran, build VM, at `9558d77`, the head of the source changes; the commit after it changes `docs/` alone.) `cargo test --workspace`: 273 passed, 0 failed, 2 ignored, in debug and in release; the one more than the 272 above is the test just named. `cargo test -p prism-isogeny --features oracle`: 46 passed, 1 ignored. The 1,000-pairs comparison, the reduced-width test, the counter tests (3 and 1), the research-boundary check and the counter, vectors and upward-edge isolation checks, each with its self-test where it has one: passed at the commit as it stood before the test and four sentences of the model's documentation were added, and not run again, `weierstrass.rs` being the only file that differs. The oracle isolation check and its self-test: passed at both. Clippy with warnings denied, for the workspace and for `prism-isogeny` with `oracle` over all targets: clean. Documentation with warnings denied, default and `oracle`: built. The three count records regenerated and checked: the digest line of each and nothing else. The fuzz crate builds (dev box, `cargo check`).
- *Review finding on the pull request (2026-11-20, the automated reviewer), valid.* `torsion::difference` returns `Some((0 : 0))` when either input has `Z = 0`: the scaling by the conjugates of the two `Z` is then zero and all three forms vanish. Its documentation said only "nothing is tested". Read further, the same abscissa twice also gives a result with `Z = 0`. The documentation now states the precondition (two finite points of the curve with different abscissas), both cases, that `Some` is not evidence of a point, and that the verifier's order test, which needs `[2^(e−1)]` of the point not to be infinity, refuses any such result. A test, `the_difference_of_degenerate_inputs_has_z_zero`, holds both cases at `p248`. The function is not changed: it is the reference's `difference_point`, and a refusal added here would move where a bad key is refused. The count records move in their digest line alone.

## 2026-11-20 — Library part 5c: the documentation standard on `prism-verify`, the table of checks, and one path to each item

Question. `prism-verify` is the page a reader opens to learn what the verifier checks. Its crate documentation described the checks in one paragraph, 17 public items had no documentation, `cargo doc` with warnings denied failed on a link to a private function, and about thirty items had two paths, a module's and the root's. Can it say, from the code, every refusal in order, what each costs and who chooses the cost, and what each low-level function assumes, with no behaviour changed?

Rule (the brief of 2026-11-20). The table is built from the code and then compared with the specification. Where a variant's documentation, the table, the specification and the code disagree, the code is what is true and the document is corrected. The surface is decided before it is documented. The byte-level `verify` and `verify_set` do not change.

The lint (Ran, `rustc -W missing_docs`, the library alone). Before: 17 public items without documentation in each of the three feature sets (default, `op-count`, `research-reduced-width`). After: none, and the crate denies the lint. The private link is gone with the sentence that carried it.

The surface (Ran, rustdoc's JSON, the script of parts 5a and 5b; a re-export counts as an item, and the items of `Stage` behind its re-export are not walked). Before: 109 items by default, 112 with `op-count`, 113 with `research-reduced-width`; 24 of the 109 were root re-exports. After: 85, 87 and 89, with no root re-export. Who used what was found as in part 5b, by making each item private in turn and building the workspace with all targets, the two feature builds CI has, the verifier with the research feature, and the fuzz crate, each build told to keep going past the first crate that fails. (A first run without that flag under-reported users and was thrown away.)

- **One path.** An item reached through a public module lost its root re-export: `basis_hint`, `BasisHint`, `C_HINT_MAX_INDEX`, `ChallengeScalar`, `CHALLENGE_DOMAIN`, `KeyIdentity`, `checked_response`, `verify_prepared`, `CheckedResponse`, `PreparedKey`, `verify_set`, `Committed`, `CommittedSet`, `NoCorpus`, `Set`, `UnknownCommittedLabel`, `UnknownSet`, `AffinePoint`, `Response`, and `Stage` under `op-count`. The root keeps what is defined there: `verify` and `VerifyError`. The module is where the explanation is, the specification and the front crate already named `prism_verify::prepared`, and `prism-isogeny` has no root re-exports either. The other direction, root paths with private modules, cannot be made uniform: `research` and `stage` have to be modules, `canonical_sign` had no root path, and the module documentation would have nowhere to be read.
- **`verify_set`** is `prism_verify::set::verify_set`. Its signature and behaviour are unchanged; its path follows the rule, because it is defined in `set` beside the type it matches on.
- **`prime` is a public module.** `challenge_degree` and `degree_is_prime` had only a root path, their module being private. They are `prime::challenge_degree` and `prime::degree_is_prime`, and the module's documentation of the test is readable.
- **`Salt`.** The crate re-exported `prism_field::Salt`, the sealed trait of another crate. Removed: a caller that needs a salt's methods names the trait where it is defined, and already depends on `prism-field` for `ParameterSet`. Nothing outside this crate used the re-export.
- **Not public any more, no user outside the crate.** `prime::is_baillie_psw` (the two public functions call it), `signature::ext_less` (the sign rule and the model check call it), `Set::salt_len` (`CommittedSet::salt_len`, which the signer's test uses, calls it).
- **Removed.** `basis::search_bound`: it returned `ParameterSet::SEARCH_BOUND` and nothing else, and no crate called it. Its estimate of how rare a refused key is moved to the module's documentation.
- **Kept though nothing outside uses them, and why.** `C_HINT_MAX_INDEX`, `BasisHint::to_c_byte` and `from_c_byte`: the committed hints (`prism_vectors::hints`) are in the C reference's hint byte, and this is the one place its encoding is stated in code. `CHALLENGE_DOMAIN`: a constant of the protocol that a second implementation needs. `KeyIdentity::as_bytes` and `CheckedResponse::response`: each is the only reader its type has. `NoCorpus`'s field: it is the content of the error.
- **Kept for a tool.** Nothing is public only for one of the five binaries: every item they use has another user.
- **Plain data, said so.** `Response` and `AffinePoint` keep public fields; the signer and the testkit build them by hand. `Response` says what a decoded one is and is not, and that `CheckedResponse` is the type that holds the checks.

Other crates, the changes the surface forced (Ran, `git diff --stat`): `use` lines and paths in `shekyl-prism` (4 source files, 5 test files), `prism-testkit` (7 files), `prism-compare` (9), `prism-signer` (3), `prism-bench` (1), the fuzz crate (2), and this crate's own binaries, example and integration tests (8). No line of them changes but a path, except the test comment of disagreement 5 below. `scripts/ci/check_op_count_isolation.py` names `prism_verify::stage::Stage` where it named `prism_verify::Stage`.

The table (Derived from the code, then Ran). Every place non-test library code makes a `VerifyError` was listed: 42 sites. 40 are in a default build and 2 are the `Length` refusals of the research module. In the order `verify` meets them the 40 are the 32 rows of the table in the crate documentation, three of which (the inverse of `−s²` and the two changes of theta basis) are argued unreachable under it, and beside them the sites that entry cannot reach, listed with the reason for each: the two decoders' own length tests, the salt's two, two in the model check, `Origin` at the head of the relation, and the prepared entry's `Basis` for a key whose points are no basis. The relation's second search is the first one's refusal propagated and is not a site of its own. The brief names `open`, `accept` and `relate_with`; `relate_with` no longer exists, and the relation is `relate_points`, `relate_prepared` and `relate_bases` in `relation.rs` with `check` and `build` in `accept.rs`.

Which rows the tests reach (Ran, build VM, a scratch copy with each of the 42 sites made to print its file and line, and the tests run with output shown: first at `7e77b21`, the workspace's tests; again at `acfa020`, the head of the source changes, the workspace's tests, the verifier's with `research-reduced-width` and `prism-compare`'s with `experiments`. The two tests that need the C reference built were in neither run.) Reached: lengths; the key's `Canonical`, `Origin`, `Singular`; the signature's `Canonical`; `Sign`; the response's `Singular`; three of the four `Model` rows; `Composite`; the signature's points off the curve and not a basis; the key's points not a basis (as `Kernel` and, prepared, as `Basis`); the pairing; the long chain; `Codomain`; `Image`. Counts of the sites after the pairing, in the workspace's tests: the long chain 70, `Codomain` 256, `Image` 108. The 70 are the negative `identity-response-q-negated` and its like: a response that passes the pairing and has no long chain. Not reached:
- in the first run, one `Model` row: a response curve whose `A² − 4` is not a square. Such curves are half of all coefficients; no test had one. Test added (`a_response_curve_without_rational_two_torsion_is_model_at_every_set`, at all five sets, on coefficients chosen so that no other `Model` refusal can be the one given). In the second run the site is reached 131 times.
- the two `Length` refusals of the research module, for a width or a scalar it does not take: no test reaches either, with the feature on. The one test of that module is refused earlier, at the lengths.
- rows 12 (refusal), 14, 18, 21 to 24, 28, 30 and 31: no test and no known input. Ledger O23.

Disagreements found, and which document was wrong (the code is what is true in each):
1. `VerifyError::Pairing` said the pairing equation and nothing else. The code also gives it when either pairing has no value and when the key's basis does not lift to full points (`relate_bases`). The variant's documentation was incomplete, and the specification did not say it. Both corrected.
2. `VerifyError::Model` said "not its least model, or has extra automorphisms". The code also refuses, as `Model`, a response curve whose `A² − 4` is not a square. The variant's documentation and the specification's "Normalization" were incomplete. Both corrected.
3. `VerifyError::Kernel` said "Curve, torsion, or adapted-chain construction failed". Not wrong, and not a list. It now lists the cases before and after the pairing, by row.
4. `Stage::Kernel` said it counts the lifts. The lift of the key's basis runs after the pairing stage is entered and before the scaling stage, so it is counted under `Pairing`. The stage's documentation was wrong. Corrected; the counts and their records do not change.
5. A comment in `shekyl-prism/tests/entries_agree.rs` gave the probability of a key with no index as about `2^-63`. That was the estimate of the seven-bit ceiling the search no longer has; at the set's own bound it is at most about `2^-128`. The comment was wrong.
6. The estimate on `search_bound` named "the three built sets". Five are built. It gives all five where it now is.
7. The front crate's `hazmat` documentation said the low-level documentation was not yet complete, and that `verify` is the one function that checks everything. The first is no longer so; `verify_set` checks everything too. Corrected, and it now names which interface call is which low-level function.
8. The specification's "Refusals and cost" agrees with the table in order. It gained the two sentences of 1 and a pointer to the table; nothing in it was wrong.

What each low-level function assumes. `basis_hint`: that the coefficient is a key's (not zero, not a root of four), which `KeyIdentity::decode` establishes; otherwise it runs the same search on a curve that is no key. `challenge_degree` and `degree_is_prime`: nothing; they test the scalar themselves, to a bound wider than a challenge's, and `ChallengeScalar::derive` is what keeps a scalar in range. `ChallengeScalar::degree_is_prime`: that the set is the one the scalar was derived at, which the value does not record. `KeyIdentity::decode`, `Response::decode`, `checked_response`, `PreparedKey::prepare`: nothing. `verify_prepared`: nothing beyond its two types, each made only by the function that checks it. `BasisHint::from_c_byte`: nothing is searched or tested, and the verifier never calls it.

The standing test (Ran, build VM). `the_verdict_does_not_depend_on_the_sign_of_the_lifted_basis`: on each of the 113 committed honest signatures, the pairing and both chains accept with the lifted pair as it is and with both points negated, and the pairing refuses with one negated. Passed, 22 s in release and in debug. Ledger C19. The two tests that built the same lift from a vector share one helper with it.

The five binaries, for T3 (Ran, a search of the scripts, the workflows and the documents for each name).
- `degree_check`: answers whether each challenge degree on its input is prime. Run by `scripts/differential_prime.py`, which the nightly runs against `sympy` and a person runs locally.
- `even_basis`: prints the basis Rust derives from a coefficient, and samples coefficients that have one. Run by `scripts/check_even_basis.py`, which CI runs on 100 keys against the C reference.
- `s5_challenge`: prints the verifier's challenge scalar and whether its degree is prime. Run by the Sage accept model and differential (`scripts/sage/`), by a person with the Sage container; `scripts/export_s5_vectors.sh` builds it.
- `verify_bytes`: one verdict a line for vectors on its input. Run by `scripts/sage/differential.sage` and `scripts/regenerate_salted_vectors.py`; `scripts/export_s5_vectors.sh` builds it.
- `s5_vector`: prints a challenge scalar for a key and a salt under a fixed message. Run by nothing: no script, workflow or document invokes it. Ledger O25.

Costs a sender chooses with no measurement (ledger O24). The basis search at its longest, and the challenge hash against the message's length. The rows of O23 have none either, having no input.

Mutants (Ran, build VM, `cargo mutants --list`, line and column removed, compared with `dev` at `85b5eea`). `prism-verify`: 772 at `dev`, 770 here; the two gone are the two of `search_bound`'s body, and no mutant is new. `shekyl-prism`: 107 and 107, the same list. So no new mutant exists to be explained, and no run of them was needed. No entry of `docs/lab/MUTANTS.toml` names a function this part changed.

Anchor. (Ran, build VM, at `acfa020`, the head of the source changes; the commit after it changes `docs/` alone.) `cargo test --workspace`: 277 passed, 0 failed, 2 ignored, in debug and in release; `dev` at `85b5eea` has 274, and the three more are the standing test, the `Model` test and the crate's doc test. The verifier's 115 tests with `research-reduced-width`: passed. The four documentation steps with warnings denied: built. At the commit before two documentation sentences changed and not run again on the VM: the counter tests (3 and 1), the research-boundary check and the counter, vectors, upward-edge and oracle isolation checks with their self-tests, and Clippy with warnings denied for the workspace, the counter's feature set and `prism-compare`'s experiments; all passed. Clippy for the verifier with the research feature and the fuzz crate's build: clean (dev box). The three count records regenerated and checked: the digest line of each and nothing else. No new dependency, no `unsafe`. Not run: the 1,000-pairs comparison of `prism-isogeny`, whose crate this part does not touch, and the two tests that need the C reference built (`prism-signer`, `prism-compare`), which CI runs; their change is a `use` line each.

Not done here. The tool binaries (T3). The feature-gated mutation pass (T2). Mutation coverage of `prism-isogeny` (O20). Any change to what is accepted or refused, or to the order of checks. Signer work.

Rulings on this part (Rick, 2026-11-20, after the reviewer's read of the pull request at `bdf2db0`, which asked for no change). The two sentences added to the specification stay: it was incomplete on two refusals, and stating them is the correction. O23, the ten refusals no test reaches: before the beta, after the signer exists; each needs an input that reaches it or an argument that none can. O24, the longest basis search and the challenge hash against the message's length: before the beta, by a measured worst case in the benchmark record and not by a change of design. O25, the binary nothing runs: before the beta, with T3, as recorded. Signer work does not start from this part: a refresh of the signer plan comes before its first brief.

Corrections: 2026-11-20, the code-quality review of this part. The section "Which rows the tests reach" left the crate documentation. The list of rows no test reaches stays in this entry and in O23; the crate documentation keeps the rule that a row with no known input is still a refusal, and points at O23. The sentence on rows 25 and 27 states the fourth-root condition and no longer names `accept.rs`. The two tests that walk every honest vector share `for_each_honest_vector`. The specification's pointer at the table no longer says the crate documentation records which rows the tests reach.

Corrections: 2026-11-20, Copilot on the pull request. The cost column understated three steps. Row 14 repeats the basis search of row 12, and the key chooses its length. Row 20, after the inverse, multiplies by `q⁻¹`, and that scalar multiplication follows the bits of the inverse. Rows 21 and 22 search at most eight candidates and return at the first hit. The research module's disclaimer now says that `verify_width` at the set's full challenge width is `verify`; `the_full_width_is_verify` holds that on the level I primary vector, and CI runs every test of that module. The operation-count records move in their source digest only.

## 2026-11-21 — Signer stage 1a: what each of the signer's constants is, before a generator is written

Question. The signer needs constants that depend on the prime. The C reference ships them as generated files for three primes and its generator is not in its tree; `sqisign-rs` generates some for the three round-3 primes. Before we write a generator for five primes: what is each constant, what fixes it, which does our signer need, and where is there a value to compare with?

Rule (the brief of 2026-11-21, with rulings G1 to G6 of the same day, recorded in the ledger). A specification part: `docs/SIGNER_SPEC.md` opens, with section 1. No Rust, no script and no data file is added or changed. The rows are in mathematical terms; a row that can only be said in the C's terms is reported as such.

Expected before reading. That most of the generated files would be needed; that the starting basis would be an arbitrary output of the missing Sage script, with no rule to recover (the O21 case again); that `sqisign-rs` would cover the two new primes for most items.

What was read (Read: in the pinned sources, checkable there; nothing in this part is Ran, because no script or output is committed). The nine headers, six sources and the parameter file of each of `lvl1`, `lvl3`, `lvl5` at `87fad7d`; the code from `protocols_keygen` and `protocols_sign` down; our exporter `scripts/c/export_s5_vectors.c`, through which the committed salted vectors are regenerated; `sqisign-rs` at `7a4a01b` (`tools/gen-precomp` and the files it wrote); the 3.0 specification's Section 4.7 and Appendix B; the paper's Sections 2.3, 3.3, 5 and 7.1.

Results.

- **62 items; 15 needed, 10 the verifier's crates already hold, 1 undecided, 36 not needed** (Derived from the table, `docs/SIGNER_SPEC.md` 1.3 and 1.7). 22 of the 36 have no reader on any path. The first expectation was wrong.
- **Our signing path is not the reference's** (Read). The reference signs at the composite norm `q(2^a − q)` and reaches `quat_represent_integer`. Our exporter samples at the prime norm `q` and never does. So the generators of the quadratic suborder (`z`, `t`, `q`), the representation bound and the prime cofactor are not our constants. Three functions that read generated constants have no caller, and `find_uv` is declared and not defined.
- **The starting basis has a rule, and it is published** (Executed, not committed). It is Algorithm B.1 of the 3.0 specification, which `sqisign-rs`'s generator names. A plain Python implementation of it gives the reference's three stored coordinates at `p248`, `p376` and `p500` (candidates `m` = 11 and 12, 10 and 12, 4 and 5). The second expectation was wrong, and this is the best result of the part: the basis at `p324` and `p664` can be generated from a written rule and checked against a second implementation. What the three values do not show: all three take the last branch of the rule's final step, and no accepted point has an order missing a prime of the cofactor (ledger O27).
- **The matrices** (Executed, not committed). `action_i` and `action_j` are the actions of `(x, y) ↦ (−x, i·y)` and of conjugation on that basis, checked on points at the three sets, with columns as images. The six matrices satisfy `M_i² = −1`, `M_j² = −p`, `M_k = M_i M_j`, `gen2 = M_i`, `2·gen3 = M_i + M_j`, `2·gen4 = 1 + M_k`. For the halved generators those identities with trace, determinant and square are not enough: of the 16 matrices that differ from `gen3` only in top bits, 4 pass them all, at each set. Their test has to be on points, through a half of each basis point.
- **The two oracles agree where they meet** (Executed, not committed). At `p500`: three coordinates and six matrices, element for element, after decoding the reference's Montgomery-form words and `sqisign-rs`'s little-endian bytes.
- **`sqisign-rs` is an oracle for less than expected** (Read). The basis, the six matrices and `e − 2`. It implements SQIsign 3.0, whose norm equation is another algorithm with computed bounds, and whose level constants follow that specification's formulas: at the shared prime its primality rounds (96), its box (19) and its secret norm differ from the reference's (32, 64, the next prime after `2^1024`). The third expectation was half wrong.
- **Five needed constants have no oracle at the two new primes and no formula** (ledger O26): four bounds that are one constant at the reference's three sets, and the secret ideal's prime norm, for which a rule is proposed and a ruling is needed.
- **A key's bytes depend on a random index** (Read; ledger O28). The signing chains pick the codomain's Montgomery model at random, and a key has no canonical model. Found while filling the "what bytes does it change" column: the column could not be filled truthfully for keys.
- **Two smaller facts** (Read). The reference's signing passes `q` as the cofactor of its composite-norm sampling (O30). The signing chains differ from the engine's verification chain in three ways: no extra torsion, a splitting accepted at any of the ten structures where verification requires one, and a random change of basis by one of six matrices the engine's port leaves out.

Rows stated only in the reference's terms: two of the 16 needed or open. Item 25, the chain's exponent `e − 2`: the 3.0 specification explains its `f − 2` by the two bits of extra torsion its chain takes, and the pinned reference calls the translation's chain without extra torsion, so the reason for the value here is not understood. Item 43, the six normalization matrices: "a random Montgomery model" is the reference's header's description, and the correspondence of the six matrices to the six models was not verified. Among the items not needed, 21 (a bound in a function nothing calls) and 27 and 28 (parameters of a function that does not exist) are described by where they sit in the code.

Not done. No value was generated at `p324` or `p664`. No committed test exists for any "Executed, not committed" statement; `docs/SIGNER_SPEC.md` 1.8 lists each as a test of stage 1b. The plan's finer stage names (2a to 5b) were not used: the plan file is not on the development machine, and the table names stages 2 to 5 by layer.

Who. Rick ruled G1 to G6 and set the part. The reviewer wrote the brief. The coding agent (Claude Code, `claude-fable-5-2`) read the three code bases and the two documents, ran the scratch checks, and wrote the section and these records. `sqisign-rs` (Anchorage Labs, MIT and Apache-2.0) is the source of the pointer to Algorithm B.1 and of the halving construction for the two halved generators; `CONTRIBUTIONS.md` has the credit.

Addition, 2026-11-21, after the review of PR #39 at `9f6a2be`.

- **The basis rule at all five sets** (Executed, not committed; and independently the reviewer's own implementation, also uncommitted, 3.6 s for five primes). `p324`: candidates 2 and 3, third branch. `p664`: 9, then 19 refused as dependent on `P0`, then 20, and the second branch, the exchange. Both equal `sqisign-rs` on all three coordinates. So the second and third branches of the last step are each exercised with an oracle and the first at no set, and at no set does an accepted point have an order missing a prime of the cofactor. The entry above said the two new primes were not run; they now are, by two implementations that agree, and stage 1b commits it.
- **Rulings (Rick).** R1: the secret norm is the next prime after `2^(2·WIDTH_BITS)` at all five sets, stated with the bound `p²` and no level. R2: the four bounds (32, 64, 17, 20,000) are the values at all five sets, starting values, provisional at `p324` and `p664`, gated on stage 3's measured failure rates, fixed at the three reference primes for replay. R3, not ruled: the key's Montgomery model, looked at again at stage 3; the reviewer's lean is in ledger O28.
- **Six corrections the review asked for**, all in the documents: the ledger's header names the two labels this part introduced; step 5 of the basis rule says why comparing the points of order 2 is the pairing test of Algorithm B.1; the secret norm's bound is level-free; the five-set table; what the 3.0 specification does with the codomain's model (the largest of the six, its Algorithms 4.126 and 4.96, where D5 takes the least); and what a canonical key does to replay against the reference.
- **Plan amendments (the reviewer's).** Stage 3 is Cornacchia, the translation's norm equation, and sampling an ideal of prime norm with the equivalent prime-norm ideal, with no integer-representation step. Stage 4 gains a first part, the engine's forward chain as the signer needs it, which raises the weight of O20. Stage 1b prefers plain Python to Sage. The question of item 25 (`e − 2`) goes to stage 4's section with O29; the value is kept.

Corrections: 2026-11-21, Copilot on PR #39 (`1c7629a`). Two findings, both valid. (1) The section called the 400,000 of the norm equation the point where "the whole search stops". It counts passes of the outer loop; two loops inside a pass (the generator's rejection loop and the step to the next multiple coprime to the norm) have no cap in the pinned reference, so it bounds neither the running time nor termination. Item 26's row and the tunables table now say "a budget of passes". (2) The section said the verifier accepts any nonsingular coefficient other than 0 as a key. It also requires a basis index inside the search bound and the named points to be a basis of the full torsion (a key that fails those is `Basis`; ledger O15 is what that asks of key generation). 1.6 lists all four; its point, that none of them is a canonical model, stands.

## 2026-11-21 — Signer stage 1b: the constants generated from their definitions, at five sets

Question. Stage 1a wrote what each signer constant is and checked the rules with scratch scripts it could not commit. Can one script generate every needed constant at the five sets from the definitions alone, agree with both other code bases wherever they have a value, and be tested where no reference value reaches?

Rule (the brief of 2026-11-21). One Python script, standard library only. Output under `prism-vectors/data/signer/` with the existing manifest. The oracle values committed as extracted, with provenance, and never read by the generating path. Every test of `docs/SIGNER_SPEC.md` 1.8 committed. A Rust reader, and one Rust test in `prism-isogeny` as a second implementation. No signer crate, no change to a verifier code path, no change to `prism-field`.

Expected before running. That the basis and the six matrices would agree with the oracles (stage 1a's scratch run and the reviewer's had). That toy primes would reach all three cases of the rule's last step. That the engine's test would pass first time, the data being right.

What was built. `scripts/signer_constants.py` (`--write`, `--check`, `--selftest`, `--extract-c`, `--extract-sqisign-rs`); eight data files; `prism_vectors::signer`; `prism-isogeny/tests/signer_constants.rs`; the CI steps (the lint job, the aarch64 test job, the job with the C reference's submodule, the nightly's sympy check, `scripts/ci/check_signer_primes.py`). Python 3.13.5 on the development machine and on the build VM; the script needs 3.8.

Results.

- **Every generated value equals its oracle** (Ran, `--check`): 17 values a set against the C reference at `p248`, `p376`, `p500`, 10 a set against `sqisign-rs` at `p324`, `p500`, `p664`, and the two oracles with each other at `p500`. **No value differed from an oracle at any point of the work.** The first complete run of the generator was already equal everywhere.
- **The halves** (Ran). Over `F_{p⁴} = F_{p²}(t)`, by three square roots: `x_H = x + r₁r₂ + r₂r₃ + r₃r₁`, `y_H = ±(r₁ + r₂)(r₂ + r₃)(r₃ + r₁)`, the sign found by doubling. Plain Python was enough. The one fault on the way was the script's: its first version also tried both signs of `r₃`, found two halves where it asserted one (a half of `−R` has the same `x` as a half of `R`), and stopped on its own assertion before any value was produced. Each image is computed from two different halves and compared; on each half the maps over the extension are held to `i² = −1`, `π² = −p`, `iπ = −πi` first.
- **4 of 16** (Ran): for both halved generators, at all five sets, four of the sixteen top-bit candidates pass every matrix identity. The three wrong ones are refused on points, and by the oracle comparison when planted in the generated text.
- **The first case of the rule's last step cannot be reached** (Derived, and Ran at 65 toy primes and the five sets; ledger C22). The second expectation was wrong, and this is the part's finding against the specification: 1.4.1 said the first branch was "untested by any reference value", and it is untestable by any search. A sweep of 138 toy primes found none; the reason is in which of `x − i`, `x`, `x + i` is a square along `x = 1 + m·i`, and is now written in 1.4.1. The case is kept, as published, and called directly.
- **Toy primes** (Ran, `--selftest`): `(e, f)` = (3, 1), (3, 9), (3, 25), (4, 5), (3, 33), (3, 91), (4, 57), (11, 3); 1.4.1 has what each reaches. Where an order misses a prime of `f`, the two readings of step 4 are required to differ, and do.
- **The next prime** (Ran). Baillie–PSW as the verifier specifies it, in the script. Below `2^512 + 75` the refusals are 67 by the sieve, 6 by the base-2 test and 1 by the Lucas test: that one is `2^512 + 1`, the Fermat number `F₉`, a strong pseudoprime to base 2 with no small factor. sympy 1.13.3 on the development machine names the same five primes; the nightly installs 1.14.0.
- **Run time of `--check`** (Ran). Development machine, one thread: 1.0, 1.5, 2.8, 5.7 and 11.5 s to generate `p248`, `p324`, `p376`, `p500`, `p664`; 22.7 s to generate and about 28 to 32 s in all with the properties and comparisons. Build VM, at nice 10 beside other lanes' runs: 3.7, 5.5, 9.8, 14.6, 34.3 s; 95.5 s in all. The CI runners' figure is in the pull request once they have run. Well under the five minutes at which regeneration would move to the nightly.

**The engine's test failed, and the cause was not the data** (Ran; ledger O31). The third expectation was wrong in a way nobody expected. The first build-VM run: test-profile tests 74 passed and 3 failed before the run stopped; release all passed. The three were the new test at `p324`, `p500`, `p664`, at "x(P0 − Q0)": neither sign of `Q0` gave the committed third coordinate, while the script, both oracles and the release build agreed on it. Followed down: inside the test, a closure given a point by value received another value. Reduced first to this repository's types, then to a program with no dependency at all, in a fresh crate:

```rust
// No crate of ours: a Copy struct of arrays, and a function that changes its by-value argument.
#[derive(Clone, Copy)]
struct Big { x: [u64; 12], y: [u64; 12], z: [u64; 12] }

#[inline(never)]
fn churn(mut point: Big, times: u32) -> Big {
    for round in 0..times {
        for k in 0..12 {
            point.x[k] = point.x[k].wrapping_mul(6364136223846793005).wrapping_add(round as u64 + k as u64);
            point.y[k] ^= point.x[k].rotate_left(7);
            point.z[k] = point.z[k].wrapping_add(point.y[k]);
        }
    }
    point
}

fn make() -> Big {
    let mut b = Big { x: [0; 12], y: [0; 12], z: [0; 12] };
    for k in 0..12 { b.x[k] = 7 + k as u64; b.y[k] = 11; b.z[k] = 1; }
    std::hint::black_box(b)
}

#[test]
fn plain_closure_then_closure() {
    let q = make();
    let top = |p| churn(p, 3);
    let t = top(q);
    let ident = |v: Big| v;
    let back = ident(q);
    assert_eq!(back.x, q.x, "t.z[0] = {}", t.z[0]);
}
```

rustc 1.94.0 (4a4ef493e 2026-03-02), x86_64, Xeon E5-4650 v4. What was run, and what each gave:

| Build | Result |
| --- | --- |
| this workspace's test profile (`opt-level = 1`, debug assertions, overflow checks) | fails |
| the same at `opt-level` 2, and at 3 | fails |
| the same with debug assertions off; with overflow checks off; with `CARGO_INCREMENTAL=0` | fails, each |
| the same at `opt-level = 0` | passes |
| release | passes |
| release with debug assertions, with overflow checks, with debug information, with 256 codegen units, one at a time | passes, each |
| release with incremental compilation on | fails |
| the fresh crate with no dependency, its tests at `opt-level = 1`, incremental on and off | fails |
| the fresh crate at `opt-level = 0` | passes |

The first seven rows are of the reduction to this repository's types (a closure that calls `jac::dbl_iter`, then an identity closure). The program above was run in the workspace at `opt-level` 1 and 3 (fails) and 0 (passes), and in the fresh crate. Variants of the workspace reduction, in the test profile: with the function called directly and no first closure, it passes; with a function in place of the second closure, it passes; with the first closure's parameter typed, it fails; reading the variable directly after the first call is correct. So the second closure is handed the first call's copy, which the callee changed, as it may.

Not established: which settings together decide it (release passes and release with incremental compilation fails, yet the test profile fails with `CARGO_INCREMENTAL=0`); whether it is known upstream; aarch64. Why `p248` and `p376` passed in the full test while `p376` fails in the reduction is not understood, and nothing was concluded from which sets fail. The engine's test is now written with functions and passes in both builds. What this means for every other test built with this profile is ledger O31, for Rick.

One more thing happened here and is recorded because the rule is that it does not: while this entry was being written, a shell quoting mistake ran the workspace's tests once on the development machine, which is for edits and checks only. They ran to the end. Nothing was measured from that run and nothing here rests on it.

Count records. The three records' source digest covers `prism-vectors` and `prism-isogeny`, so it moved; regenerated on the build VM by `scripts/op_counts.sh`. All three differ from `dev` in that digest line and in nothing else (`1842250a…` to `0047f327…`): no count and no verdict moved.

Anchor (Ran, build VM, at the head of the source changes, the third run there; the first had the three failures above, and the second passed before the test's comment and the script's last corrections). `cargo test --workspace`: 287 passed, 0 failed, 2 ignored, in the test profile and in release (277 at `dev`; the ten new are the five engine tests of the constants, a test of the engine test's own byte addition, and four of the reader). Clippy with warnings denied and the documentation build of the six library crates: clean. `signer_constants.py --selftest` and `--check`: pass. On the development machine: `--extract-c` and `--extract-sqisign-rs` give the committed oracle files; the manifest, the vectors-isolation and the no-upward-edge checks pass.

Findings against the specification, fixed in this part: 1.4.1's first case (above); 1.4.3 did not say how a half is taken (now it does); 1.4.6 did not say what test "the next prime" uses (now it does); 1.8's four unknowns are answered; and every "Executed, not committed" is "Ran".

Not done. The re-extraction of `sqisign-rs`'s values is by hand (ledger O27's remaining line). No proof of primality for the five secret norms (O19).

Who. Rick ruled R1 and R2 and set the part. The reviewer wrote the brief, with the tool, the placement, the shape and the wargame. The coding agent (Claude Code, `claude-fable-5-2`) wrote the script, the reader, the test and these records, found the unreachable case and the opt-level 1 fault, and ran everything.

Addition, 2026-11-22, after the review of PR #40 at `59387be`.

- **The compiler fault is known and fixed upstream** (Read: the issue, the pull request and the test on GitHub, 2026-11-22). rust-lang/rust issue 155241, opened 2026-04-13 against rustc 1.94.0, labelled a miscompilation and a regression from stable to stable; first wrong result in stable 1.77.0 by the reporter's bisection. Closed 2026-04-22 by pull request 155343, milestone 1.97.0, no backport label. Its description, an argument passed indirectly through a hidden pointer that must be copied first, is what the reproduction above shows. Its regression test has a closure case and a plain function called twice with the same value, so the engine test's rewrite to functions avoids the form that failed and does not avoid the fault's class. The reviewer ran the dependency-free program on rustc 1.97.0: it passes at every `opt-level` and in release. Not run by anyone: the reproduction on 1.96 and on 1.97 side by side, which is what would show the two are one fault.
- **The entry's "Not done" said the fault was not reduced to a program with no dependency.** It was, in the same entry; the sentence was left from an earlier draft and is removed.
- **Acceptance 4 of the brief is amended by the reviewer** to "every branch a search can reach, and the unreachable one called directly", which is what the self-test does. The derivation of the unreachable case (ledger C22) was followed step by step in review and holds. The dead lines 23 and 24 of Algorithm B.1 join the list of remarks for the SQIsign authors.
- **Reviewer's checks, on rustc 1.97.0**: the script's self-test and check pass (26 s); `--extract-sqisign-rs` on the reviewer's own checkout at `7a4a01b` gives the committed file, which is the by-hand step of ledger O27 done a second time; sympy names the five secret norms; the ten new Rust tests pass.
- **R4, ruled by Rick 2026-11-22 as the reviewer recommended**: no upstream report; the test profile stays at `opt-level = 1`; a toolchain part before signer stage 2. Ledger O31 and the rulings list have it.

Corrections: 2026-11-22, Copilot on PR #40. One finding, valid, and it uncovered a larger fault of the same kind. It said that `--check` tested one wrong top-bit survivor against an oracle at two sets, that the count of 4 in 16 was never taken, and that the variants were tested on points only at toy primes, while the specification claimed all of it at five sets. All true of the head it read. The cause: an edit of 2026-11-21 that added the squareness checks replaced a span of the script that ran from one line to another and took with it, unnoticed, the block between them: the matrix identities, each matrix on points, the range of the entries, and the count. The script's own generation still asserted the identities and the actions, and the oracle comparison still ran, so no wrong value could have been committed; but four properties the specification marks Ran were not run by `--check` between that edit and this one, and the 4-of-16 count rested on the run made before it. Restored and widened: at each of the five sets `--check` now holds the identities, each of the six matrices on points, every one of its fifteen top-bit variants refused on points, the count of 4 for both halved generators, and each of the three wrong survivors of each generator refused by every oracle that has the set (36 planted, 36 refused). A corrupted copy shows the check sees it: with a wrong `gen3` at `p248` the properties report two failures. The lesson is the one already in this lane's notes about replacing a span by script: read the removed lines before committing.

Run time, with those checks (Ran). Before them, on CI: 34.7 s on x86_64 and 38.1 s on aarch64 (per set 1.4, 2.1, 3.7, 7.3, 14.8 s and 1.6, 2.4, 4.2, 8.2, 16.3 s to generate). With them, on the development machine: 22.8 s to generate and 57 s in all. The engine's test of the constants passed in the test profile on both CI architectures.

## 2026-11-22 — The toolchain part: Rust 1.97.1, and canaries of the fault of O31

Question. rustc 1.94.0, the pin, can pass a value through the caller's own copy (ledger O31). Ruled R4 and the pin's release: move to 1.97.x before signer stage 2. Which release exactly; does the fault go; does anything this repository measured move with the compiler; and what does the new compiler bring with it?

Rule (the brief of 2026-11-21). The pin, every workflow line and `rust-version` move together; two canaries of the fault, seen against 1.94.0 before the pin moves; whatever the new compiler's lints ask for, fixed; the counts, the verdicts, the tests and the mutants compared across the change; the known miscompilations of the new release searched and recorded. No signer work, no `opt-level` change, no dependency bump not forced by the toolchain.

Expected before running. That 1.97.1 is the release. That the closure canary fails on 1.94.0 and the plain-function canary fails too. That no count, verdict or mutant moves. That the new compiler raises a few lints.

**The release** (Read: the release notes at the tag `1.97.1`, the announcement in the blog repository, and the tags of rust-lang/rust, 2026-11-22). 1.97.1, of 2026-07-16, is the latest 1.97.x (the next tags are 1.98.0, 1.98.1, 1.99.0, 1.99.1, 1.100.0). Its notes: "Fix miscompilation in LLVM optimization (#159035). This backports an LLVM submodule bump to include the LLVM-side fix and a revert of the rustc change that is one known trigger for the bug." Its announcement adds that "the underlying miscompilation has been present since at least Rust 1.87." Issue 159035 is a segfault at `-O` on 1.97.0 and 1.96.1 in a match on a nested enum inside an `Option::map`. 1.97.0 has the fix of O31 (pull request 155343 is an ancestor of both tags). So 1.97.1, as the reviewer read it.

**The canaries on 1.94.0** (Ran, build VM, x86_64, `prism-field/tests/toolchain_canary.rs` at `69e6d0d`, the pin still 1.94.0):

| Build | Closure form | Plain-function form |
| --- | --- | --- |
| test profile (`opt-level = 1`) | fails | passes |
| test profile, `CARGO_INCREMENTAL=0` | fails | passes |
| test profile at `opt-level` 0 | passes | passes |
| test profile at `opt-level` 2 | fails | passes |
| test profile at `opt-level` 3 | fails | passes |
| release | passes | passes |
| release with incremental compilation | fails | passes |

The second expectation was wrong. The plain-function form, the first case of upstream's regression test, passes everywhere on the compiler that has the fault. Three more shapes were tried beside it in a scratch crate, at `opt-level` 0 to 3, in release and in release with incremental compilation: a callee that changes its copy and lets the change escape through `black_box(&mut _)`; a callee with no return value whose write is kept by `black_box`, then a reader; and the closure form's two closures passed through a function that takes `impl FnOnce`. All passed. Upstream's test checks the compiler's output and not a run, so it never claimed the shape misbehaves when run. The canary is kept and documented as a guard of the class, not a detector.

**The canaries on 1.97.1** (Ran, build VM, at `522d116`): both pass in all seven builds of the table. On CI: both pass in the test profile and in release on x86_64 and on aarch64 (pull request #41 at `57e4bd4`, the jobs `test-x86_64` and `test-aarch64`, each test named in the log four times, two per profile).

**The new compiler's lints** (Ran, development machine, 1.97.1): `cargo fmt --check` on both workspaces, the three Clippy passes CI runs with warnings denied, the four documentation builds with warnings denied, and Clippy on the fuzz crate: all clean. The fourth expectation was wrong: 1.97.1 raised no lint here, so nothing was fixed and nothing allowed.

**What must not move** (Ran, build VM, at `522d116`):

- The three count records, regenerated by `scripts/op_counts.sh` on 1.97.1: every count and every one of the 2,742 negative verdicts equal; the source digest alone moves (`0047f327…` to `d12b872d…`, because the canary file is new under `prism-field`).
- `cargo test --workspace`: 289 passed, 0 failed, 2 ignored, in the test profile and in release (287 at `dev`; the two new are the canaries). The thousand random pairs a set in release, run by name: passes.
- `signer_constants.py --selftest` and `--check`: pass.
- `cargo mutants --list` on 1.97.1: 833 mutants of `prism-verify` and `prism-field`, 107 of the front crate.
- CI: 17 checks pass at `57e4bd4`, among them `deny` (`cargo-deny`), `c-reference-pin`, `c-vectors` and `native-signer`, which rebuild the C reference's vectors and run the native signer's comparison under the new toolchain, both `op-counts` jobs, and the lint job's step, which reports "15 workflow pins, rust-toolchain.toml and rust-version are 1.97.1". The generator's `--check` took 52.4 s on the x86_64 runner.
- One full nightly at the branch (run 44979176763), compared with the last on `dev`: success, every job: the sixteen mutation shards and the two of the front crate, coverage, the big-endian run, the full C rebuild, the seven fuzz targets (built with the nightly compiler, as always), and the prime differential, which now also asks sympy for the five secret norms. The comparison with the last nightly on `dev` (run 44914160244 at `9b33be6`; no source or test of `prism-verify`, `prism-field`, `shekyl-prism` or `prism-testkit` changed between it and this branch's base, the canary aside, which mutates nothing) was made by a script that reads each shard's `outcomes.json`, keys a mutant by its file and its text with the line and column taken out, and compares the two runs' statuses one by one: 940 mutants in each, 549 caught, 115 missed, 274 unviable and 2 timeouts in each, and **no mutant whose status differs**, none present in one run and not the other, and no timeout that moved. The third expectation held. Shard time: the slowest mutation shard took 46.3 minutes on 1.97.1 against 47.7 on 1.94.0 (median 29.8 against 34.4), under the hour, so the shard count stays. No tool needed a new version: `cargo-mutants` 27.1.0, `cargo-deny` and `cargo-fuzz` 0.13.2 ran as they were.

**What 1.97.1 brings with it** (ledger O32). A search of upstream's issues labelled as miscompilations, made by a research agent of this session and checked here against the code. At least nine known miscompilations are in 1.97.1 with shapes ordinary safe code can have, among them a hand-written clamp folded wrong at `opt-level` 1 and 3, and a carry folded to false when the same addition was made through `Add` (issue 163779). That one came in 1.95.0, so 1.97.1 has it and 1.94.0 did not. None of the shapes was found in this code by reading, and the ledger row lists each with how it was looked for. No stable release has all of their fixes. Moving the pin traded a fault this code is known to trigger for faults it is not known to trigger; that is the record, and the next move of the pin is to be weighed against O32. The reviewer's ruling on it (2026-11-22): O32 is a standing watch list, re-read with its search and date before any move of the pin and before the beta; the stack-frame item stays open; no canary is added for faults this code has no shape of, because the verdict anchor, the count records and the comparisons with the C reference, re-run under any new compiler, are the defence by design; and that the closure canary's failure on 1.94.0 is shown on x86_64 only is acceptable.

Not done. Windows. A measurement of stack frame sizes (one fault needs a frame over 32 KiB). aarch64 runs of O32's reproducers. Benchmarks are not re-measured: `docs/BENCHMARKING.md` says every figure in it is of 1.94.0 (O7).

Who. Rick ruled R4 and the 1.97 pin. The reviewer wrote the brief and read "1.97" as 1.97.1. The coding agent (Claude Code; `claude-fable-5-2`, and from this part `claude-opus-5-5`) wrote the canaries, moved the pin, ran everything, and wrote these records; a research agent it started searched upstream's issues. The structural-cleanup lane of `shekyl-core` ran the reproduction on 1.94.0 and 1.97.0 (ledger O31).

## 2026-11-22 — Signer stage 2a, step 1: the specification of the integers, and what the reference's integers reach

Question. The signer's integers are to be fixed-width (S5). How wide, at each set, before any algorithm above them is written? And what does the reference, whose integers grow to fit, actually reach?

Rule (the brief of 2026-11-22). Step 1 is the section alone (`docs/SIGNER_SPEC.md` 2.1), pushed and reported, and the crate waits for its review (G3). The width is derived, by consumer, and measured in the reference at the three sets it has; `sqisign-rs` is read as an oracle. The formula is to be derived and not fitted, with the margin at `p324` and `p664` stated.

Expected before running. That the reference's largest integers are in its lattice normal form, from the determinant it reduces modulo, several times what any method needs. That the value that binds is the Gram matrix of an ideal before reduction. That five times the length of `p` is about right, since that is `sqisign-rs`'s rule.

**The instrument** (`scripts/c/ibz-trace.patch`, `scripts/build_traced_reference.sh`, `scripts/measure_integer_widths.py`). A patch to a copy of the pinned tree: each of 25 `ibz_*` functions that write an integer is renamed and wrapped, and the wrapper records the bit length written and its return address. The record is written at exit, and also from a handler of SIGFPE, SIGABRT, SIGSEGV and SIGTERM, because the pinned reference is known to divide by zero on some seeds and has loops with no cap. Addresses are resolved with `addr2line -i`; the build has `-g`, no PIE and no sibling-call optimization. Where the link-time optimizer kept no inlining record, a row is the emitted function and stands for what was inlined into it.

Two things were wrong in the first draft of the driver and were caught before the run (the session's advisor model read the plan): the challenge scalars were random odd numbers, so `q` was almost never prime and the signing runs would have walked a path the protocol never takes; and a run that crashed would have left no record. The scalars are now the first odd `s` at or after a derived starting point for which `q` is prime, and `s` is the smallest such for the first signature of each key.

**The runs** (Ran, a shared build VM, two cores, beside other lanes' work; 43 minutes). 256 key generations and 2,048 signatures at each of `p248`, `p376`, `p500`. Every run returned 0: none failed, none was stopped by the time limit. A run of the first 64 keys of the same sequence, made before, is a subset of this one and not a replication of it: four times the runs moved the largest value of a class by at most 7 bits.

| Largest integer written, bits | `p248` | `p376` | `p500` |
| --- | ---: | ---: | ---: |
| Key generation | 12,746 | 19,188 | 25,531 |
| Signing | 12,328 | 18,767 | 24,953 |
| With the reference's method set aside (class C of the section) | 1,268 | 1,911 | 2,527 |
| `need` of the section | 1,553 | 2,329 | 3,069 |

The first expectation held, and by more than expected: 49 to 51 times the length of `p`, against about 6 for what the objects need. The second held: the largest value that is not the reference's method is the Gram matrix in `quat_lideal_reduce_basis`, `2·b(N) + 4` bits for the norm `N`, in signing, where the ideal reduced is the intersection of the challenge ideal with the secret one. The third was wrong for this protocol: five times the length of `p` is 20, 30 and 40 limbs at the three sets, below `need` at each (25, 37, 48), because our response ideal has norm near `p²` where SQIsign's and salt-PRISM's have a norm tied to the security level. `sqisign-rs`'s generator says as much in a comment, for exactly our two round-2 primes.

**A bound of the first draft that the measurement refuted.** The draft bounded "the norm equation" at `2.5·L + 80` bits and the table showed 755 bits against 707 at `p248`. The row of `quat_qlapoti` has the step to the shortest equivalent ideal inlined into it, and the 755 bits are that step's product of the ideal's norm with the new norm. The section now compares that row with the bound of the step (its row 8) and keeps the norm equation's own bound for the same function in key generation, where the ideal is small. Recorded because it is the comparison column doing its work.

**A method the first draft named wrongly** (the advisor model, before the push). The draft said an ideal's normal form is "computed modulo `2N`". The reference's routine and the textbook modular algorithm need a multiple of the determinant, `4N²` here, and divide the modulus by each pivot; with `2N` they are wrong, and with `4N²` their intermediates are near `4b` bits, above the width proposed. The section now names the method the budget is for: the four vectors `2N·eᵢ` among the generators, every entry reduced modulo `2N`, the modulus never divided. The same review found that a secret comparison's result and the secret key's bytes were exits the single named conversion did not count; the section now has three named exits and counts all three.

**What is not proven** (ledger O33). The reduction's intermediates, and the secret ideal's norm, for which the section proposes that key generation refuse a norm above `2^(⌈L/2⌉ + 32)`. Nothing at `p324` and `p664` is measured.

**Read.** `sqisign-rs` at `7a4a01b`, by a research agent of this session, and its report checked at the source for every statement the section makes: the type, the three limb counts, the generator's rule and comment, and what `add` and `mul` do when a result does not fit.

Not done. The crate: it waits for the section's review. A CI step that holds the patch applicable to the pinned tree: proposed for step 2. The committed table was written by the driver and the build script before their copyright headers were added; the headers are the only difference, and the patch that ran is the committed one, byte for byte.

Who. The reviewer wrote the brief. The coding agent (Claude Code, `claude-fable-5-2`) wrote the patch, the scripts and the section, and ran the measurement; a research agent it started read `sqisign-rs`; the session's advisor model reviewed the plan before the run.

## 2026-11-22 — Signer stage 2a, step 1: the review's six corrections to section 2.1

The reviewer read section 2.1 at `8524255` and approved it with six corrections, all to 2.1.2 and 2.1.3. Each was a gap in what the draft said, and none changes a width or a number.

1. The overflow mark was read at one exit of three. A comparison of an overflowed integer gave a clean secret bit, which left through its own exit with no error. Now the bit carries the mark, comparison, equality, selection and swap pass it on, and all three exits refuse a marked value.
2. The error an exit returns is itself a disclosure about a secret. It has a treatment of its own in the table's rules: unreachable by proof.
3. Sign and magnitude in the secret type: the sign is a secret bit, an addition computes the sum and both differences and selects, and a zero's sign is normalized by a mask.
4. `Debug` of the public type printed its value, and a declassified secret lives in that type. Neither type prints a value now; a value known to be public is formatted by a method with its own name.
5. "An overflow is a path the signer can take" is temporary. The aim is that it is unreachable by proof once Q4 and Q5 hold, and a retry is the defence if the proof is wrong. A retry that depends on a secret is a channel.
6. The compile-fail tests are `compile_fail` documentation tests, with no new dependency.

The reviewer's recommendations on the four proposals put to Rick (the secret norm's bound as the budget's assumption with the rule ruled at stage 5; both types wiped; three exits; the sticky overflow mark) are recorded here as recommendations. They are rulings when Rick makes them.

Who. The reviewer found all six. The coding agent (Claude Code, `claude-fable-5-2`) wrote them into the section.

## 2026-11-22 — Signer stage 2a, step 2: the integer crate, `prism-int`

Rick ruled on the four proposals of section 2.1 (2026-11-22, in session): yes to all. The secret norm's bound is the width's assumption now and the rule itself is ruled at stage 5 with the refusal probability in hand; both types are wiped and neither prints a value; three named exits; overflow in a secret is a sticky mark, carried by secret bits too. He noted the one with a later cost: if stage 5 rejects the bound, each width grows by about half, which is one constant in the code and a slower signer.

**Built.** The crate of `docs/SIGNER_SPEC.md` 2.1.6: a public integer `Int<N>` with the variable-time operations of 2.1.4, a secret integer `SecretInt<N>` with the fixed-shape ones, `SecretBit`, and the three exits. No workspace dependency. `zeroize` 1.8.2 and `subtle` 2.6.1 in the library, `num-bigint` 0.4.6 in the tests; `cargo deny check` passes. Nothing calls it: this part has no consumer, the secret-treatment table is empty, and the count of exit call sites outside the crate is zero.

**Run** (a build VM, x86_64, Rust 1.97.1).

| What | Result |
| --- | --- |
| `cargo test -p prism-int`, debug and release | 62 passed in each: 6 unit, 16 in `marks`, 2 in `oracle`, 1 in `oracle_number`, 13 in `vectors`, 24 documentation tests |
| `cargo test --workspace`, debug and release | 351 passed, 0 failed, 2 ignored, in each profile (47 test binaries) |
| `scripts/check_int_conventions.sh` against the reference build | 26,299 comparisons over 18 `ibz_*` functions, 0 differences |
| `cargo deny check` | advisories, bans, licenses, sources: ok |
| `sh scripts/op_counts.sh` | the three records change in their source digest line and nowhere else |
| `cargo mutants -p prism-int --test-package prism-int` | final code: 497 mutants, 443 caught, 53 unviable, 1 missed (second run, 45 minutes on two cores); that one removed, and `division.rs` alone again: 119 mutants, 113 caught, 6 unviable, none missed, none timed out |

The vectors passed at their first complete run. Two failures before it were faults of the oracle test's own operands (a square that could not fit one limb; a modulus that could be zero).

**What the first mutation run found** (519 mutants: 432 caught, 17 missed, 17 timeouts, 53 unviable, 59 minutes on two cores), and what was done. None is left to the record of mutants that stay. `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` were run on the development machine, and `cargo doc` with warnings denied on the build VM.

- *Sixteen timeouts in the division.* A mutant that breaks the division's invariant makes its estimate of a quotient limb enormous, and the correction loop, a `while`, counted it down one at a time. The loop is now counted to two, which is all algorithm D can need; on correct code it is the same loop. The other cause was the order of the tests: the routines that loop on a remainder ran in the same test binary as the division's own checks. They are in a binary Cargo runs later.
- *One timeout:* `partial_cmp` returning `None` made the square root's iteration endless before any test asked for `partial_cmp`. The oracle test asks first.
- *Missed, equivalent as written, rewritten:* `|` joining two halves that share no bit (three in the division, now sums); the secret comparison, three exclusive cases joined by `|` (now two selections); `value < 0` for a sign that a zero's normalization hides (now `is_negative`); a bound in a private bit accessor that no caller could reach (removed).
- *Missed for want of a test, tested:* the mark when both operands carry it; a lost limb product whose two halves are equal (`274177 · 67280421310721 = 2^64 + 1`, at every width); limbs past the width; the errors' messages.
- *Missed in the second run, equivalent as written, rewritten:* the test for the add-back, `difference >> 64 != 0`, which a shift the other way satisfied on the same inputs. It is now the borrow bit, as in the loop above it.
- *Missed and removed:* a hand-written drop of the division's scratch limb, which no safe test can see. The limb is in a wrapper that wipes itself.

**What the code showed of section 2.1.** Four statements were incomplete and are corrected in the section: the byte export needs a second refusal, for a buffer shorter than the value; the cofactor bound of the extended greatest common divisor fails when an operand is zero; a selection passes on the mark of the value selected, not of both; bytes that do not fit set the mark, since the secret type has no constructor that can fail. No width, no number and no convention changed.

**A departure from the brief.** The brief has the crate join the nightly layer job. It is a job of its own, `mutants-int`, in four shards: the crate depends on no other, so in the layer job each of its mutants would run four packages' tests that cannot reach it, and each of the verifier's 835 mutants would run its tests. In the report for Rick to reverse.

**The watch list (ledger O32)** was read against the crate's source: none of its shapes is there. Frame sizes were not measured.

**Not done, and not claimed.** No constant-time claim: the secret operations are written without a branch or an index on a secret limb, and whether the compiled code keeps that is for the last stage (O6). The wipe is shown as far as safe code can show it. The vector file is 3.3 MB, the largest text file in the repository. aarch64 is CI's: no aarch64 host ran these tests before the push.

Who. Rick ruled. The reviewer wrote the brief and the six corrections. The coding agent (Claude Code, `claude-fable-5-2`) wrote the crate, the scripts and the checks and ran them; the session's advisor model reviewed the plan before the code, and its points on the selection trait, the hand-written ordering, the add-back's vectors and the vacuous exit count are in what was built.

## 2026-11-22 — Signer stage 2a, step 2: the review's two fixes, and three rulings

The reviewer read the crate and asked for two fixes. Rick ruled on the three decisions the report of step 2 left open (2026-11-22, in session; the reviewer's recommendations, which he made his rulings).

**Fix 1: four loops were not counted.** The greatest common divisor, the extended one, the floor square root and the Jacobi symbol looped until the arithmetic said stop. The standing rule is that no loop's end rests on the arithmetic being right. Each is now a counted loop: `2·BITS` steps for Euclid and for the Jacobi symbol, `BITS` for Newton's iteration, each bound derived in the code beside its constant, and `IntError::StepBound`, a variant of its own, if the count runs out. No operand reaches that branch through the public functions. It is tested through the private function that takes the count: at one, two and three limbs and at the five widths, the least count that answers is found, every refusal on the way is required to be this one, and for Euclid on the two largest Fibonacci neighbours of the width the least count is required to be the index less two (and less one with the operands the other way round). Two signatures changed: `gcd` returns a `Result`, and `sqrt_exact` a `Result` of an `Option`, since folding a root that was not found into "not a square" would be a wrong answer and not a refusal.

**Fix 2: secret temporaries were left on the stack.** Every intermediate a secret operation names is now held in a private wrapper that writes zeros over it when the operation returns: the three magnitudes and the two selected ones of an addition, a product, a shifted magnitude, carries, borrows and flags. A selection writes into limbs its caller owns, and a swap copies in place and wipes what it selected. A test counts the wipes of each operation. Not covered, and said so in the type's documentation and in the specification: what the shared limb functions hold and return by value, the result in the place it was built before its move, arguments and registers, and the public operations run on a declassified value. No safe code clears those.

**D1: the mutation job of its own stays** (`mutants-int`). The shard time is confirmed by the first nightly.

**D2: the signer side of the front crate is behind a feature, `signer`, off by default, from now.** A node that only verifies builds no signer code: the default build graph of `shekyl-prism` holds 14 crates and none of `prism-int`, `zeroize`, `subtle`; with the feature, 17. `scripts/ci/check_consumer_build.py` holds the feature table and both graphs, with a self-test of 15 planted breaches. CI lints and documents the front crate with the feature and runs the test that requires it in both profiles on both architectures. It does not run the verifier's tests a second time with it: the feature gates one re-export, and that suite is about three minutes a profile. That is a choice inside the ruling's "second build-and-test configuration", reported to Rick.

**D3: the 3.3 MB vector file is accepted on two conditions.** It is out of the crate's package, with the test that reads it (`exclude`; the same script reads `cargo package --list`). It is written again only when an operation or a width is added; the generator's header says so. This change did not touch it.

**Run** (a build VM, x86_64, Rust 1.97.1; the VM was shared and loaded, so times are upper figures).

| What | Result |
| --- | --- |
| `cargo test -p prism-int`, debug and release | 67 passed in each: 11 unit (5 new), 16 in `marks`, 2 in `oracle`, 1 in `oracle_number`, 13 in `vectors`, 24 documentation tests |
| `cargo test --workspace`, debug and release | 356 passed, 0 failed, 2 ignored, in each profile (47 test binaries) |
| `cargo test -p shekyl-prism --features signer --test signer_layers`, debug and release | 1 passed in each; the whole front suite with the feature, once in each profile: 61 passed |
| `cargo doc`, warnings denied: `prism-int`, `shekyl-prism`, and `shekyl-prism --features signer` | no warning |
| `cargo mutants -p prism-int --test-package prism-int`, the three changed files | 194 mutants: 144 caught, 50 unviable, none missed, none timed out, 27 minutes on two cores |
| The same over the whole crate, on the final code | 529 mutants: 455 caught, 74 unviable, none missed, none timed out, 97 minutes with two at a time. The unit tests now run before the oracle's, so the earlier figures for the unchanged files did not carry over. At that rate a nightly shard of four is about 49 minutes on that VM under its load, inside the 60 and not by much: the first nightly decides whether the count goes up |
| `sh scripts/op_counts.sh` | the three records come out byte for byte as committed: no source the digest covers changed (the front crate and `prism-int` are not among them) |
| `python3 scripts/int_vectors.py --check` | the committed file is what the script writes; not regenerated |

**Two faults of the new tests, found by running them.** The first form of the Euclid test multiplied a cofactor by a Fibonacci number at full width, which does not fit: removed, and the oracle test does that check on operands of every size. The first form of the search for the least count tried every count from zero, which is the square of the bound in divisions: 31 minutes in debug at the widths of the sets. It is a bisection now, and the crate's unit tests take seconds. A third was found by the advisor's reading before the push: the helper that builds the Fibonacci pair looped until an addition refused, which a mutant of the addition would keep going for ever. It is counted.

**Not run.** The comparison with the reference's `ibz_*` functions was not run again on a build VM: no result of the crate changed, and CI's `c-vectors` job runs it. aarch64 is CI's. `cargo fmt --check` and `cargo clippy` were run on the development machine.

Who. Rick ruled D1 to D3. The reviewer found the two faults and wrote the recommendations. The coding agent (Claude Code, `claude-fable-5-2`) made the changes and ran them; the session's advisor model reviewed the plan first, and its points on the swallowed error in `sqrt_exact`, the unnamed temporaries of the comparison, and the broken documentation link in a default build are in what was built.

## 2026-11-26 — Stage 2c measurement: one home for each fact, and a paired contrast

Question: the Stage 2c harness had three copies of the basis encoding, a timer whose t treated repeated draws as independent pairs, and a division gate that profiled one row of each class. Can the measurement give each shared fact one owner, and can the published x86-64 numbers be the output of that design?

Expected: the fixtures module owns the corpus, the encoding, and the nontrivial-word rule. The release probe owns the instrument sizes and the measurement commands. One predicate owns integer hardware division. Timing contrasts each later fixture with the first row of its class, and the t of a contrast uses that contrast's repeats. The stack scan requires every planted canary word and profiles every reduction. The retired sampler's ARM file is removed rather than republished under the new statistic. No constant-time claim.

Done: this commit, on `feat/stage2c-validation`. On the development machine (x86_64, Intel Core i9-11950H, Rust 1.97.1), timing pinned to one core:

`taskset -c 0 cargo run --release --locked -p shekyl-prism --features signer --example stage2c -- timing 512`

`python3 -B scripts/ci/stage2c_timing.py` on that stdout, with `--repeats 512`

`python3 -B scripts/ci/stage2c_stack.py`

`cargo fmt --check`, `cargo clippy -p shekyl-prism --features signer --all-targets --locked -- -D warnings`, and `python3 -B scripts/stage2c_fixtures.py`.

Result: Ran. The stack log is `docs/benchmarks/stage2c/x86_64-stack.txt`. Write depth, sign-generic then prered-guard256, is 12496 and 14048, 15560 and 17480, 17352 and 19528, 22368 and 25200, 28464 and 32064 bytes at p248, p324, p376, p500, and p664. Every fixture of a class wrote to the same depth, and every fixture left residual words. The canary gate passed at each width: the run stops unless all eight planted limbs are found. Callgrind over every fixture of both classes reports 11641, 11576, 11461, 10838, and 10872 instructions and 31, 31, 31, 39, and 40 functions, and the integer-divide predicate matched nothing it visited. The timing file is `docs/benchmarks/stage2c/x86_64.csv.gz`, 23040 timing rows, 512 repeats. The strongest paired t is −2.89, at p324 sign-generic, other index 2. The summarizer's lines are in the benchmark README. `aarch64-stack.txt` remains the log from `5091c40`. The ARM timing file of the retired sampler is deleted. Derived: the paired t is the mean of one contrast's differences, times the square root of the repeat count, divided by their sample standard deviation. Open: constant time (G7), spill erasure, and an AArch64 run of this probe.

Conclusion: the x86-64 record is the output of this protocol, for this build. It is a wall-clock statistic and a retention observation. It is not a constant-time result.

Who: Rick directed the correction. Grok (xAI, Grok Build) proposed the structure in the review of PR #49, implemented it, and ran the x86-64 measurements. The pull-request review is the check still ahead.

## 2026-11-26 — Stage 2c paired timing on physical AArch64

The review left the ARM timing record open after the sampler changed. The expected corpus was 45 contrasts of 512 repeats across the five sets. No timing threshold was set for this run.

Ran the Rust 1.97.1 locked release example at `a5a6f60`, cross-built for `aarch64-unknown-linux-gnu`, with `taskset -c 3 ./stage2c timing 512` on a Raspberry Pi 4. The separate stack record comes from the ARM CI job for the same revision. The [measurement report](../benchmarks/stage2c/README.md) gives the results, raw files and reproduction commands. Production spill erasure and G7 remain open.

Rick requested validation. OpenAI Codex ran the hardware measurement, checked both stack logs and compared the recorded timings with the contrast design.

## 2026-11-26 — Stage 2b/2d order action, intersection and shortest-equivalent handoff

The question was whether the signing intersection spans the general coprime-ideal sum in Q3 when the key and challenge are chosen independently from the public corpus. The expectation was equality of the carried norm and of the full integer lattices. Equal indices alone would permit different lattices.

Ran the Rust oracle at `6f693a0` with `cargo test --locked -p shekyl-prism --features signer --lib --test signer_layers` in the debug and release profiles. Each of the six keys was paired with all six challenges in each of the five sets. The oracle computes an ordinary column HNF with unbounded integers on both sides. The norm and lattice agreed on the 180 pairs. The controls cover a changed basis of the same lattice, a different lattice of equal index, and a proper sublattice.

A separate question for the research lane is whether the reduced form already gives the shortest-equivalent ideal needed by Stage 3. Use the `stage2c/vectors` corpus at the same revision. In each row let `U,V` be the returned raw columns, `β=U/2`, `T` the carried norm, and `F` the returned form. Write each column as two Gaussian entries. For `I·conj(β)/T`, direct quaternion multiplication gives first raw column `(2F00,0,0,0)`. The first two entries of the second raw column are `F20,F21`. Its last two are the real and imaginary parts of `det(U,V)/(2T)`.

Ran exact integer products on all 55 rows and checked the second column under all four rotations of V by Gaussian units (220 checks). The determinant quotient was a Gaussian unit throughout. The original rows gave only +1 or −1. Of the 55 output norms, 22 were even. The rotations are changes of basis of the same fixtures.

Open for independent proof: establish integrality of that quotient on every admitted input, including imported bases, derive the orientation through swaps, and compare with the full right-product lattice in both norm parities. Its magnitude alone does not establish integrality. The general Q1 fixed-schedule HNF and its intermediate widths remain open.

Rick directed the Stage 2b/2d work. OpenAI Codex implemented the native order action and lattice comparison, and ran the public-fixture checks.

## 2026-11-26 — Determinant orientation and the shortest-equivalent ideal

The preceding entry asked whether the last two raw coordinates in the shortest-equivalent construction are a Gaussian unit. The following derivation uses only the admitted ideal's index and its closure under the maximal order. It applies to an imported basis once those properties have been checked.

Write the raw numerator columns as Gaussian pairs U = (z₁,w₁), V = (z₂,w₂), representing z + wj. Let L be their Gaussian span and d = z₁w₂ − z₂w₁. The integer index of L in the raw coordinate lattice is d·conj(d) = 4T², where T > 0 is the carried ideal norm. Left multiplication by j belongs to the order since j = 2H − i with H = (i+j)/2. It sends (z,w) to (−p·conj(w),conj(z)). The columns jU,jV therefore equal (U,V)M for a Gaussian integer matrix M. Taking determinants gives d·det(M) = p·conj(d).

Remove the largest power of p dividing d in the Gaussian integers, writing d = pᵏd₀. The field prime p is 3 modulo 4, so it stays prime in the Gaussian integers. Thus d₀ is coprime to p, and d₀ divides conj(d₀). Their norms agree, so they differ by a unit. The same holds for d and conj(d). Writing d = a+bi, this forces a = 0, b = 0, or |a| = |b|. The last case would give a² = 2T², impossible by the parity of the exponent of 2. Consequently ε = d/(2T) is one of 1, −1, i, −i. A Gaussian size reduction preserves d, a column swap negates it, and the ordered signing intersection (qV,U+γV) has determinant −qd.

For β = U/2, right multiplication by conj(β)/T takes the two raw columns to (2F00,0) and (h,ε), in Gaussian pairs. Here F00 is the first diagonal of the integral norm form, h = F20+iF21 = (z₂·conj(z₁)+p w₂·conj(w₁))/(2T), and the identities follow by quaternion multiplication. This gives the full image lattice because right multiplication commutes with the left Gaussian action. To see that the second column lies in the order, take det(HU,V)/d. This is a Gaussian integer by closure. Expanding the determinant gives (iε−h)/(2ε), so h ≡ iε modulo 2. In raw coordinates these are exactly the two order parity checks. The first column also lies in the order, and the raw index of their span is |2F00·ε|² = 4F00². Its carried norm is therefore F00 for either output parity.

Checked the unit and both parity congruences with exact integer arithmetic on the 55 committed reducer rows, rotating the second vector by each of the four Gaussian units (220 checks). At `0b98bd3` the native signing-intersection replay also passed all 280 independent fixture rows across the five sets in debug and release on x86-64. Those runs exercise the signing intersection and reducer. The equivalent-ideal derivation above is ready for independent review. A native implementation still needs intermediate-width bounds.

Rick directed the Stage 2b/2d work. OpenAI Codex derived the orientation and parity identities and ran the fixture checks.

## 2026-11-26 — Even diagonals of the shortest-equivalent form

The independent shortcut review confirms the unit and order parity for imported bases. There is also a short direct check for the output norm. For X = (z,w), left multiplication by H = (i+j)/2 gives 2HX = (iz−p·conj(w), iw+conj(z)). Thus det(X,2HX) = |z|²+p|w|² = N4(X). For X equal to either basis vector, HX lies in the original Gaussian span, so det(X,HX)/D is a Gaussian integer, where D = 2Tε as proved above. Multiplication by ε now gives N4(X)/(4T), which is a real Gaussian integer. Both normalized Gram diagonals are even. This derivation uses only the admitted basis and the half-order action already checked at import.

OpenAI Codex checked this determinant identity and exact divisibility with integer arithmetic on both columns for all 55 reducer fixtures and all four rotations of V. The 220 orientations passed. Of the 55 original first columns, 22 give an even output norm. The Stage 2d contract therefore keeps both norm parities and states the positive half-tie endpoint explicitly. The independent research proof and exact-division policy are linked in section 2.3 of the signer specification.

## 2026-11-26 — Signer mutation coverage at the PR #50 boundary

The November 26 nightly enumerated 243 front-crate mutations on dev at `470d537`. The two default-feature shards returned 42 and 39 misses in the gated ideal module. Together they completed 188 mutations. The 55 remaining candidates had no outcome. The tests exercised the verifier configuration. Ledger O35 records the gap.

Part A separates the two feature configurations. Rustc dep-info identifies the files built at each one. A local negative control presented the same Montgomery mutation to both inventories. The default build rejected the ideal source and the signer build accepted it. The runner control changes the right shift in Montgomery multiplication from 64·W to 64+W and requires the named mutant to be caught. The public API tests compare all nine outputs at five sets. They also check a marked root, a composite public degree, two noncanonical column forms and consecutive shears straddling the factor-256 guard. The adjacent shears follow from exact integer evaluation on the first guarded fixture of each set. The reducer itself is in an example binary and is outside the mutation inventory.

Rick ruled G7 and amended G2 on November 25. He confirmed both rulings and directed the four-part cleanup on November 26. OpenAI Codex implemented the feature selection and public API tests.

The [hosted signer calibration](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/45916468830) at `7ab2d60` completed all 136 mutations. The runner reported 35 caught, 100 unviable, one missed and zero timeouts. Shard zero caught the named control and was the slowest at 2 minutes 17 seconds including setup and the separate control run. The one survivor replaces multiplication with division when computing the squared-denominator exponent. Both expressions yield 2 for the fixed raw order denominator. Its reason is in `MUTANTS.toml`.

The [full branch nightly](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/45916838052) passed on `5802d60`. Counts below come from the merged artifact. Elapsed times use GitHub job start and finish, including tool installation and upload.

| Job | Shards | Caught | Missed | Timed out | Unviable | Total | Slowest shard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Verifier layers | 24 | 437 | 33 | 2 | 242 | 714 | 22m 34s |
| Verifier front | 4 | 78 | 0 | 0 | 29 | 107 | 20m 02s |
| Signer ideals | 6 | 35 | 1 | 0 | 100 | 136 | 2m 26s |
| Signer integers | 4 | 584 | 30 | 0 | 96 | 710 | 39m 19s |

The 107 default-feature and 136 signer candidates account for all 243 original front-crate mutants. The full run caught the named arithmetic control and reproduced the one equivalent signer mutant. Timeouts and misses in the other layers retain the nightly's existing report-only policy.

### Part A review corrections

The 833-candidate verifier baseline included 26 in feature-only files and 93 in the five command-line tools. At `5802d60` library-only discovery omitted both groups, leaving 714. The four tools with callers are now selected from Cargo's binary artifacts and checked against the manifest. The unused `s5_vector` target was deleted (O25). The compiler-derived inventory contains 776 candidates, including 62 in the four tools. Of the original 93 tool candidates, nine belonged to the retired target (four caught and five missed), and 22 disappeared with the sampler and hex-formatting rewrite. Rust test binaries now run the CLI protocols and check exact verdict streams, challenge bytes and basis coordinates against committed fixtures.

The old 56 CLI survivors were 12 in `degree_check`, 28 in `even_basis`, 3 in `s5_challenge`, 8 in `verify_bytes` and 5 in the retired tool. The degree tests cover both verdicts and both hex cases. The nibble OR/XOR is equivalent and recorded. The sampler now uses chunk iteration and the verifier's existing key decoder, removing its manual index arithmetic and duplicate curve checks. Its stream test fixes the accepted counters and block order. The byte verifier must accept a real vector, emit its next refusal, and fail on malformed records. The challenge tool must reproduce the pinned C vector's scalar.

The signer measurement covers viable mutations in the width helpers, admission and intersection comparisons, `hermitian`, `inverse_odd`, the Montgomery reduction shift and the encoding loop bound. Arithmetic method calls in `product`, `cross`, `difference`, `rotate`, `abs_squared`, `Span::contains` and the modular add, subtract, center and residue methods have no corresponding arithmetic mutations. `Modulus::new` has no inventory entry. The five-set fixture comparisons exercise these paths. Of the 136 signer candidates, 100 replacement expressions failed to compile.

Part C owns the 30 surviving `prism-int/src/secret_steps.rs` mutations in the separate integer job alongside F9. Acceptance requires a test, structural removal or checked equivalence for each, followed by a complete integer mutation run. These 30 remain unexplained in Part A.

### Calibration after PR #51

The reconciled branch at `8aadc0b` includes dev's two new Stage 2d example tests. The signer shards run the library unit tests, `signer_layers` and both example tests. The example's reduction code remains outside the mutation inventory. All six signer artifacts agree with the single recorded equivalent. The inventory grew from 136 to 140 candidates, with the unviable count increasing from 100 to 104. The default front rejected the real signer inventory, and the signer control caught the named Montgomery mutation. [Default control](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/45928328234/job/140275138818) · [Signer control](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/45928328234/job/140275139520)

The first run of the new CLI tests exposed an s390x harness failure. Cargo ran the test process under QEMU but the test launched its children directly. Using the same Cargo runner for the four child binaries fixed it. The complete s390x job passed.

| Job | Shards | Caught | Missed | Timed out | Unviable | Total | Slowest shard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Verifier layers | 24 | 495 | 34 | 2 | 245 | 776 | 24m 06s |
| Verifier front | 2 | 78 | 0 | 0 | 29 | 107 | 32m 04s |
| Signer ideals | 6 | 35 | 1 | 0 | 104 | 140 | 3m 43s |
| Signer integers | 4 | 584 | 30 | 0 | 96 | 710 | 41m 40s |

Across all 24 verifier artifacts, `degree_check` had 25 catches, one equivalent nibble mutation and two unviable. `even_basis` caught all 14, `s5_challenge` caught 11 with one unviable, and `verify_bytes` caught all eight. This accounts for all 62 current binary candidates. The verifier's 34 misses consist of the six existing equivalents, the 27 configuration-specific entries and the equivalent nibble mutation. Both verifier timeouts have existing records. The longest of the 36 shards was an integer shard at 41m 40s. [Hosted run and mutation artifacts](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/45928328234)

## 2026-11-27 — The nightly's working jobs move to the Foundation's own runners

Rick ruled (2026-11-23, relayed through the session that keeps the runners): the nightly moves to the Foundation's own runners once the storage under them is rebuilt, and everything a pull request starts stays on GitHub's. The floor-device measurement stays a manual run.

**Changed.** `fuzz`, `differential-prime`, `c-vectors-full`, `coverage` and the called workflow of the four mutants jobs have `runs-on: [self-hosted, shekyl-gate]`. `big-endian` stays on GitHub's runners (it needs Docker). So do `dispatch`, `mutants-summary` and `report-red`: this is narrower than "the nightly moves", and it is for Rick to reverse. They take seconds, and a reporter that waits in the queue of the runners it reports on says nothing on the night those runners are down. `fuzz` and `c-vectors-full` no longer install packages, which a job there cannot do; `scripts/ci/require_tools.sh` requires the programs and prints their versions. `scripts/ci/apt_install.sh` is kept for the hosted jobs that use it.

**A gate for the rule the header states.** `scripts/ci/check_runner_boundary.py`, in `lint`: a workflow that reaches the owned runners, by a job of its own or through a workflow it calls, starts on a schedule or a dispatch and on nothing else. The called shard workflow was otherwise a way round the header's sentence: any workflow could have called it. Twelve planted breaches, each refused for its own reason.

**Validated by a full dispatch (2026-11-28).** The [full nightly from this branch](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46100849922) at `93d10f2` passed: 55 jobs succeeded and the failure reporter was skipped, as it is on a green run. The commits after `93d10f2` on this branch change `docs/` only. Two earlier dispatches at `bc4fae6` ([one](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46089172812), [two](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46089175029)) ran single jobs and gave the shard times that the new shard counts were chosen from.

| Job | Shards | Caught | Missed | Timed out | Unviable | Total | Slowest shard | Sum of shards | Periods held back |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Verifier layers | 24 | 496 | 34 | 1 | 245 | 776 | 46m | 674m | 15.7% |
| Verifier front | 4 | 78 | 0 | 0 | 29 | 107 | 38m | 133m | 2.7% |
| Signer ideals | 6 | 35 | 1 | 0 | 104 | 140 | 6m | 28m | 29.1% |
| Signer integers | 8 | 584 | 30 | 0 | 96 | 710 | 33m | 244m | 24.1% |

The signer job caught its control. Against the [hosted nightly at `9503917`](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46088154963) every count is equal but one: the mutant `replace + with * in Nat<W>::bit_len` in `prism-verify/src/prime/mod.rs` timed out there and was caught here, so the verifier layers show 496 caught and one timeout against 495 and two. The summary lists its recorded reason as an entry that matched no mutant. That is the record of a timeout depending on the machine; the record is left as it is while the hosted runners remain the reference.

**It is slower, not faster.** The run took 7 hours 5 minutes of wall time against 1 hour 53 minutes hosted. The runners are three and take one job each; the jobs that ran on them sum to about 21 hours, so the run's length is that sum over three and nothing waited on anything but a free runner. Per shard the runners are also slower: the verifier's slowest shard took 46 minutes against 25 hosted, with the same 24 shards. With the front crate in four shards and the integer crate in eight, no shard passed the 60-minute target; the slowest job of the run was `coverage`, at 60 minutes.

**The CPU allowance.** The last column is the share of the job's scheduler periods in which the runner's allowance held its processes back, read from the job's own cgroup record at the end of the mutation step (the counters start at zero for each job). The short signer shards are held back most and the front shards least. A held-back share of a quarter says the tool starts more work at once than the allowance covers; lowering the number of mutants at once on these runners is the change to try, and was not tried here.

**What the run does not show.** The runner image is built where the runners are kept and has no registry digest, so the run cannot be repeated from a pulled image; its Rust toolchain is the pinned 1.97.1 and the mutation tool is the pinned build the workflow installs. The scheduled trigger was not exercised, only the dispatch. One run is one sample of the times.

**Owed from the part before this one.** The times of the integer crate's mutation runs in the entry of 2026-11-22 (97 minutes for the whole crate, about 49 a shard) were taken on a shared build VM under load, and the storage under it was found degraded the next day. They are upper figures and were never a measurement of a runner.

Who. Rick ruled what moves. The session that keeps the runners probed the image and relayed the ruling. The coding agent (Claude Code, `claude-fable-5-2`) made the change; the session's advisor model's points on the reporter's queue and on the called workflow as a way round the rule are in it.

### Follow-up, 2026-12-02 — Check the nightly entry point and its reporting jobs

Codex reviewed PR #66 against current `dev`. The runner-policy self-test checks that the schedule remains present, a second workflow cannot create its own entry point, and the failure reporter stays hosted. The mutation shard logs cumulative container CPU counters after the tool step. They include setup and any control run, and unavailable counters do not affect the mutation verdict. The recorded dispatch figures above retain their original scope.

## 2026-11-28 — The signer control's test filter reaches the script as one word

The [first nightly on the merged tree](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46033925322) at `8232184` failed. Signer shard zero stopped before testing anything:

```text
mutants_scope.py: error: argument --control-tests: expected one argument
```

The shard workflow passed the control's test filter as two words, `--control-tests "$CONTROL_TESTS"`. The filter's value is `--test=signer_layers`. Python's argument parser reads a separate word that begins with `--` as another option, so the option had no value. The other 35 shards do not run the control and passed.

The fault arrived in `3a9ae7b`, the last commit of PR #52. The nightly that validated that PR ran at `8aadc0b`, four commits earlier, where the control was a fixed `--control` flag in the script and no filter was passed. `3a9ae7b` had PR checks but no nightly, and nothing in the PR checks runs the shard workflow's commands.

**The fix.** The workflow joins the value to its option: `--control-tests="$CONTROL_TESTS"`. No option was renamed.

**The check that would have caught it.** `mutants_scope.py --selftest` now reads `nightly.yml` and `mutants-shard.yml`, builds every command line each nightly job would run against the script, substituting the job's own inputs and the shard workflow's defaults, and requires each one to parse. It requires all four modes (discovery, verify, reject-file, control-file) to be reached, and it requires the two-word spelling to be refused. The self-test runs in the `hygiene` job on every PR. Against the workflow at `8232184` it fails with the nightly's own message; with the fix it passes.

**Validation.** A [single signer shard](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46087469999) at `9503917` caught the control. The [full nightly](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46088154963) at `9503917` passed: 49 jobs succeeded and the failure reporter was skipped, as it is on a green run. Signer shard zero reported `Caught positive control: shekyl-prism/src/ideal/mod.rs:280:27: replace * with + in Modulus<W, D>::mul`.

| Job | Shards | Caught | Missed | Timed out | Unviable | Total | Slowest shard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Verifier layers | 24 | 495 | 34 | 2 | 245 | 776 | 25m 07s |
| Verifier front | 2 | 78 | 0 | 0 | 29 | 107 | 39m 21s |
| Signer ideals | 6 | 35 | 1 | 0 | 104 | 140 | 4m 20s |
| Signer integers | 4 | 584 | 30 | 0 | 96 | 710 | 33m 07s |

The counts equal those at `8aadc0b` in every cell. The 34 verifier misses, both timeouts and the one signer miss have recorded reasons. The 30 integer misses have none and belong to part C, as before. Elapsed times use GitHub job start and finish.

This entry and the ledger change were committed after that run. They touch only `docs/lab/`; the PR's own checks cover them.

**The lesson.** A commit after the validating run needs its own run before merge. A run validates the tree it ran on and no other. Ledger O35 now cites the run at `9503917`.

## 2026-11-28 — The signer specification catches up with the code (clean-up part B2)

Specification only: no Rust source and no script changed. The review of 2026-11-26 found that code for stages 2b to 2d had landed without its sections (F2) and that section 2.1's width budget described a design the code no longer follows (F3). Both are closed against this part.

**What `docs/SIGNER_SPEC.md` now holds.**

- **2.1.2** is reconciled and not deleted. One table gives each consumer, the width it uses and what proves it; each of Q1 to Q5 has a status. No code on `dev` uses the general width of 26 to 65 limbs: it is the budget of stages 3 to 5. Superseded statements are marked in place with the date.
- **2.2**, the ideal layer, is a full section: the representation as a Gaussian pair, a normal form and a carried norm; why three properties of a pair make it an ideal; the eleven checks of admission, each with what it rules out and an input that would pass without it; why the set is sufficient; the widths; what is secret; what is not built.
- **2.3** holds the reduction only. It states the counterexample to the clamped quotient and the reason for exp64 in the section, and the widths as lemmas W1 to W5.
- **2.4** is new: the guarded intersection with its proof and its behaviour on failure, the shortest-equivalent ideal as a contract with a proof, and the form passed to a consumer.
- **2.5** is the list for part D: fifteen normative items to bring from `research`, three to write, five kept for the record.
- **Section 0** has the G7 timing procedure with the three changes of the review of 2026-11-27, and says that stage 3 opens with a design round before any code.

**Four labels.** Every normative statement of 2.2 to 2.5 is one of: checked on dev, checked on research, measured, unproved (Rick, 2026-11-28). The part D list is what the second label names.

**Downgrades made while writing.**

- The step table is called a proposal (ledger O42): its certificate is on `research` only and is not reviewed. Read at source, the certificate does cover the table. The tail bound was checked at the table's split; the exp64 boundary inequality is written with the earlier threshold, whose form is the stronger; and the later tail proof from `2⁻¹¹` gives counts at or below the table in every cell.
- Lemmas W1 to W4, which the narrow widths rest on, are labelled unproved: the research report gives each one line, and its script compares observed maxima.
- "These bounds fit the double width at every set" had no source. The section gives a derivation and labels it unproved (O39).
- The exact step's `3M` bound and the `diag(28, 14, 1, 1)` example are labelled unproved (O40, O41).
- "Zero rejections in 10,000 sampled keys" was measured on simulated ideals of a model order, not on keys from our key generation, and now says so.
- Two links pointed at text that was later corrected. Both now point at the corrected commits.
- The −6.77 timing contrast at P248 on ARM is recorded as not reproduced.

**What the mathematics showed of the code** is ledger O43, for part C. The one finding that is not a matter of tidiness is O38: admission accepts a non-primitive ideal.

**How the examples were checked.** A model of the checks in Python, at `p = 3` and other toy primes, confirmed that the examples for A1 and A3 to A10 fail their one check and no other, and that testing closure on two vectors agrees with testing it on four over 2,720 generic lattices. A2 was not in the model, and A11's example does not reach its bound at toy size. The width tables were recomputed from `prism-vectors/data/signer/` and agree with the research results where research has them. Neither script is committed: this part changes no script, and both are items D16 and D17 of the list.

**Not done.** No research checker was re-run. Read at source for this part: the width lemmas, the intersection theorem, the timing rule and its run, the exp64 charge script, and the two reports on the tail. Taken from the inventory of 2026-11-28 without opening the source: the clamp trace's figures, the cell and band figures, the fixed-modulus counts and limb widths, and the corpus and sweep counts. Row 4 of the secret-treatment table named a path that does not exist; it now names `tests/support/lattice.rs::public_fixture`.

## 2026-11-28 — Corrections from the review of the signer specification

Two readers reviewed sections 2.2 to 2.4 of `docs/SIGNER_SPEC.md` at `327ccdf`. The first derived the statements independently and recomputed the tables and the 50 schedule counts with its own script; the second re-ran that script and checked five findings at source. This part makes the corrections they found. Specification, ledger and notebook only.

**Corrected, each dated in place.**

- A pivot of a normal form can equal `2N`; the text said every entry is below it.
- The count of generic ideals needed the ramified exception: at `N = p` there is one ideal of norm `p`.
- The largest ordinary product of admission is the guard's comparison, not the membership test. The double width still suffices. Modular products are stated apart.
- A composite `q` does not necessarily fail the multiply-back. The check certifies an inverse; the proof that a secret failure is unreachable needs a prime `q` and a valid root, and says so.
- The coordinate row of the intersection's width table was one bit too high in every column.
- "Reduced" was used in three strengths. They are now named: terminal, guarded, shortest first.
- G7's first phase is the reducer's constructor, not admission, and is named so.

**Added.** What the admitted object keeps; that a key has no unique encoding yet (O44); the implied lower bound `N ≥ √p/1024` and the unknown effect on the key distribution (O45); what a replay must fix; that G7's program does not implement G7's rule (O46); that the reducer does not check its terminal state (O47, for part C).

**Marked reviewed as mathematics**, by section, as the first reader recommends: in 2.2 the representation, P1 to P3, the eleven checks and the membership test; in 2.3 the exact step, shortestness, the `3M` bound, the class ratios, the starting bounds and W1 to W5; in 2.4 the kernel, the intersection under the unit hypothesis and the equivalent ideal's identities. The step table stays a proposal: its arithmetic was reproduced, its interval certificate was read. Labels are unchanged, because the review's script is not in the repository. O40 and O41 are closed; O39 is reduced to its checker.

**An error of mine this corrects.** I wrote that A4 holds the largest product from a chain of triangle inequalities, without comparing it with the other products of the same function. The bound was safe and the attribution was false.

**Still open after both readers:** independent verification of the interval certificate; the largest values the intermediates reach; the key sampler's distribution under the guards; compiled constant-time behaviour.

## 2026-11-28 — Replay the G7 rule on runV2 (O46)

**Question and expectation.** The published runV2 observed no flag. Would the ordered rule reproduce that observation when every planned contrast received a verdict and the real control shifts were compared with the limits?

**Ran.** At `de15193`, with research object `1cc5d26` available locally, run the following from the repository root.

```sh
python3 -B scripts/g7_verdict.py --selftest
python3 -B scripts/g7_replay_runv2.py > /tmp/g7-runV2.json
python3 -B scripts/g7_verdict.py /tmp/g7-runV2.json
```

The self-test passed 60 named cases, including all seven historical regressions, and 1,728 exhaustive three-process combinations. The replay exited 0. Configuration SHA-256 was `0c016913e4e9db9792ae6279167ef973b3e9abb6dd41af43bebe26c1f455d1d5`. Processes s101, s102 and s103 were valid, each with 8,192 rounds. All nine nulls were clean. All 27 whole-process delay controls flagged in the decile test. All 36 reference comparisons were printed and none flagged.

| Phase | f0, f1, f2, f3, f4 (each against the others) | Fixed against random | Largest allowed |
| --- | --- | --- | ---: |
| Reducer constructor and drop (archived token `adm`) | Each Pass at 240 ns | Pass at 240 ns | 250 ns |
| Three Hermitian products | Each Pass at 222 ns | Pass at 222 ns | 250 ns |
| Full constructor and reduction | Each Pass at 2,000 ns | Pass at 2,000 ns | 2,000 ns |

**Derived.** At the lowest detected delay, the largest observed process median gives the coarsest of the three measured shifts. The verdict file published control levels and no-flag counts. The replay adds explicit resolutions and pooled verdicts. The observed flags agree. The historical configuration did not record a numerical replacement cap. The replay uses zero because all three planned processes were valid and no replacements occurred.

**Open.** Admission was outside every archived interval. Its harness awaits part C’s second merge. A new measurement needs Rick’s word.

**Who.** The reviewers identified the discrepancies. Rick relayed the repair brief. Codex implemented the checker and converter and checked the replay and synthetic cases. No independent implementation review is recorded here.

**Additional re-run check, 2026-11-28 (Ran).** A synthetic repeat cleared one candidate and raised a new candidate on a different fixture. The new fixture needs its own follow-up. Two added cases check the exit status and the affected contrast, bringing the suite to 62 named cases. The runV2 replay is unchanged.

### Follow-up, 2026-12-01 — P248 admission timing harness (G7-2)

**Question and prediction.** Can the example measure key admission on every planned arm while preserving the three archived reducer intervals? A two-round v2 smoke should contain 88 cells.

**Ran.** Dev base `7e3371a`, release build on an x86-64 Core i9-11950H. `python3 -B -S scripts/ci/g7_smoke.py` accounted for 156 split cells, 22 matched pairs and 88 v2 cells. A second `v2 2 29` with the complete 32,768-row pool from `1cc5d26` admitted every key. Its ten unmodified fixture admission intervals ranged from 96,257 to 98,635 ns, median 98,463.5 ns.

**Derived.** Historical generic signing bases include composite-norm and adversarial reducer inputs. Admission uses its own five generic key HNFs and the corresponding key-generation reduced pairs. **Open.** The floor device has no new run or admission resolution. **Who.** Codex ported the research harness, checked the arm census and ran the development smoke.

## 2026-11-28 — The re-run keeps an open candidate

**Question and expectation.** A re-run that flags the same contrast in the opposite direction was reported as not reproduced, and the gate cleared. The same held for one re-run process flagged by both tests. A refused input was also printing a partial process list. The exhaustive comparison covered three processes while a larger plan was accepted.

**Ran.** `python3 -B scripts/ci/test_g7_verdict.py`, then the runV2 replay:

```sh
python3 -B scripts/g7_replay_runv2.py > /tmp/g7-runV2.json
python3 -B scripts/g7_verdict.py /tmp/g7-runV2.json
```

The self-test passed 75 named cases, 1,728 three-process combinations, and 20,736 four-process combinations. The replay exited 0. The configuration digest and the eighteen passes are the ones in the entry above.

**Derived.** The first-run ruling keeps the directions that qualified a candidate, and the re-run uses that set. Two re-run processes that support one of those directions are a persistent leak. A re-run that meets row 1 is a leak in its own right. Any other re-run candidate, including the opposite direction and a single both-tests process, stays a candidate and the gate stays open. Noise, a pass, or an inconclusive re-run is not reproduced. A refusal prints only `refused`. Plans of three and four are the tested populations; any other plan is refused. "The t-test does not see it" and "it is small" are restored as what does not explain a leak.

The full path's 2,000 ns is the largest of the three process medians, 1,649, 2,000 and 1,740.5 ns, equal to its limit. Four planned contrasts and one reference comparison have an RTLF detection of 18 or 19 ns. Each is below three ticks and none has a Welch flag, so none is a flag.

**Open.** Admission was outside every archived interval.

**Who.** Review of the checker. The opposite-direction gap was in the brief.

## 2026-11-28 — F5: resolution required to retire a candidate

**Expected.** A quiet or noisy re-run can retire a candidate only if the phase could resolve the stated delay. A different phase’s calibration cannot answer that question.

**Ran.** At `36d0ba1`, synthetic Inconclusive and Noise re-runs with a missing phase resolution both returned **Not reproduced**, exit 0. After F5, `python3 -B scripts/ci/test_g7_verdict.py` passed 78 named cases, 1,728 three-process combinations and 20,736 four-process combinations. Both former failures now return **Candidate**, exit 1, as does Noise above the limit. Noise exactly at the limit and Pass both retire the candidate. A two-phase case gives different verdicts for the same re-run flags according to each phase’s controls.

**Correction.** This supersedes the preceding entry’s conclusion about inconclusive and noisy re-runs. Rick confirmed the six section 0 clarifications on 2026-11-28. The runV2 replay commands above produced the same report byte for byte. That historical run had no candidate to re-run.

**Who.** Rick supplied the revised ruling. Codex implemented F5 and checked the synthetic cases and historical replay.

## 2026-11-28 — The ideal layer moves to its own crate (clean-up part C1)

Ruling G1 asks for one crate for each layer of the signer, re-exported under `hazmat`. Sections 2.2 to 2.4 were reviewed on 2026-11-28, so the move was due. This part moves the code and changes no behaviour.

**What moved.** The front crate's `src/ideal/` and the reducer under its `examples/stage2c/` are the crate `prism-ideal`. Its modules are `geometry` (unchanged), `admission`, `intersection`, `modulus` (private) and `reduce` (the reducer). The `stage2c` and `stage2c_p500` examples, their corpora, the lattice test and the two fixture-support files moved with them. `hazmat::ideal` is now `pub use prism_ideal as ideal`, so no path through `hazmat` changed.

**What had to become visible.** The reducer was a module of an example and is now a module of a library.

- `Basis::ordered_gram` was `#[cfg(test)] pub(super)`. The example's tests read it from another crate now, so it is `pub` and `#[doc(hidden)]`, named as fixture support.
- `tie_fixture` was already `pub`; it is `#[doc(hidden)]` and named as fixture support.
- Inside the crate, `GuardedIdeal`'s fields, `rotate`, and `Modulus` with its methods are `pub(crate)`, because admission, the intersection and the modular arithmetic are three modules where they were one file.
- The crate denies missing documentation, so every public item of the reducer has a line of it.

**Two things the move showed and did not change.**

- The library holds the public test corpus: `ReductionSet::IDEAL_CORPUS` embeds `examples/stage2c/ideals/<set>.txt`. It was an example's constant and is now a library's. It is fixture data and belongs with the tests; part C2 or C3 moves it.
- The crate depends on the whole verifier for the challenge degree and its primality predicate. That is intended and the crate's documentation says so.

**Checks that learned the crate.** The layer order places `prism-ideal` last before the front crate: it needs the verifier, and nothing but the front crate may name it. The consumer build check requires the default build of the front crate to hold none of it, and plants three new breaches. The secret-exit count is unchanged at five; three rows of the table name new paths.

**Mutation.** The signer job mutates and tests `prism-ideal`, so the reducer is in the inventory for the first time. Its positive control is the same mutation, now in `prism-ideal/src/modulus.rs`. The front job's reject control is retired: it showed that the default build listed no mutant of the ideal module, and the front crate has no signer source left to list. The script keeps the mode and its own cases, and no job uses it.

**The probe links the library.** The release probe compiled the reducer's source as its own module. It now links `prism-ideal`, so the stack and instruction figures are of the code a signer would link. They can differ from the committed record, which is of the earlier build and is not regenerated here.

**Validation** is in the pull request: the list of test names before and after, the `stage2c -- bench` logs of both, and the mutation dispatches on the final head. This entry was written before those runs, so that no commit follows them.

**Corrections.** The three leftovers of the move are closed in the same pull request. `ReductionSet` no longer embeds the ideal corpora; the example passes those files in, next to the vector files. `ordered_gram` is crate-private and the Gram replay is a test of `prism-ideal`; `tie_fixture` is a test of the reducer and is not a public function. The challenge-degree test is the crate `prism-prime`, which depends on `prism-field` alone. The verifier re-exports it as `prime`. The ideal layer calls it directly and does not depend on the verifier, so in the layer order `prism-ideal` sits after `prism-vectors` and before the isogeny engine.

## 2026-11-29 — The reducer tests its terminal state, and admission is the eleven checks (clean-up part C2)

Part C2 changes the ideal layer. Its design is the reviewed brief of 2026-11-28, as amended the same day; the specification text is the first commit and the code follows it.

**The terminal test (ledger O47, closed).** The reducer ran a public number of steps and returned whatever state it stopped in. Its validity bit collected overflow marks only. It now tests `A ≤ C` and `0 ≤ 2·hⱼ + A < 2·A` on the stored form after the last step and folds the result into that bit. The stored values are the numerator values over `2T` in both classes, so this is 2.3's fixed point in either unit; the argument is in 2.3, "The terminal test". There is one variant, in every build.

Before any text was written the test was applied, uncommitted, to dev `78b8897` on a build VM. Every row of the reduction corpus, both classes and both schedules, passed at the full count at all five sets, and so did every key-generation candidate of the ideal corpus at the "secret ideal" count. Only the tie fixture run for one step was marked, as it should be.

**The corpus comparisons are tests.** The example compared each corpus row with the oracle's values, and key generation with import, in its `main`. Those ran only when the example binary ran, so `cargo test --workspace` and the mutation job's library tests did not see them. They are `prism-ideal/src/corpus.rs` now. The example prints the public counts and times the rows. Three copies of the corpus hex parser became one file.

New cases on the same corpus: each row is run one step short of its first terminal state and is marked, and at that state's count it equals the oracle's basis; each key's candidate is refused one step short of what it needs and admitted at that count, which is within the set's count.

**The schedule's name (ledger O42).** `Schedule::Reviewed` is `Schedule::StepTable`, token `step-table` (Rick, 2026-11-28). The committed timing records keep `reviewed`. The summarizer reads either and requires one token a file.

**Admission (ledger O43, closed).** `GuardedIdeal::admit` computes A1 to A11 as eleven named bits in the specification's order and releases their conjunction by the one declassification it had. A test builds twelve altered offers from the first key of each set and asserts the whole vector on each.

- Ten offers fail exactly one check.
- The ideal times two fails A1, A4 and A8: the membership test is defined for odd norms. Where four times the key's norm reaches the bound it fails A2 too.
- A pair sheared out of the order fails A3, A4 and A8.
- **A failed membership test usually ends in a marked bit and not a clear one.** The quotient that is not one is multiplied back at full width, and the product does not fit. That was so before this part. It is a refusal either way; the test counts a marked check as failed, and 2.2.3 now says so.

**Two tests removed from admission.** Closure under `H` of `Ju` and `Jv`, and `0 < N4(u)`. The commit before the removal tests `H·(Jw) = −w − J(H·w)` and the parity equivalence on every corpus key, and tested that wherever the eleven checks held the removed tests held, on the 6 keys and 12 altered offers of each set. After the removal every suite that asserts a verdict passes unchanged: those offers, the 56 rows a set of the intersection corpus, and the guard boundaries of `admission-boundaries.txt`.

Admission makes six membership tests where it made eight. That is the change in its cost that can be stated. **Measured**, and weak: the median of 41 admissions of corpus keys, in a release test of the commit before the removal and of this part's head, six interleaved runs of each on a shared build VM. At `p248` the medians were 0.57 to 0.62 ms before and 0.47 to 0.50 ms after; at `p324`, 0.87 to 0.92 ms and 0.71 to 0.72 ms. That is 17 to 18 per cent less at the two sets whose runs were steady. At `p376`, `p500` and `p664` the runs of either build fell into two groups almost a factor of two apart, which is the machine and not the code, and they give no figure. The key-generation candidates of the corpus need at most 15, 12, 16, 12 and 14 steps to reach a terminal state, against the sets' counts of 22, 22, 23, 22 and 24.

**No written panic (F10).** `Modulus::new`, `Bounds::new` and `geometry::degree_bits` return `Option`. The modulus tests what it assumes: odd, above one, below a quarter of the radix. The crate denies `unwrap` and `expect` outside its tests.

**Margins (2.2.4).** A test asserts, at each set, the bits left in the coordinate width above the carried norm (55, 58, 53, 64, 38) and above a coordinate of the intersection (66, 69, 64, 75, 49), from the code's constants.

**The surface (G2).** `prism-ideal/surface.txt` is the crate's public items and `scripts/ci/check_ideal_surface.py` holds the sources to it. The reader is `prism-int`'s, extended to public fields and trait items; `prism-int`'s list did not change.

**What the reducer costs now.** The bench medians of the step-table schedule, dev `78b8897` against this part, five interleaved runs of each on the same VM, least median of each cell:

| | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Guarded, before | 1.494 ms | 2.383 ms | 2.983 ms | 5.309 ms | 8.909 ms |
| Guarded, after | 1.499 ms | 2.369 ms | 3.015 ms | 5.287 ms | 8.976 ms |
| Generic, before | 1.534 ms | 2.434 ms | 3.044 ms | 5.234 ms | 8.856 ms |
| Generic, after | 1.537 ms | 2.412 ms | 3.027 ms | 5.252 ms | 8.949 ms |

No difference above one per cent. A single run of each, taken while another lane loaded the VM, differed by a third; that was the load.

**Stack residue, x86-64, on the build VM** (`scripts/ci/stage2c_stack.py`; deepest write in bytes, and input words left in the window over words supplied, summed over the class's fixtures). CI's two architecture jobs give the figures of record for the pull request.

| Set and class | Depth before | Depth after | Residual before | Residual after |
| --- | ---: | ---: | ---: | ---: |
| `p248` guarded | 14,016 | 14,016 | 282/318 | 48/318 |
| `p248` generic | 12,554 | 12,554 | 126/160 | 126/160 |
| `p324` guarded | 17,448 | 17,448 | 368/410 | 60/410 |
| `p324` generic | 15,632 | 15,648 | 163/207 | 163/207 |
| `p376` guarded | 19,512 | 19,512 | 420/462 | 420/462 |
| `p376` generic | 17,472 | 17,472 | 180/234 | 180/234 |
| `p500` guarded | 25,136 | 25,136 | 574/634 | 574/634 |
| `p500` generic | 22,456 | 22,312 | 259/318 | 259/318 |
| `p664` guarded | 31,952 | 31,952 | 708/777 | 708/777 |
| `p664` generic | 28,568 | 28,376 | 303/406 | 303/406 |

Every fixture still leaves input words on the stack; spill erasure is as open as it was. The guarded class at `p248` and `p324` leaves far fewer. Nothing in this part erases anything: the terminal test's temporaries are written late and at those two widths they land on words the scan counted before. It is an accident of layout and is not a property to rely on.

**A new ledger row, O48.** The reducer's guarded constructor is public, takes raw parts and trusts its caller that they are an admitted ideal's intersection. Whether it should take only an `Intersection` is for stage 4's section.

**Tests run** on the build VM at the tree of this entry: `cargo test --workspace` 378 passed, 0 failed, 2 ignored before the last commit of this part, which adds one test (it was 368; the new tests are the crate's); the signer steps; the example's bench, which `stage2c_fixtures.py` and `stage2d_fixtures.py` accept; the oracle. The mutation job is dispatched on the pull request's head and its figures are in the pull request.

Who. Rick ruled the name and relayed the brief and its amendments. The reviewing sessions wrote the brief. The coding agent (Claude Code, `claude-fable-5-2`) built this part; the session's advisor model's points on probing the terminal test before the text, on the units, and on the before-figures are in it.

### Follow-up, 2026-12-03 — Check the returned vectors at the reduction exit

The reviewer found that #59 only checked the carried form against the fixed-point inequalities. Rick's full variant also requires the form to agree with the output coordinates. Recompute the numerator entries at constructor width, compare by multiplying by `2T`, and validate that the halved diagonals are exact. The negative fixture leaves the carried form at the fixed point and alters one coordinate of either returned vector. The full check marks both vectors and every form entry.

The same review identified four heap collections of admission predicates. Their fixed-shape loops now fold directly into three secret accumulators for triangularity, residues and membership. The eleven named predicates, their aggregate exit and the separate pivot product retain their meaning. O47 tracks the full terminal check through merge.

### Follow-up, 2026-12-04 — One test for each check of the terminal test, and the stack

**Question.** Two reviews of the follow-up above found that its regression changed one coordinate, which the two norm comparisons catch, so four of the six new conjuncts could be deleted with every test passing (run: both deletions, all tests green). Can each conjunct be made the only false one?

**Did.** The terminal test is now seven named bits (`TerminalChecks`), as admission's eleven are. `each_terminal_check_fails_alone_at_every_set` sets seven states directly at `p = 3`, norm 5, and requires six bits true and one false in each. The cross checks are isolated by negating one coordinate of the second vector, which keeps its norm; `−1` times the vector fails both and nothing else. A parity check can be the only false one only for vectors that are not numerators of the order: with `u₀ ≡ u₃` and `u₁ ≡ u₂` mod 2 and `p ≡ 3` mod 4, `N4(u) ≡ 0` mod 4, and `T` is odd, so `A = N4(u)/(2T)` is even whenever the norm check holds. The parity checks stay, because the terminal test does not check that the vectors are of the order.

**The three accumulators of admission** start from a predicate of their own check and no longer from a constant true bit, which the secret bit type does not offer on purpose.

**Width (Checked on dev).** `the_wide_width_holds_the_products_of_the_terminal_test`: bits of the `2W`-limb width above `2T·M₀`, guarded and generic: 131/105, 137/111, 127/101, 149/123, 97/71 at the five sets. The bound itself rests on W1, which is unproved.

**Stack (Measured, a build VM, x86-64, `scripts/ci/stage2c_stack.py`, first fixture of each class; bytes).**

| | `p248` generic | `p248` guarded | `p664` generic | `p664` guarded |
| --- | ---: | ---: | ---: | ---: |
| dev at `68d6477` (pull-request CI) | 12,554 | 14,016 | 28,376 | 31,952 |
| This branch with the recomputation removed (the two new fields only) | 13,098 | 14,560 | 29,704 | 33,280 |
| This branch | 14,192 | 14,560 | 32,608 | 33,280 |

The two fields `norm` and `prime` that `Basis` now carries cost 544 bytes at `p248` and 1,328 at `p664` in both classes: `W + 2W` limbs, held twice on the deepest path. The recomputation costs nothing more in the guarded class, whose constructor already computes the same wide Hermitian products and sets the peak. In the generic class the constructor does not compute them, so the terminal test becomes the deepest frame: 1,094 bytes more at `p248` and 2,904 at `p664`. Residual input words fall where the recomputation runs last, because its frames overwrite what the steps left: `p248` generic 6 of 30 words remain, against 30 of 30 with the recomputation removed. That is an accident of frame layout and not a wipe.

**Not validated.** Spill erasure is as open as it was. The first row is from CI's runner and the other two from a build VM; the byte counts are of the same compiler and profile.

Who. Rick relayed the brief of 2026-12-04 from the two reviews. The coding agent (Claude Code, `claude-fable-5-2`) built this follow-up.

## 2026-12-01 — Recompute the five ideal widths (D1, D2, D16)

**Question and prediction.** Do the five parameter files reproduce the magnitude and capacity tables in §§2.2.4, 2.3 and 2.4.1, including the corrected intersection coordinates?

**Ran.** On dev base `7e3371a`, `python3 -B -S scripts/ideal_widths.py` gave 11/22, 14/28, 16/32, 21/42 and 27/54 limbs. Changing P248's loose membership row from 706 to 705 in memory failed the table comparison. `python3 -B -S scripts/exp64_words.py` checked 200,440 operand pairs including half ties and quotient-window boundaries.

**Derived.** The multiply-back row counts the bits of an exclusive limit. At P500 the limit occupies one bit more than any product below it. The constructor type has the specified 42 limbs. **Open.** The W1–W4 reduction lemmas still require independent proof. Sampling W5 checks the word model. **Who.** Codex ported the research checks at `35c59c6` and compared the admission arithmetic with the 2026-11-28 review.

## 2026-12-01 — Verify the signer uses the canonical value barrier

**Question and expectation.** After the canonical barrier moved to shekyl-core, would PRISM detect both a changed copy and a Cargo manifest that points its library at a different file? The three canonical files should match, and Cargo should select the audited source even though PRISM maintains its own package manifest.

**Ran.** From shekyl-prism at `e1e03f0`, with a sibling shekyl-core checkout containing `7d33d4b1a0`, the commands were:

```sh
git -C ../shekyl-core show 7d33d4b1a0:rust/shekyl-ct-barrier/COPY_MANIFEST > /tmp/ct-barrier.manifest
python3 scripts/ci/check_estate_manifest.py --set ct-barrier --root prism-ct-barrier --against /tmp/ct-barrier.manifest
python3 scripts/ci/check_estate_manifest.py --selftest
python3 scripts/ci/check_workspace_lints.py --selftest
cargo test --release --locked -p prism-ct-barrier
```

All three hashes matched (`src/lib.rs`, `AUDIT.md`, `LICENSE`). The copy self-test rejected an edited file and a missing file. The workspace gate accepted the default library and rejected a redirected library with the audited file still present. The release test `identity_and_masks` passed. The PR and push checks compare relevant changes against live core `dev`. The nightly also detects independent upstream changes. [Lint job at the tested commit](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/46649936296/job/142651093023)

**Derived.** The digest establishes which bytes PRISM carries. Cargo's resolved target establishes which file the signer dependency builds. The existing compiled-consumer checks continue to cover the register barrier on x86-64 and AArch64.

**Who.** Rick designated shekyl-core as canonical on 2026-11-29. The PR introduced the copy at `04f0e43`. Codex reviewed the gate, implemented the target and push-range checks, and verified both. Copilot identified the missing notebook record.

## 2026-12-01 — Stage 3 norm-equation design round

**Question and prediction.** Can the five-set model support a joint bound for key generation and repeated signing? Correlated blocks and a key-conditioned small-norm tail should remain explicit obligations.

**Read.** Compared §1 items 20–26 and `git show 53e2eb4:research/qlapoti-redesign/REPORT.md` with the native decisions on dev at `7e3371a`. Section 3 records both model schedules and the cost denominator.

**Derived.** Four contributions of at most 2⁻⁶⁶ would meet the invocation target by a union bound. **Open.** Independent design review, conditional probability bounds and native cost measurements. **Who.** Codex prepared the review draft.

**Review check.** The pinned Qlapoti test at `87fad7d` checks the sum against 2^(t−1) for transformed witnesses. Section 3 now gives both cases explicitly. The pinned keygen retries translation with no outer cap. The Section 5 exporter permits up to 16 attempts. A one-call native budget requires a caller contract.

### Follow-up, 2026-12-24 — The design round becomes input to hardening

The entry above records the round as the gate before Stage 3 code, which it was under G7. Rick's ruling of 2026-12-24 (G8, the entry of that date) changed that: the round's section is kept as `docs/SIGNER_SPEC.md` 3.12, input to the hardening stage, and the functional Stage 3 is specified in 3.1 to 3.11. The round's open items (independent design review, conditional probability bounds, native cost) stay open and move with it to the hardening stage; ledger O29 is reworded.

## 2026-12-04 — The rules: the estate set from shekyl-core, prism's own series, and their gates in CI

**Question.** The estate rules are canonical in shekyl-core and copied verbatim into the GUI and here; this repository's own rules are 901 to 999 (Rick, 2026-11-19; a vacated number is never reused). Can prism carry core's estate set byte for byte, keep everything of its old copies that is its own, and hold both in CI?

**Expected.** That the old copies would be core's text of about 2026-11-07 with little of prism's own in them.

**Found first (Derived).** The 45 old rule files sat in `.cursor/` itself. Cursor loads rules from `.cursor/rules/`, which is also where `AGENTS.md` points, so by that reading none of them was loaded as a rule; this was not observed in Cursor. They now sit in `.cursor/rules/`.

**Done.** Four commits on the branch `rules/prism-estate-4c`:

1. `480e45a`: the 35 files of shekyl-core's `.cursor/rules/ESTATE_MANIFEST` at `b021af2f7f`, byte for byte (31 estate rules, `vacated-numbers.tsv`, and the three gates). `check_estate_manifest.py` replaces this repository's older copy, and the barrier check runs unchanged with it.
2. `06001db`: the fourteen old copies that are not estate rules are deleted. Two are retired in core, two are ruled core-only (2026-11-27), and ten were tested against this repository; the pull request gives each verdict, and Rick rules them before the merge.
3. `bfdac3e`: twelve rules of prism's own series, each sentence citing its ruling by date and the record here that holds it: 901, 902, 903, 904, 906, 912, 913, 915, 916, 930, 950 and 991.
4. `36af80a`: the three gates in `ci.yml`'s `lint` job on every pull request, and the estate compare daily as the nightly's `estate-copy` job.

**Ran** (dev box, at `36af80a`):

- Every hunk of the 31 old copies of estate rules against core's text, by `diff -U0`: 129 hunks. Each line an old copy had and the estate text does not was searched for in the history of core's `.cursor/` on `dev`. Every line but one was there: 128 hunks are core's older text, replaced by the estate text, 13 of them with the core-only part now in a core companion. The fourteen deleted copies were put to the same test, and every line of them is core's text (one paragraph of the copy of core's sub-PR design rule is in its successor, `126-sub-pr-design-discipline`, line 135). The one that was not is the lab-notes item Rick added to the copy of 91 on 2026-11-13 (`e35d1d3`); it moved unchanged to `991-documentation-after-plans-prism`. No text only prism had was better than core's.
- `python3 scripts/ci/check_estate_manifest.py --against` core dev's manifest at `b021af2f7f`: "OK: 35 estate files match shekyl-core dev." `--set ct-barrier`: "OK: 3 barrier files match shekyl-core dev."
- `check_rule_scope.py --repo prism`: "OK: 43 rules load (31 estate, 12 prism); every estate rule attaches where it says." `check_vacated_rule_numbers.py --repo prism`: "OK: no citation of the 16 vacated rule numbers in 762 tracked text files." Each self-test passes. The three steps take 2.5 s.
- `check_runner_boundary.py` and its self-test, `check_action_pins.py`, `check_copyright.py`, `check_commit_trailers.py` and `actionlint` pass.

**Derived.** Every glob of a prism rule matches a tracked file, by the scope gate's own matcher. Opening `prism-field/src/lib.rs` attaches 32 rules, and `prism-signer/src/lib.rs` 33 (the pull request lists them). This was computed with that matcher, not observed in Cursor.

**Rulings confirmed by Rick, 2026-12-04.** The brief named rulings this repository had not recorded. Rick confirmed them on the review of `f4d1e5b`, each with its original date, and each is now one cited sentence of a rule:

- 2026-11-19: prism may keep code longer than core, because it may be testing alternatives or two branches of research (915).
- 2026-11-19: the signer is hardened for constant time whether or not Shekyl needs it (930).
- 2026-11-14: the prime is chosen at key generation and carried in the key; a mismatch at signing is an error (904).
- 2026-11-07: the C reference is a pinned submodule the Rust crates do not link (916).
- 2026-11-07: the Pi 4 verification count at `p500` must exist before PRISM is treated as an authorization leg; counts from other machines are not that gate (912).
- 2026-12-04, reading the rulings of 2026-11-08 and 2026-11-09: the operation count never refuses a change for costing more, and CI refuses a change whose fresh counts differ from the committed records, so a change in cost is committed with the code that caused it (912). The `op-counts` job does not change.

On the same review: the ten verdicts on the copies that are not estate rules are accepted; the reading of G2 in 903 is confirmed; the recorded dates stand (the runners ruling is 2026-11-23, the operation-count rulings 2026-11-08 and 2026-11-09). "All five sets are always compiled" is not written: it was amended on 2026-11-16, and 904 carries the amended form. Core's section on decoding untrusted bytes gets no prism rule; it becomes an estate rule through a core pull request after this one.

**Open.** No ledger row's evidence changes.

**Who.** Rick wrote the brief and rules on the verdicts and the rule text. The coding agent (Claude Code, `claude-opus-5-5`) made the copy, the classification, the rules and the CI change, and ran the checks; the session's advisor model reviewed the plan before the rules were written. Not yet reviewed.

## 2026-12-03 — Keep Montgomery encoding independent of coordinate length

The structural timing report recorded a conditional branch in x86-64 P248 sign normalization during Montgomery encoding. The encoder needs a bit of the magnitude at each public index. Read that bit directly and retain the input's mark. The sign is used once, after folding all limbs. Use the audited value barrier in the integer zero predicate so that other users of sign normalization also receive an opaque zero result.

The release probe taints the admitted key after the single admission exit. It confirms those shadow bits before calling the real signing intersection with each of the six committed fixtures per set. Its control must flag a known branch. The probe did not reproduce the original branch in its pre-fix build. The structural timing report records the compiler context in which the branch appeared.

## 2026-12-04 — A check that sees the encode branch, and the barrier rule

**Question and prediction.** The entry above says the release probe did not reproduce the branch it was written for. Two reviews asked why, and for a check that does. Prediction: the probe is compiled by a bare `rustc` call, generic code is compiled in the crate that uses it, and Cargo's release build of the same source has the branch.

**Did.** On a build VM (x86-64, rustc 1.97.1), `dev` at `aa56eb8`: `cargo test --release -p prism-ideal --lib --test ideal_lattice --no-run`, then the disassembly of every instance of `Modulus::encode`. Both test binaries have `or %rdi,%rsi; je` in `Modulus<11, 22>::encode` and no such pair in the other four instances. So the prediction held and a Cargo build shows the branch.

The new check is `scripts/ci/check_ct_taint.py` on the example `prism-ideal/examples/ct_taint.rs` (`docs/SIGNER_SPEC.md` 2.4.1). It marks the key's norm, root and pair and the challenge root undefined, runs admission and the intersection under Memcheck, and accepts a report only at the admission exit.

**Measured** (the same VM, the six committed keys of each set):

| Tree | `p248` | The other four sets |
| --- | --- | --- |
| `dev` at `aa56eb8` (`--tree`) | Reported at all six keys, in two places: `secret.rs:472` under `shr` under `Modulus<11, 22>::encode`, called for the challenge root (`intersection.rs:39`) and for the key's coordinates (`modulus.rs:92`) | The exit alone |
| This branch | The exit alone | The exit alone |
| This branch with the encoder back to the shift (the barrier alone) | The exit alone | The exit alone |
| This branch with the zero test's barrier removed (`magnitude_bit` alone) | The exit alone | The exit alone |

Each half of the fix removes the branch by itself in this build. At the exit Memcheck reports `SecretBit::declassify` and `bool::then_some` under `GuardedIdeal::admit`; the example's own test of the returned value is merged into them by the compiler and is not reported separately.

**Controls.** One planted branch on `x.is_odd()` at the top of `Modulus::encode`, required to be reported from inside `Modulus::residue`; one on `root[0].is_odd()` at the top of `GuardedIdeal::intersection`. Both were reported at their planted lines at all five sets, and nothing else was. The probe's intersection mode of the entry above accepted the second plant at all five sets, because it marked the key and not the root; that mode is removed and the probe's header says what the probe does not certify.

**The barrier rule.** The audit read `secret.rs`, `secret_steps.rs` and `limbs.rs` in full for every 0 or 1 and every mask made from secret limbs. Two had no barrier and were combined with a flag: the carry of `add_signed` and the last comparison of `div_word`. Both now pass `opaque_bit`. The table is in 2.1.3.

**Cost.** The whole check, 30 keys and 10 control runs with two rebuilds of the planted copy, took 199 seconds on the VM while another lane's test suite held most of its cores. Interleaved runs of the reduction bench on one core showed no difference between `dev`, the earlier head of this branch and that head without the barrier (best medians at `p248`: 1.527, 1.517 and 1.510 ms).

**Not validated.** The research lane's three methods have not been re-run at this head. AArch64 Memcheck has run only in CI. The check sees the committed keys, one binary an architecture, and branches and addresses only.

Who. Rick relayed the brief of 2026-12-04 from two reviews. The coding agent (Claude Code, `claude-fable-5-2`) built the check and the audit.

## 2026-12-05 — Estate rule 44 and the new rule 45 copied from shekyl-core `fe153f6243`

**Question.** The 2026-12-04 entry left core's section on decoding untrusted bytes to become an estate rule through a core pull request. That pull request (core #1627) merged as estate rule `44-decoding-untrusted-bytes`, and it changed rule 45's `indexing_slicing` line to cite 44. Does this repository's copy still match core's estate set byte for byte?

**Expected.** Two files differ from core's manifest at `fe153f6243`: rule 44 is missing and rule 45 is the older text. Nothing else.

**Done.** One commit on the branch `rules/estate-44-untrusted-bytes`, `0d3edc1`: `.cursor/rules/44-decoding-untrusted-bytes.mdc` added and `.cursor/rules/45-rust-lint-checks.mdc` replaced, both copied verbatim from core's `fe153f6243`. No other file changes; no prism rule cites 44.

**Ran** (dev box, at `0d3edc1`):

- `cmp` of both files against `git show fe153f6243:<file>` in core: identical.
- `python3 scripts/ci/check_estate_manifest.py --against` core's manifest at `fe153f6243`: "OK: 36 estate files match shekyl-core dev." Its self-test passes.
- `check_rule_scope.py --repo prism`: "OK: 44 rules load (32 estate, 12 prism); every estate rule attaches where it says." `check_vacated_rule_numbers.py --repo prism`: "OK: no citation of the 16 vacated rule numbers in 763 tracked text files." Each self-test passes.

**Open.** No ledger row's evidence changes.

**Who.** Rick ruled the estate rule in core. The coding agent (Claude Code, `claude-opus-5-5`) made the copy and ran the checks. Not yet reviewed.

## 2026-12-06 — Estate rules 30, 45 and 93 copied from shekyl-core `c4867437c4`

**Question.** shekyl-core's first-party round (core #1629 and #1631) moved its cryptography crates first-party and deleted the vendored `shekyl-oxide`. Three estate rules changed with it: `b8f1e29161` (30, 45 and 93: nothing is vendored), `1b38b6935c` (30: the serai crates are cryptography under its globs) and `4b90f627f0` (the core rule 145 that 45 points to). Rick ruled in `b8f1e29161` that the copies follow. Does this repository's copy still match core's estate set byte for byte?

**Expected.** Three files differ from core's manifest: rule 30's globs, rule 45's workspace list and its pointer to core rule 145, and rule 93's upstream example. Nothing else.

**Done.** One commit on the branch `chore/estate-rules-30-45-93`, `9093cfe`: the three files replaced, each copied verbatim from core dev. No other rule file changes. No prism rule or document names the vendored `shekyl-oxide`, core's crate-level `unsafe_code` exceptions or `UPSTREAM_MONERO_OXIDE_COMMIT` (`git grep`, no match), so nothing here leaned on the old text.

**Ran** (dev box, at `9093cfe`, core dev at `c4867437c4`):

- `cmp` of the three files against `git show c4867437c4:<file>` in core: identical.
- `python3 scripts/ci/check_estate_manifest.py --against` core's live manifest at `c4867437c4`: "OK: 36 estate files match shekyl-core dev." Its self-test passes.
- `check_rule_scope.py --repo prism`: "OK: 44 rules load (32 estate, 12 prism); every estate rule attaches where it says." `check_vacated_rule_numbers.py --repo prism`: "OK: no citation of the 16 vacated rule numbers in 763 tracked text files." Each self-test passes.
- `check_commit_trailers.py --base origin/dev --head HEAD`: "No AI-attribution trailer in the range."

**Open.** No ledger row's evidence changes. The copies lagged core's merges by most of a day, which kept the estate check red on every pull request here and in the GUI wallet. A core-side guard against that is with Rick.

**Who.** Rick ruled the estate rules in core. The coding agent (Claude Code, `claude-opus-5-5`) made the copy and ran the checks. Not yet reviewed.

### Follow-up, 2026-12-06 — Carry the intersection through the checked reducer

The reviewer reproduced the two P248 encode reports at `aa56eb8` and observed only the expected admission exit at `356deb0` with both original controls. The reviewer also ran guarded reduction of the tainted intersection through `Schedule::StepTable` on x86-64. It produced no additional reports across all five sets.

Codex extended the CI example to run that same path. The third control tests that Memcheck reports a conditional branch on a basis coordinate inside `Basis::step`. The checker builds the example with line tables and passes Cargo an explicit target directory, so an inherited `CARGO_TARGET_DIR` cannot redirect the binary away from the expected path.

## 2026-12-11 — Estate rules 44 and 45 copied from shekyl-core #1799 (`f7734ef34a`), and prism held to them

**Question.** Core #1799 rewrote estate rules 44 and 45 (Rick, 2026-12-11). Rule 45 now asks each workspace to set `unsafe_code` in its manifest and each crate that carries `unsafe` to repeat `deny` at its root. Each `unsafe` block carries a `// SAFETY:` comment. Rule 44 now asks a decoder to convert an input value with `from` or `try_from`, never `as`. Rick ruled that each copy lists the decoders rule 44 covers in its repository and every `as` on an input value in them, each fixed there or recorded for that repository's lane. Does prism meet the new text?

**Expected.** The workspace already forbids `unsafe_code`, and `prism-ct-barrier` already repeats its deny. `prism-bench` might lack its root line, and the fuzz package, being its own workspace, might set no level. Casts would appear in the integer arithmetic rather than in the decoders.

**Done.**
- `48a32bc` copies the two files verbatim from core's `f7734ef34a`, then:
  - adds `#![deny(unsafe_code)]` and a `// SAFETY:` comment on each of `prism-bench`'s two `unsafe` blocks;
  - sets `unsafe_code = "forbid"` in `fuzz/Cargo.toml`, and refreshes `fuzz/Cargo.lock`, which had been stale since `prism-verify` took `prism-prime`;
  - replaces `research_bytes`'s `bits as usize` with `usize::try_from(bits).ok()?`;
  - opens `docs/FOLLOWUPS.md` with the casts it did not fix.
- `aa34626` moves the sources digest in the three op-count records. CI's count showed that line was the only difference, because the cast fix changed `prism-verify`'s bytes.
- The decoders surveyed:
  - the default verifier's key, signature and response decoders, and the field, prime and isogeny layers under them;
  - `prism-int` and `prism-ideal`, behind the `signer` feature;
  - the parsers in `prism-signer`, `prism-compare`, `prism-vectors` and `prism-testkit`.
  
  Pull request #75 lists them by name. Each decoder widens input bytes with `u64::from` or `from_le_bytes`. `research_bytes` was the one `as` inside a listed decoder.

**Ran** (dev box, at `48a32bc`, core #1799 at `f7734ef34a`):

- `cargo fmt --all --check` and the fuzz package's fmt: clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. Also clean with `research-reduced-width` on `prism-verify`, and for the fuzz package's bins with the forbid.
- `python3 scripts/ci/check_estate_manifest.py --against` #1799's manifest: "OK: 36 estate files match shekyl-core dev."
- `check_rule_scope.py --repo prism`: 44 rules (32 estate, 12 prism). `check_vacated_rule_numbers.py --repo prism`: clean.
- `check_copyright.py`, `check_research_boundary.py`, and `check_commit_trailers.py --base origin/dev --head HEAD`: pass.
- In CI, the aarch64 op-count job compared the records with a fresh count. They differed only in the sources line, which `aa34626` updates.

**Open.**
- About 50 `as` casts sit past the decoders, in the limb, carry, Montgomery and division arithmetic that an input reaches. They are recorded in `docs/FOLLOWUPS.md` for the prism lane. None loses a value the arithmetic needs.
- The estate check here stays red until core #1799 merges.
- No ledger row's evidence changes:
  - C10 and C13 cite `op-counts.txt` and `op-counts-typed.txt`, whose counts did not move.
  - O17's `research_bytes` mutants are keyed by operator, and the fix adds none.
- The aarch64 `// SAFETY:` comment was compiled only by CI's aarch64 legs.

**Who.** Rick ruled the estate text in core and ruled that the copies follow. The coding agent (Claude Code, `claude-opus-5-5`) made the copy and the fixes, surveyed the decoders, and ran the checks. Copilot's review asked for this entry. Not yet reviewed.


## 2026-12-22 — Integer step contracts and signer rulings

**Question.** Which changes to the secret integer steps can the integer crate’s own tests distinguish?

**Expected.** The review brief predicted that a divisor above 2⁶³ could make both inputs of the quotient-bit OR true for a fitting quotient.

**Ran.** The complete [baseline nightly](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51073535818) at `0b1d075` recorded 595 caught, 30 missed, zero timed out and 99 unviable across eight integer shards. Its list matches the brief by method. The new contract tests run with `cargo test -p prism-int`.

**Ran.** At `3073fb6`, the new tests failed on 25 of the 30 baseline substitutions when replayed individually. The [complete integer dispatch](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51230957297) (`gh workflow run nightly.yml -f only=mutants-int` on the PR branch) reported 618 caught, 4 missed, 0 timed out and 99 unviable. All four misses match the recorded expressions in `MUTANTS.toml`, with zero unexplained misses or stale entries. [CI on x86-64 and AArch64](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51231038659) passed both the taint check and the assembly scan.

**Derived.** With remainder `r < d`, the next numerator is at most `2d − 1`. If it crosses 2⁶⁴, its low word is strictly below `d`. The predicted overlap can occur on an already oversized quotient. The division now compares the full 65-bit numerator to the divisor in one operation. The tests compare large-divisor quotients to unsigned 128-bit division and check overlapping causes of refusal. The shift and division equivalences are argued at the individual expressions in `MUTANTS.toml`.

**Rulings, Rick, 2026-12-22.** `SecretInt::magnitude_bit` stays public in `prism-int` for reads at public indices (spec 2.1.3, O49). The 2026-12-07 record in `88b33fd` was reverted by `8c3e16b` before #69 merged. At admission, overflow may take a visibly different exit from ordinary refusal; stage 5’s section revisits this choice (spec 2.2.3, O50). The organization runner group is to allow only `nightly.yml` and `mutants-shard.yml` at `refs/heads/dev`; Rick’s dated confirmation of the setting remains open (O37). **Superseded for O37 by the 2026-12-23 ruling below.**

**Who.** The reviewer proposed the cases and Rick supplied the three rulings. OpenAI Codex (GPT-6) checked the baseline, implemented the tests and division change, and wrote the equivalence arguments and records.

### 2026-12-23 — Rick replaces the O37 runner-group ruling

**Ruling.** Rick accepts O37 as it stands while he is the only person with push access and the only approver of outside contributors’ workflow runs. The runners stay registered to the repository, with no runner group and no change to the shard workflow. Before approving an outside contributor’s run, read its changes under `.github/` and refuse any run that names a runner label.

**Reason.** A group pinned to `dev` would prevent a nightly dispatched from a branch from reaching the runners. Both #76 mutation runs were such dispatches ([51230957297](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51230957297) and [51240853131](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51240853131)).

**Reopening condition.** Reopen O37 the day anyone else receives either push access or approval rights. Then move the runners to an organization runner group limited to `nightly.yml` and `mutants-shard.yml` at `refs/heads/dev`. Run mutation shards dispatched from any other ref on GitHub-hosted runners.

**Who.** Rick issued the replacement ruling. The reviewer confirmed the four equivalences and the division derivation at `8cab078`, ran the taint check across five sets and fifteen controls, and read the x86-64 `div_word` comparison (`cmp`, `sbb`, `setae`, with only the loop counter branching). OpenAI Codex (GPT-6) recorded the ruling and checked the merged spec 2.1.3 row against the review.

## 2026-12-23 — Testing arithmetic calls in the ideal layer (C3b)

**Question.** Which changes to arithmetic method calls can the ideal layer’s own release tests distinguish? Cargo-mutants generates operator substitutions and leaves method names alone.

**Expected.** Omitting one admission conjunct should fail the contract tests. Skipping zero conjuncts should preserve every result.

**Ran.** On `f72c5cf` with the new generator, `python3 -B scripts/ci/arith_mutants.py --list` enumerated 490 edits across 15 rules. A release run of shard zero with one inventory site confirmed both controls. The [first 12-shard dispatch](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51500465043) at `e5ac541` runs the entire list. The PR self-test uses a stand-in for Cargo to test verdicts independently of the Rust corpus.

**Who.** The reviewer specified the mutations and controls. Rick chose a project script in R7. OpenAI Codex (GPT-6) implemented the generator, shard integration and tests.

The following tests use numerical contracts that can be read independently of the mutation inventory.

| Test | What the corpus omitted |
| --- | --- |
| `starting_bounds_match_the_integer_formulas` | Every corpus key is well inside the configured limits. Independent big integers give the exact five-set limits, including the squared bound. |
| `constructor_enforces_the_supplied_norm_and_first_diagonal_limits` | A guarded corpus row supplies a valid input. Moving a private test bound to that row's value and one unit across it distinguishes strict norm admission from the inclusive first-diagonal check. |
| `generic_columns_require_each_pivot_and_canonical_residue`, `positive_diagonals_may_equal_the_limit` | A malformed generator or diagonal can fail several constructor checks at once. Exercise each column entry and both ends of each interval before the combined verdict. |
| `order_membership_checks_both_parities_and_marks_arithmetic_overflow` | The guarded rows have matching parities and values far from signed-magnitude overflow. Use the parity truth table and one overflowing difference for each coordinate pair. |
| `form_division_requires_exact_divisibility_by_the_whole_denominator`, `division_by_the_order_denominators_returns_quotient_and_exactness` | Oracle forms have integral coefficients. Signed small integers cover the remainders of each denominator. Reading the quotient separately distinguishes a wrong shift that can preserve a divisibility verdict. |
| `terminal_form_uses_a_half_open_half_diagonal_interval`, `a_large_quotient_undershoots_in_both_signs` | Expected final states alone did not distinguish all corrections. Check each tie on both Gaussian coordinates and the two signed estimates at a nonzero public test shift. |
| `terminal_products_preserve_the_sign_of_the_carried_norm` | Valid rows always have positive norm. The signed terminal product on a synthetic state can be checked independently of whether the constructor admitted the state. |
| `challenge_requires_both_ring_equations` | Ordinary rows compute their inverse. The four combinations of two equations in the ring of seven residues give each predicate a failing case with the other true. |
| `residues_add_subtract_and_center_at_the_boundaries` | Large corpus residues rarely land on exactly half the modulus. The seven-element ring exhausts sums and differences and checks each centered representative. |
| `diagonal_gaussian_span_requires_divisibility_of_each_coordinate`, `span_checks_use_the_complex_conjugate_and_test_both_images` | The first check reads membership of each coordinate for odd and power-of-two factors. The second uses a determinant with both parts nonzero and two column orders with different images. A rejected offer alone does not identify which membership failed. |
| `admission_checks_every_offered_column_and_both_order_numerators` | Mutate one element of an elementary test matrix and compute the expected shape, interval and span predicates directly. Negative pivots distinguish the sign in the determinant product. The corpus has valid HNF pivots and mostly valid columns. |
| `admission_predicates_include_the_equal_weight_pair_and_exclude_the_norm_limit`, `guard_bound_includes_the_last_integer_coordinate` | At an end-to-end refusal other checks mask the exact threshold. Test equal weights, zero weights, and the norm and guard inequalities at their integer endpoints. |
| `classes_read_and_write_the_corpus_tokens`, `schedules_write_the_measurement_row_tokens` | Corpus comparisons consume class tokens and test the numerical output. The two format tests assert the labels written for both classes and both schedules. |
| `norm_predicate_is_positive_odd_and_strictly_bounded`, `generic_constructor_keeps_earlier_refusals_after_an_exact_division` | The corpus norms are positive odd integers under the ceiling. Small signed values exercise the full predicate. A modified pivot or private bound on the existing tie fixture checks that a later exact division preserves an earlier refusal. |
| `normalized_form_reports_the_shape_and_integrality_of_both_columns`, `multiply_back_uses_the_original_signed_divisor` | Every accepted row already divides exactly. Independent integer dot and cross products test the shape and the four divisibility conditions separately. A negative offered divisor checks the signed multiply-back before admission consumes its bit. |
| `determinant_is_the_signed_diagonal_product_minus_both_squares` | A valid form has positive diagonals. Signed diagonal and off-diagonal entries test the determinant formula directly. |
| `large_steps_scale_both_the_vector_and_gram_updates` | A final reduced basis can hide which coordinate set the scale of an intermediate step. Test one nonzero coordinate at a time and check the vector, remainder and second diagonal after one step. |
| `a_negative_diagonal_marks_each_quotient_digit`, `a_clean_terminal_state_carries_each_input_mark_and_prior_refusal` | Valid diagonals are positive and valid rows are unmarked. Exercise the invalid unsigned divisor, then mark one terminal input at a time and check every output. The same terminal state with only a prior refusal tests its propagation. |
| `small_quotients_round_at_both_ties_before_and_after_normalization` | The reduction rows check the final pair. Euclidean division of small signed numerators tests both tie directions and repeats the same fractions with a diagonal wider than one word. |

The [first full run](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51500465043) on `e5ac541` dealt 490 sites across twelve shards. The counts were 354 caught, 121 missed, 15 unviable and zero timeouts. Shard zero caught the omitted conjunct and missed the no-op. The last shard finished 54 min 22 s after dispatch. Shard zero was slowest at 19 min 5 s including setup and upload, with 18 min 20 s in the script. The twelve scripts used 3 h 14 min 36 s in aggregate.

Of the 121 first-run misses, 19 are identities recorded by site. Thirty retained their names and failed local replays with the new tests. The other 72 changed names or disappeared when the constructor checks, normalization, division, or mark propagation changed structure, or when the lexer retained the full receiver before `?`. The [site-by-site dispositions and full head run](https://github.com/Shekyl-Foundation/shekyl-prism/pull/78) include both inventories. The width and sign arguments in the record apply to the five supported sets. The local clean-checkout taint run covered 30 fixture keys and detected fifteen planted controls. The linked x86-64 assembly scan passed all five sets.

### 2026-12-23 — A research question: key rerandomisation for recipient-only output keys

**Question (Rick).** Can a sender derive, from a recipient's public key and with no interaction, a fresh key that only the recipient can sign under? The form proposed: the sender walks a random isogeny from the recipient's curve; only a holder of the recipient's secret can carry it across the walk and sign on the new curve.

**Why it is asked.** shekyl-core's output key custody round found that the sender of a Shekyl output derives that output's post-quantum signing key, and that no standardised post-quantum signature has recipient-side key derivation (its `docs/design/PQ_OUTPUT_KEY_CUSTODY.md`, direction (b), with the literature it read). `docs/SECURITY_REVIEW.md` item 7 already named rerandomisation as unspecified.

**Open.** Two questions, neither examined: that the new curve is unlinkable to the recipient's, and that this library's key form supports the transport. No code, no model and no reading was done for this entry.

**Ruling.** Not for genesis. It is on the research list as LEDGER O52. A later Shekyl address version can make that round's anchor commit to a key of this library.

**Who.** Rick proposed the question and its form. Claude Code (`claude-fable-5-2`), working as shekyl-core's crypto-audit lane, recorded it.

## 2026-12-24 — The signer-first ruling and the functional Stage 3 specification (3a)

**Ruling, Rick, 2026-12-24: "confirm the new (old) approach".** Build a working signer first, then harden it for constant time. It is ledger row G8, and it restores the order of the rulings of 2026-11-21, where G4 puts hardening last. Stages 3, 4 and 5 are built functionally; the fixed-work norm-equation design becomes input to hardening and no longer gates Stage 3 code; Stage 2 stays constant-time with its gates on; the signer stays behind the `signer` feature, labelled not constant-time, with every exit from the secret type counted; and O51 runs alongside the Stage 3 specification. G7 is amended, O29 and O51 reworded, section 0 of the specification amended.

**Question.** Can Stage 3 (number theory, the prime-norm sampler, the equivalent ideals, the norm equation) be specified as a functional stage on what Stage 2 already returns, with a contract for each function that a test checks without an oracle?

**Expected.** That the Stage 2 reducer's Gaussian pair would serve in place of the reference's four-dimensional reduction for the box search of key generation, and that the norm equation would need a reduction of its own for the shortest equivalent ideal, whose norm is often even and which the reducer refuses.

**Read.** At `dev` `27f8c2d` and the reference at `87fad7d`: `qlapoti.c`, `lll/lll_applications.c`, `normeq.c`, `integers.c`, `intbig.c` (`ibz_sqrt_mod_p`, the `ibz_rand_interval` family, `ibz_probab_prime`), `signature/ref/lvlx/keygen.c`, `id2iso/ref/lvlx/dim2id2iso.c` from the call of `quat_qlapoti` to the chain, the witness test of `test/qlapoti.c`, and `scripts/c/export_s5_vectors.c`. Three things read there that the specification records as differences: `ibz_rand_interval_bits(m)` subtracts `m` after drawing, so its interval is `[−2^m − m, 2^m − m]`; `ibz_sqrt_mod_p` reports no root for a residue of zero; and `get_endtype` tests the residues `(2, 2, 2, 3)` of `(c₀, c₁, c₂, c₃)` modulo 4 where its own comment lists `(2, 2, 0, 3)`.

**Derived.** `docs/SIGNER_SPEC.md` section 3, with these results, none machine-checked on `dev`:

- The second prediction was wrong. The image of a terminal pair under the map to the shortest equivalent ideal is terminal, because the map is a similarity that commutes with the Gaussian integers. No second reduction is needed, so the reducer's refusal of even norms does not matter (3.5.3).
- The four columns of a terminal pair attain the lattice's four successive minima (3.5.1), so the first prediction holds for the box search, but on a basis that is not the reference's. No byte replay of the reference is available for the box search or the norm equation, and R2's 64 and 17 were calibrated on another basis.
- A sampler that draws the root directly is exactly uniform over the `ℓ + 1` ideals of a prime norm `ℓ ≡ 3` modulo 4, given 2.2.2's count of generic ideals (3.4). Both moduli on our path are 3 modulo 4.
- The reference's residue tables for the condition on `θ` encode two statements: `d₁` is odd, and `θ` is not 1 or `i` modulo `2·O0`, with one halving step when it is (3.6, step 7).
- The largest value of the stage is a dividend of the membership test that checks the norm equation's output against the signing intersection, 1,425 to 3,715 bits, inside the general width of 2.1.2 with 239 to 445 bits to spare (3.7). The first draft of the table had key generation's side only and gave 574; the signing-side rows were added in review before the pull request was read by anyone else.
- Byte replay of the reference at `e − 2` is not available through this Stage 3: the sampler draws other values and the box search and norm equation draw on another basis. What replay can still mean is stated in 3.8 and is open (O-3.11).

**Executed, not committed.** One scratch enumeration, in Python, for step 7: over all 512 residue classes modulo 8 of an integral `θ` whose norm is 7 modulo 8, the derived rule and a transcription of `get_endtype` agree except on the class `(2, 2, 0, 3)` modulo 4, where the derived rule transforms and the reference's code refuses. Part 3d commits it as a test. The width table was computed by a scratch script from `(e, f)` and `WIDTH_BITS`; its checker is owed by the code parts (3.7). Because neither is committed, the specification labels both **Derived**.

**Not done.** No Stage 3 code. No measurement: R2's bounds stay provisional at `p324` and `p664` until parts 3c and 3d report (3.10). The reference was read and not built or run. The handoff of the same date reports `cargo test --locked --release -p prism-int --test oracle_number`, the `number::` unit tests and both surface checks passing at `27f8c2d`; they were not run again for this entry, which changes no code.

**Open.** The thirteen items of 3.11. Three are Rick's to rule: the crate's name (O-3.7), what replay at `e − 2` means now (O-3.11), and where R3's question is looked at (O-3.12). Two could change the design before code: whether `prism-prime`'s test can serve as Stage 3's (O-3.1), and whether the reducer's generic class takes the ideal of norm `D` at every set (O-3.2; its limits were read in `reduce.rs` and admit `D`, and no test was run).

**Who.** Rick ruled; the ruling had no number, and "G8" was assigned when it was recorded. The reviewer (Claude, `claude-fable-5-2`, in a chat session) wrote the ruling's table and the brief for part 3a. A coding agent (Claude Code, `claude-fable-5-2`) read the reference, derived the statements above and wrote section 3, the ledger changes and this entry. Nobody has checked the derivations: the section is not reviewed (G3), and its review is the next step before part 3b.

### Follow-up, 2026-12-24 — Review of section 3, and what it changed

**Read.** Two reviews of the pull request. An automated review of the first push, and the reviewer's (Claude, `claude-fable-5-2`, in a chat session, read-only) at the second push, `813f468`. The reviewer reports re-deriving the sampler's uniformity and root count, both lemmas of 3.5, the two conditions of 3.6, each step of step 7 and E5, recomputing that each `D` is 3 modulo 4, and enumerating step 7's residues with the same figures as the entry above (32 classes of norm 7 modulo 8; the section's rule accepts 8, the reference's table 7; one class of difference). Those are the reviewer's checks, reported and not committed here. The reviewer did not check the width table's arithmetic or the reducer's limits at the norm `D` (O-3.2).

**Wrong in the section as first written, and changed.**

- 3.6 step 2 dropped a generator when the target `m` was not positive. A negative `m` does not make the pass fail: the shift of step 3 can shorten `z₁`. The test is now the bound on `z₂` that holds for every pair, and step 5's `M > 0` decides the rest. Found by the automated review.
- The cap `nonresidue` was 64, with the sentence that the least non-residue is far below 64 "for every prime of these sizes that has been examined". Nothing had been examined, and the statement is false as a prediction: among primes that are 1 modulo 8, the ones modulo which all 17 odd primes below 64 are residues have density `2⁻¹⁷`, so about one square root in 131,000 would have ended a norm-equation call. The cap now covers candidates up to 1,024 (171 odd primes, density `2⁻¹⁷¹`), and the section says the error is not turned into a refusal by F4 or F10. Found by the reviewer.
- The cap `box` was the reference's `129⁴`, which is days of primality tests and so no cap. It is now 65,536, derived from the prime density with the admitted fraction as a stated assumption, and 3c confirms or changes it before F8's code merges. Found by the reviewer.
- 3.4 said no closer approximation to uniform was needed by the security argument. That is true of the sampler's output and not of a signature's response (review, 2026-12-24). The same review wrote that the response is the output conditioned on the draw not being discarded, and that 3.4, 3.10, 3.11 and ledger O4 say the distance equals the discard rate. **Corrected 2026-12-31:** a success probability that depends on the stream reweights the output, and the distance is at most the discard rate (this date, *The discard rate bounds the distance*). Found by the reviewer.

**Added.** That the name of the cap reached is a function of secret data and Stage 5 returns one undifferentiated failure (3.9 H12, O-3.13). That the Python oracle's functions are committed before the Rust they check and every disagreement is recorded here with the side that was wrong (3.8). That the derivation of the reference sampler's uniformity is not relied on (3.4).

**Executed, not committed.** The count of odd primes up to 1,024 (171) and below 64 (17), and the five values of `64·(ln 2)²·B`, by a scratch script.

**Open.** The reviewer recommends accepting the three proposals that are Rick's (O-3.7, O-3.11, O-3.12). They are recommendations and stay open in 3.11 until he rules. Whether the `get_endtype` discrepancy is reported to the reference's authors is his as well.

## 2026-12-24 — Stage 3 rulings R8 to R10, and the report to the reference authors

**Ruling (Rick, 2026-12-24, after the review of section 3).** Four, given without numbers; the first three are recorded as R8 to R10, numbers assigned here.

1. **R8, no byte replay of the reference** ("yes, 1 works for me"). The production signer has no dependency on the reference, and "replay at `e − 2`" is dropped as a concept. Two test-only cross-checks stay, at the three sets the reference builds for: the deterministic functions return the reference's values, and the reference's norm-equation outputs pass our postconditions E1 to E6 at the exponent they were produced at. The end-to-end oracle is the verifier, in Stage 5.
2. **R9, the Montgomery model of a key is looked at in Stage 4's section** ("agree"). Ledger O28 stays open until then.
3. **R10, the Stage 3 crate is `prism-norm-equation`**, re-exported as `hazmat::norm_equation` ("I actually like prism-norm-equation"). It replaces the proposal `prism-normeq`.
4. **The `get_endtype` discrepancy is reported to the PRISM authors** ("please notify them"). It was posted on 2026-12-24 from Rick's account as [PRISM_v2 issue 1](https://github.com/mariascrs/PRISM_v2/issues/1), and read back after posting: title and body as drafted. If the authors reply or fix it, the row of the "where we differ" table in `docs/SIGNER_SPEC.md` 3.6 is updated with the outcome. Our rule in step 7 does not change either way.

**What changed in the documents.** The specification's rulings list (R3 marked ruled; R8 to R10 added), section 0's exponent row, the notes at 1.6, 2.1.4 and 2.2.7, the paragraph of 3.8 on replay, 3.10's crate, O-3.7, O-3.11 and O-3.12 of 3.11 (closed), two sentences of 3.12, and the row of 3.6 that now carries the issue's link. The ledger: rows R8 to R10, R3, O28 and O29. Section 3's status says reviewed: the review of 2026-12-24 is in the follow-up above.

**Read.** The review of section 3 and the brief for part 3b, both of 2026-12-24.

**Not done.** No code in this entry. The earlier entries of this date keep the proposal's name `prism-normeq` and their open questions as they were written.

**Who.** Rick ruled and posted the issue through the coding agent (Claude Code, `claude-fable-5-2`), which drafted nothing of its text: the text was drafted in the reviewer's session (Claude, `claude-fable-5-2`). The coding agent checked the draft against the pinned reference at `87fad7d` before posting (the line, the comment's list and the two norms modulo 8) and recorded the rulings.

## 2026-12-24 — Stage 3 part 3b: the number theory on public integers (F1 to F6)

**Built.** The crate `prism-norm-equation`, module `number`: F1 (uniform by rejection, and the symmetric interval), F2 (the square root modulo an odd prime), F3 (the probable-prime test), F4 and F5 (the two sums of two squares) and F6 (the reduction in dimension 2 and the close vector), with the error type (`Exhausted` with the cap's name, `Source`, `Int`, `Invariant`) and the random-source trait. The front crate re-exports it as `hazmat::norm_equation` under `signer`. Not built: F7 to F10, any ideal, any curve, any constant-time work.

**O-3.1, answered (Read).** `prism-prime`'s test could not take Stage 3's operands as the crate stood: its test of a given integer, `is_baillie_psw`, was private. It is public again (`4800443`) and F3 calls it. There is one primality test in the workspace and ledger O34 is closed. **This changes an existing crate's public surface by one function**, which the verifier re-exports; the brief's acceptance says no existing surface changes. The other way to close O-3.1 is a second implementation, which is what O34 exists to prevent. Put to Rick; not ruled when this entry was written.

**The oracle before the Rust.** `scripts/stage3_oracle.py`, standard library only, writes `prism-norm-equation/tests/data/number.tsv` (17,017 lines), which the crate's test reads at one and two limbs and at the five general widths. Each function's oracle is a commit of its own before the Rust it checks: `e1521dc` then `007a480` (F1), `548d826` then `6ef2571` (F2), `36ffa4c` then `9ace2e6` (F3), `b11b317` then `1b2fdbd` (F4), `44c51a4` then `cd840b2` (F5), `14bc6d9` then `a2419cb` (F6).

**Disagreements between the oracle and the Rust: none.** Each function agreed with its lines on the first run. One failure on the way was neither's: a unit test of F2 built the prime with least non-residue 67 with the multiplier 13 where the oracle's, and the prime's, is 12 (`0x4a82a5ce75b5bfa6fa321`); the test was wrong.

**Ran: the reference's values** (`9604b0e`; `PRISM_REF_BUILD=<the pinned reference's build> sh scripts/check_number_conventions.sh`; the reference at `87fad7d`, Release, mini-gmp, built on the development machine). The oracle's `sqrt`, `cornacchia` and `extended` lines were given to `ibz_sqrt_mod_p`, `ibz_cornacchia_prime` with `n = 1`, and `ibz_cornacchia_extended` with each level's parameters:

| Level, widths in limbs | Roots and refusals of a root | The residue zero | Primes: pair or none | Extended: pair or none | Outside the reference's contract | Refused by our width | Differences |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lvl1: 1, 2, 26 | 5,032 | 84 | 205 | 722 | 305 | 1 | 0 |
| lvl3: 38 | 210 | 10 | 19 | 47 | 25 | 1 | 0 |
| lvl5: 49 | 210 | 10 | 19 | 47 | 25 | 1 | 0 |

6,615 comparisons. All 448 pairs are the reference's in order and in sign. So F2's root convention is the reference's (2.1.4), F4's "larger first" is what the reference's stopping remainder is on every prime tried, and F5 multiplies the same factors in the same order. The one difference of convention is the one 3.3 states: for a residue of zero the reference writes zero and returns "no root". A line outside the reference's contract is not given to it: a composite or non-positive modulus (it can search for a non-residue for ever, or divide by zero) and a target below one (its division loop does not end). Four planted faults, one at a time, each failed the check: a wrong pair at 38 limbs, a root where there is none at 49, a wrong extended pair at 26, and the other root `ℓ − r` at one limb. **The message of commit `9604b0e` says 5,112 roots and refusals; the figure is 5,452.** The commit is not rewritten.

**Ran: mutation.** `cargo mutants -p prism-norm-equation --test-package prism-norm-equation --no-shuffle` (cargo-mutants 27.1.0), whole, on the development machine:

| At | Mutants | Caught | Unviable | Missed | Timeout |
| --- | ---: | ---: | ---: | ---: | ---: |
| the tree before `e125f62` | 192 | 114 | 70 | 8 | 0 |
| `e125f62` | 190 | 120 | 70 | 0 | 0 |
| `aa17e36` | 195 | 120 | 74 | 0 | 1 |
| `3ddfd98`, `square_root.rs` alone, the one file changed since | 45 | 29 | 16 | 0 | 0 |

The eight misses and what each got: the count of Cornacchia's divisions not rising (a test: the cap's test asked for one division only); either conjunction of the reduction's check (a structural change, `require_reduced`, and a test of each condition alone); the length and oddness of F2's modulus, twice (a test: the root of zero modulo each refused modulus, which the integer layer does not refuse later); the guard on a candidate that is a multiple of the modulus, twice (a structural change: the guard was never false, and is gone); the test after Tonelli–Shanks's outer loop (a structural change: it was unreachable). The timeout was the inner loop's count not rising, which a composite modulus then never leaves; the loop is now a range over the order.

`scripts/ci/arith_mutants.py`'s list has the crate's five source files; the tool now runs the tests of the crate a site is in. The crate's sites alone, by a scratch driver that calls the tool's own `inventory` and `trial` (not committed; the nightly's twelve shards run them with the ideal layer's):

| At | Sites | Caught | Unviable | Missed |
| --- | ---: | ---: | ---: | ---: |
| `e320e99` | 88 | 72 | 14 | 2 |
| `aa17e36` | 84 | 70 | 14 | 0 |

The two misses: the factor of two in the close vector's bound (a test, of `require_close`), and `modulus − 1` against `modulus + 1` in the exponent `(ℓ − 1)/4` of the branch 5 modulo 8. The second is an equivalence, checked: for `ℓ = 8k + 5` both shifts give `2k + 1`. The exponent is now `ℓ >> 2`, the same integer, and the site is gone. The inventory at `3ddfd98` is 555 sites, 84 of them this crate's.

**Every `Invariant` is reached by a test that names it** (`aa17e36`): thirteen names, in one module. Five are checks a right function never fails; each is a function of its own that a test gives a wrong value. Composite moduli reach four of F2's. A test formats every error and finds no integer in it, and the surface check refuses an error variant that carries one.

**Caps.** Each is reached by a test, with its name: `uniform` (128 draws of `0xff` at a bound of 3, in the oracle's file and through the public function), `nonresidue` (1,023 candidates: the prime above with least non-residue 67 at a count of 65, and the square of 1,031 through the public function), `euclid` and `valuation` (the private function at a count below the one needed, for F4, F5 and F6).

**Ran: widths** (`2574a54`; `python3 -B -S scripts/ideal_widths.py`, in CI). Eight rows of 3.7 are recomputed from the parameter files, every cell. A changed cell and a removed row each fail it.

**Measured** (`c332444`; `python3 -B scripts/stage3_oracle.py --measure`). 3.10's row for this part, over the oracle's operand sets, by width in limbs. The five sets are 26, 33, 38, 49 and 65. **Read with care:** these operands were chosen to reach every branch and refusal, so the counts say what the tests cover and are not rates a signer would see. The rates are 3c's and 3d's to measure, on keys.

| | 1 | 2 | 26 | 33 | 38 | 49 | 65 |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 `uniform`: calls that returned / draws / most in a call | 54 / 1,840 / 128 | 54 / 1,967 / 128 | 57 / 1,974 / 128 | 55 / 1,968 / 128 | 55 / 1,967 / 128 | 57 / 1,967 / 128 | 55 / 1,969 / 128 |
| F1 `uniform`: exhausted / source refused / bound below one | 14 / 34 / 2 | 15 / 39 / 2 | 15 / 36 / 2 | 15 / 38 / 2 | 15 / 38 / 2 | 15 / 36 / 2 | 15 / 38 / 2 |
| F1 symmetric: calls that returned / draws / most in a call | 11 / 10 / 2 | 11 / 13 / 3 | 11 / 11 / 3 | 10 / 12 / 3 | 9 / 8 / 3 | 10 / 12 / 3 | 9 / 10 / 4 |
| F1 symmetric: source refused / radius below zero | 4 / 1 | 4 / 1 | 4 / 1 | 5 / 1 | 6 / 1 | 5 / 1 | 6 / 1 |
| F2: a root, modulus 3 modulo 4 | 1,139 | 44 | 53 | 53 | 59 | 54 | 53 |
| F2: a root, 5 modulo 8, first case / second case | 339 / 333 | 15 / 20 | 9 / 5 | 12 / 5 | 4 / 8 | 6 / 9 | 9 / 6 |
| F2: a root, 1 modulo 8 (Tonelli–Shanks) | 493 | 113 | 84 | 90 | 88 | 86 | 87 |
| F2: no root / the residue zero | 2,220 / 56 | 106 / 18 | 59 / 10 | 50 / 10 | 51 / 10 | 55 / 10 | 55 / 10 |
| F2: modulus refused / `nonresidue` exhausted / invariant | 7 / 5 / 8 | 7 / 5 / 8 | 7 / 5 / 0 | 7 / 5 / 0 | 7 / 5 / 0 | 7 / 5 / 0 | 7 / 5 / 0 |
| F4: a pair | 50 | 50 | 12 | 12 | 12 | 12 | 12 |
| F4: none, below two / not 1 modulo 4 | 4 / 107 | 4 / 107 | 4 / 11 | 4 / 11 | 4 / 11 | 4 / 11 | 4 / 11 |
| F4: on a composite: invariant / `nonresidue` exhausted / modulus refused | 48 / 1 / 1 | 48 / 1 / 1 | 1 / 1 / 1 | 1 / 1 / 1 | 1 / 1 / 1 | 1 / 1 / 1 | 1 / 1 / 1 |
| F5: a pair, cofactor one / cofactor a prime | 183 / 4 | 24 / 8 | 23 / 8 | 23 / 8 | 23 / 8 | 23 / 8 | 23 / 8 |
| F5: none, below one / cofactor composite / cofactor a prime 3 modulo 4 | 2 / 180 / 258 | 2 / 8 / 10 | 2 / 7 / 9 | 2 / 7 / 9 | 2 / 7 / 9 | 2 / 7 / 9 | 2 / 7 / 9 |
| F5: the cofactor longer than the test's width | 0 | 0 | 1 | 1 | 1 | 1 | 1 |

No F4 line is a prime that is 1 modulo 4 without a pair, and no F5 line a cofactor with a pair that was refused: the measurement fails if it finds one.

**Departures from the section, and why.**

- `is_baillie_psw` of `prism-prime` is public (above).
- The crate has one external dependency, `zeroize` at `prism-int`'s pin, where 3.10 said none: F1 wipes the buffer it draws into, which holds what becomes a secret. It is already in the signer's build through `prism-int`. 3.10 now says so.
- F3 and F5 take the width of the primality test as a type parameter, since no parameter set is bound in this part.
- Tonelli–Shanks's outer loop has no counter of its own: the order of `c` falls at every turn and is its count. Its inner loop is a range over that order.
- 3.3 said a composite modulus of F2 gives `Invariant`. It gives that, `Exhausted(nonresidue)`, `None` or a true root, and never a wrong root; 3.3 now says so.
- The nightly job is two shards: the crate's mutants are some 45 minutes of one core.

**Also changed.** The operation-count records carry a digest of their sources, which include `prism-prime` and the lock file; the digest's line changed in the three records and no count did (`e320e99`). `scripts/ci/check_research_boundary.py` knows the `signer` feature's third crate.

**Not run here.** The nightly's twelve arithmetic shards as a whole, the big-endian job (it leaves this crate out, as it does the integers and the ideal layer), and anything at a set's own sampled operands.

**Who.** Rick ruled and briefed (the brief of 2026-12-24, evening). The coding agent (Claude Code, `claude-fable-5-2`) wrote the oracle, the crate, the checks and this entry. Not reviewed.

**Follow-up, 2026-12-24: the rulings on part 3b.** Rick ruled on pull request 84 at `d66177e`; the two are recorded as R11 and R12, numbers assigned here.

1. **R11, `prism_prime::is_baillie_psw` is public** ("Also yes to making is_baillie_psw public"). One primality test in the workspace; ledger O34 closes. The question this entry left open under O-3.1 is answered.
2. **R12, `prism-norm-equation` depends on `zeroize` at `prism-int`'s pin** ("It would be hard to create a cryptographic library without Zeroize, so I have no problem adding that"). Standing: a signer crate may take `zeroize` at the workspace's pin without a further ruling. Any other new dependency still needs one.

Changed: the specification's rulings list, 3.3 (F3) and 3.10's sentence on dependencies; ledger rows R11, R12 and O34. No code.

## 2026-12-25 — Stage 3 part 3c, first pull request: the sampler and the shortest equivalent ideal (F7, F9)

**Split.** Part 3c is two pull requests, as the brief of 2026-12-24 allows: F7 and F9 here, F8 second. F8 brings the exit X1, the caps `box` and `gauss`, O-3.4 and every measurement that needs a key.

**Built.** In `prism-norm-equation`: the module `sample` (F7, `sample_root`, and the type `Root` with its two forms of the ideal), the module `equivalent` (F9, `shortest_equivalent`, and the type `Shortest`), and a private module `width` for every change of limb count. The crate now depends on `prism-ideal`; `check_no_upward_edge.py` has the edge. Not built: F8, F10, any curve, any constant-time work.

**O-3.2, closed (Ran).** `f38d02f`; `cargo test -p prism-norm-equation --test norm_d`. At each of the five sets, 48 roots of the ideal of norm `D` from the oracle's stream: the generic class of `Basis::from_intersection` accepts the generic pair, `reduce` ends, no output is marked, and the pair and the form are the ones the exact step of `scripts/stage2c_oracle.py` reaches. 48 of 48 at `p248`, `p324`, `p376`, `p500` and `p664`. No line of Stage 2 changed.

**The oracle before the Rust.** `scripts/stage3c_oracle.py`, standard library only, writes `prism-norm-equation/tests/data/ideal.tsv` (1,468 lines) and is run with `--check` in CI. Oracle commits `9656fa2`, `400f96f` and `a9663bb` precede F7's `4d7f74f`; `f96048d` precedes F9's `9f8b956`. One exception, stated: `6f3bd17` added F7's refusal of an over-long modulus to the oracle and to the Rust in one commit.

**Disagreements between the oracle and the Rust: one, the Rust wrong.** F7 squared `y` before reducing it, which overflows the type when the modulus is longer than half the width: found at one limb with `ℓ = 2^32 − 5` (line 64 of the root lines). The Rust now reduces first, with `mul_mod`, and refuses before any draw a modulus longer than half the width, which `mul_mod` would refuse later (`6f3bd17`). F9: none, on 80 ideals at the five sets and 217 toy lines. Three other failures on the way were the tests': a range for `ℓ = 3` computed with the wrong power of two, and twice an expectation for F9 written by hand where the code and the oracle agreed; the hand-written cases are gone and the oracle's lines stand in their place.

**O-3.9, closed at toy size (Ran).** `cargo test -p prism-norm-equation --test sample`. For 17 pairs `(p, ℓ)`, the Rust run on every pair `(y, σ)` gives each left ideal of norm `ℓ` exactly once, the ideals being those the oracle enumerates as lattices closed under the order, with no use of the root form. Both forms (the Gaussian pair and the generic pair of Stage 2) name one ideal at all five sets, with the conjugate root as a control that fails.

**O-3.8, closed at toy size (Ran).** `python3 -B scripts/stage3c_oracle.py --check`. Over the primes 3, 7, 11, 19, 23, 31 and 43 and the odd norms below 20: 671 left ideals; the statement of 2.4.2 holds on each, 242 with `n` even; 10,736 general terminal pairs made by 16 changes of unit determinant (5,677 of them with an odd first coefficient), all four units reached; both lemmas of 3.5 hold on each (the four columns attain the successive minima, in a box bounded from the Gram matrix; `(2n, 0, 0, 0)`, `(g, ε)` is terminal). Controls: of the generic-shaped pairs that are not closed under the order, 279 of 279 are refused by the second diagonal, and of 384 pairs in a small box that have the determinant of an ideal's pair and are not one, the statement's divisions refuse 192 and pass 192. So the divisions alone do not prove an ideal; F9's contract takes a pair Stage 2 made.

**Ran: the reference's values** (`feb96e7`; `PRISM_REF_BUILD=<the pinned reference's build> sh scripts/check_shortest_conventions.sh`; the reference at `87fad7d`). The oracle's ideals at `p248`, `p376` and `p500`, 16 a set, given to the reference's shortest-equivalent function: its small norm equals F9's `n` on 16 of 16 at each level. Any difference fails the check, in either direction; a planted larger and a planted smaller value each failed it. Test only (R8). It is a step of the `c-vectors` job.

**Ran: mutation.** `cargo mutants -p prism-norm-equation --test-package prism-norm-equation --no-shuffle -f` on the four files this part wrote or changed (`sample.rs`, `equivalent.rs`, `width.rs`, `error.rs`), on the development machine, at `9f8b956` (the four files have not changed since, but for the unit test of the largest pair): 139 mutants, 65 caught, 74 unviable, 0 missed. One miss on the way, at `4d7f74f`: `<` for `<=` in the check that a root is below its modulus; a test now gives the check a root equal to the modulus. F9's bound was first `n ≤ ⌊√(p/2)⌋` with a clause `n < 1` that no input reaches; it is `n² > ⌊p/2⌋` refused, one comparison, and the clause is gone. The arithmetic tool's list has the three new files: their sites alone, by the scratch driver of part 3b that calls the tool's own `inventory` and `trial` (not committed), at `b8a7f7c`: 50 sites, 45 caught, 5 unviable, 0 missed. The nightly's twelve arithmetic shards were not run as a whole.

**Every `Invariant` is reached by a test that names it**: 21 names, 8 of them this part's (`root`, and seven of F9's: the mark, the norm, the second diagonal, the Hermitian product, the unit, the form, the bound). The cap `root` is reached through the private function at a count below the one needed, and through the public one on a stream whose every `y` is out of range.

**Secret hygiene.** `Root` and `Shortest` say **A secret.** in their documentation; `check_norm_equation_surface.py` now requires every type with fields to say that or **Public.**, and refuses a secret one that derives or implements `Debug`, `Display`, a comparison or `Hash` (ten selftest cases). A compile-fail doctest holds it for each, beside one that compiles. Both wipe on drop, as do the buffers of each draw. No error carries an integer; `no_error_formats_an_integer` covers the new variants. Exits: X2 is row 7 of 2.1.3 (thirteen integers, one call site); a test fixture is row 6. `check_secret_exits.py` counts 7 call sites and 7 rows.

**Ran: widths.** `python3 -B -S scripts/ideal_widths.py` recomputes four more rows of 3.7 (F7's modulus, F9's norm `T`, F9's Hermitian numerator, F9's `N4(V)`) and reads two tests against the table. `the_largest_root_crosses_and_one_bit_more_is_refused` takes, at each set, the longest modulus the table allows through the change of width, and is refused one bit above the width. `the_largest_pair_is_taken_and_one_bit_more_is_refused` gives F9, at each set, the prime `2^L − 1` and a principal ideal whose norm has the table's length of `T`, so that `N4(V) = (p + 1)·T`; a term one bit above the general width is refused. A wrong figure planted in a test's line fails the script.

**A row 3.7 lacked.** F9 as built forms `N4(V)` to check the form it is given, at most `2pT`: 901, 1,165, 1,355, 1,786 and 2,360 bits at the five sets, longer than the Hermitian numerator's row (779 to 2,029) and well inside the general width (1,664 to 4,160). 3.7 has the row now and the script recomputes it. Found when writing the largest-value test, not by a failure.

**Measured** (the binary built at `72bd3d9`; after it the crate gained one unit test and no other line; `cargo run --release -p prism-norm-equation --example measure_3c -- <set> 100000 4096`, on the development machine, the stream SHAKE256 of a fixed label). The example calls the public surface only. **At `p324` and `p664` these figures are the only evidence: there is no reference build and nothing to compare with.**

F7, 100,000 calls a set for each modulus. `D` is just above a power of two, so half the draws of `y` are out of range and half the rest have no root: one attempt in four returns. `q` is below a power of two by `s²`.

| Set | Modulus, bits | Attempts | Mean per call | Most in a call | Reached `root` (256) | log2 of the chance of 256 failures at the measured rate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | `D`, 513 | 401,147 | 4.01 | 44 | 0 | −106 |
| `p248` | `q`, 491 | 201,466 | 2.01 | 17 | 0 | −253 |
| `p324` | `D`, 769 | 399,075 | 3.99 | 37 | 0 | −107 |
| `p324` | `q`, 643 | 228,173 | 2.28 | 20 | 0 | −213 |
| `p376` | `D`, 769 | 401,219 | 4.01 | 45 | 0 | −106 |
| `p376` | `q`, 747 | 211,362 | 2.11 | 17 | 0 | −237 |
| `p500` | `D`, 1,025 | 399,048 | 3.99 | 45 | 0 | −107 |
| `p500` | `q`, 995 | 224,243 | 2.24 | 19 | 0 | −218 |
| `p664` | `D`, 1,537 | 399,888 | 4.00 | 39 | 0 | −106 |
| `p664` | `q`, 1,323 | 222,478 | 2.22 | 21 | 0 | −220 |

The cap `root` stands at 256.

F9, on 4,096 ideals of norm `D` a set, each sampled by F7 and reduced by Stage 2. **This is not the measurement 3.10 asks of F9**, which is over the intersections of keys with challenge ideals and waits for F8's keys in the second pull request. It is what can be measured without a key.

| Set | Ideals | Refused | `n` even | Bits of `⌊√(p/2)⌋` | Bits of `n`: least, most common, most | `n` at the bound's length |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| `p248` | 4,096 | 0 | 2,018 | 125 | 119, 124, 125 | 1,472 |
| `p324` | 4,096 | 0 | 2,089 | 163 | 156, 162, 163 | 118 |
| `p376` | 4,096 | 0 | 2,092 | 191 | 185, 190, 191 | 800 |
| `p500` | 4,096 | 0 | 2,022 | 252 | 245, 252, 252 | 2,102 |
| `p664` | 4,096 | 0 | 2,046 | 334 | 328, 333, 334 | 943 |

Half the norms are even, which is what O4 of the ledger asks about. The share at the bound's own bit length follows where `⌊√(p/2)⌋` falls between two powers of two.

**Departures from the section and the brief, and why.**

- The oracle of this part is a file of its own, `scripts/stage3c_oracle.py`, where the brief names `scripts/stage3_oracle.py`: the F9 checkers take a minute, and 3b's file and its lines stay as reviewed. 3.8 names both.
- F7 refuses a modulus longer than half the width, before any draw. 3.4 did not list it; the integer layer's `mul_mod` has that bound, and a refusal after secret draws would be a later and less clear one.
- F9 reports a marked input (an integer Stage 2 flagged) as `Invariant`, not as an error of the integer layer: a marked value reaching F9 is a fault of the caller's chain, and the error carries no integer either way.
- F9 checks more than 2.4.2 asks: the form Stage 2 returned against the one recomputed from the pair, and `n² ≤ ⌊p/2⌋` on every output. Each is an `Invariant` with a test.
- The measurement example and no test uses `sha3`, as a development dependency at the workspace's pin, for its stream. The crate is already in the workspace and in the lock file; the brief says no new dependency, development ones included, without asking. **Put to Rick as a question.** The tests' streams are the oracle's recorded bytes and need no hash.
- The reference comparison is a second script and C file (`check_shortest_conventions.sh`), a step of the existing `c-vectors` job, not a new job.

**Also changed.** The operation-count records' digest line (the lock file is a source); no count changed. `docs/PRISM_CI_DESIGN.md` names the two new steps.

**Not run here.** The nightly `mutants-norm-equation` job and the arithmetic shards as a whole; the big-endian job (it leaves this crate out); `cargo deny` locally (CI runs it); anything of F8.

**Who.** Rick briefed (2026-12-24). The coding agent (Claude Code, `claude-fable-5-2`) wrote the oracle, the code, the checks and this entry. Not reviewed.

**Follow-up, 2026-12-25: the nightly job.** `mutants-norm-equation`, dispatched on this branch at `430febd` (https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51750361854), both shards, the whole crate: 322 mutants, 176 caught, 146 unviable, 0 missed, 0 timeout; no entry of the kept record was needed. The twelve arithmetic shards were not dispatched; the three new files' sites are the 50 above.

**Follow-up, 2026-12-25: the review of pull request 85, and F9's terminal test.** The reviewer's finding: 3.5.3 says `J`'s pair is terminal, F9 did not test it, and nothing in the input's type says the reducer made it; five of the toy lines F9 accepted were pairs of an ideal that are not terminal. Changed, the oracle first: the oracle's F9 refuses such a pair, with twenty new lines on which every identity holds and `n` is within its bound, so that the terminal test alone decides (the commit before `f9ea89d`); then the Rust (`f9ea89d`), which after the form and the bound tests `n ≤ F22` and `F20`, `F21` in `[−n, n)`, with the invariant "the pair is not terminal". The toy lines' refusals are 41, from 22; all four units are still reached.

- **The bound is now a cross-check** (`c76c86f`, comments and 3.5.3). With the determinant a unit times `2T`, a terminal pair is within `n² ≤ ⌊p/2⌋`. It is tested before the terminal state so that its refusal is still reached.
- **Three of this part's own unit tests were wrong and said nothing**: they used the pair `2`, `i + j` of the order, which is not terminal (`F21 = n`). They use `2`, `−i + j`. The largest-pair test of the widths likewise.
- **Mutation at `f9ea89d`**, the two files changed: `cargo mutants`, 77 mutants, 39 caught, 38 unviable, 0 missed; the arithmetic tool's sites in the three files, 51 sites, 45 caught, 6 unviable, 0 missed. The nightly job was not dispatched again; its run on `dev` after the merge is the confirmation.
- **Measured again at `f9ea89d`**, the same command: the output at each of the five sets is byte for byte the earlier one. So the tables above stand at this head, and no ideal of the 4,096 a set was refused by the terminal test: Stage 2's reducer returned a terminal pair every time.
- Twenty-two invariant names, nine of them this part's.

**Follow-up, 2026-12-25: the nightly on `dev` after part 3b.** The scheduled run at `1264af3` ([run 51792329716](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51792329716), issue 88) was red in thirteen jobs.

- **All twelve `mutants-arith` shards, and the fault is part 3b's.** Part 3b added this crate's files to the arithmetic list of `scripts/ci/arith_mutants.py` and left the job's packages in `nightly.yml` at `prism-ideal`. Each shard then ran its sites, and the step "Every listed mutant belongs to the compiled feature set" refused the ones in `prism-norm-equation` as outside the compiled sources. No shard's outcome lists were merged, so that night has no arithmetic figures for either crate. The dispatched runs on the two branches did not show it: they named `mutants-norm-equation` alone.
- **The fix is in the check and not only the line.** The job names both crates, and `mutants_scope.py --selftest`, which already reads the two workflows, requires the job's packages to be the crates of the arithmetic list and refuses the nightly with one of them removed. Run against the workflow as it was, the self-test fails with the two lists printed.
- **`fuzz (verify_level_5)` is not explained.** Its ten-minute step ended as failed after twenty minutes of job, the step that saves the corpus was skipped though it runs after a failure, the checkout's post step has no conclusion, and the job's log is gone from the store. That is the record of a runner that stopped, not of a crash the target found; with no log it cannot be told apart from one. The other six targets passed. The next scheduled run is the evidence.

**Follow-up, 2026-12-25: the rulings on this pull request, and the merge.** Rick ruled on the three questions of pull request 85 ("yes to all three") and merged it at `fe16bfb` as `474f07a`; the head did not move for the rulings, which are recorded here after the merge as R13 to R15, numbers assigned here.

1. **R13, `sha3` is a development dependency of `prism-norm-equation`**, at the workspace's pin, for the measurement example. Any other new dependency still needs a ruling.
2. **R14, the test fixture's `declassify` stays as counted row 6 of 2.1.3.**
3. **R15, the estate gate honours `repos:`**, in a pull request of its own: a rule whose `repos:` list excludes this repository is not required; if such a file is present it must still be byte-identical to shekyl-core's; a rule with no `repos:` line stays required. The gate's script is itself an estate file, canonical in shekyl-core, so the change is made there and copied here.

Changed: the specification's rulings list and 3.10's sentence on dependencies; ledger rows R13 to R15. No code.

## 2026-12-25 — The remaining call forms of the arithmetic mutation tool (C3c, ledger O51)

**Question.** The tool of C3b left out the call forms O36's closing row lists. Do the crates' own tests tell each of them from its nearest wrong form, in the ideal layer and in the integer code of stage 3?

**Changed.** `scripts/ci/arith_mutants.py` and its self-test. No workflow, runner, control or shard count changed. No non-test line of `prism-ideal`, `prism-int` or `prism-norm-equation` changed, and no `surface.txt`. The 606 names the tool gave on `dev` at `53ad771` are all in the list it gives now, in the order they had (compared name by name with the saved list); a fixture in the self-test holds that a new rule does not rename or renumber the sites of an old one. The list is 786 names.

The rules that are new, and what each writes:

| Rule | Site | Mutant |
| --- | --- | --- |
| `ring-add-sub` | `ring.add(a, b)`, `ring.sub(a, b)` | the other of the two |
| `ring-mul-add` | `ring.mul(a, b)` | `ring.add(a, b)` |
| `ring-sub-swap` | `ring.sub(a, b)` | `ring.sub(b, a)` |
| `low-checked` | `.mul(x)` on the secret type; `.mul_low(x)` | the other of the two |
| `word-mul-add` | `.mul_word(w)` | `.add(&(w).resize())` |
| `length-count` | `.bit_length()` | one more, one less |
| `index-count` | `.magnitude_bit(i)` | `i + 1`, `i - 1` |
| `truncate-resize` | `.truncate()` | `.resize()` |
| `modmul-add` | `.mul_mod(a, m)` | `.add(a)?.rem_euclid(m)` |
| `exponent-count` | `.pow_mod(e, m)` | the exponent one more, one less |
| `drop-rem`, `drop-div` | `.rem_euclid(m)`, `.div_exact(d)` | the receiver, not reduced or divided |
| `drop-swap` | `Scalar::swap(a, b, &bit);` | the statement removed |

A conversion passed as a function item in argument position, `.map(Scalar::resize)` or `.map(Scalar::truncate)`, is a site of `resize-truncate` or `truncate-resize`; `Scalar::bit_length` there is a site of `length-count`, written as a closure. `low_bits` takes `shift-count`. `is_zero` takes `pred-negate` in `prism-norm-equation` only.

**A ring call is told from an integer call by its two operands and its receiver.** A two-operand `add`, `sub` or `mul` is a ring site when the receiver is the bare name `ring` or `self`. A self-test reads every scoped file and fails if a two-operand call of those names has any other receiver; there is none today, so no call is excluded by the rule.

**Which rule mutates each public method.** `Modulus` (every method is `pub(crate)`): `add` and `sub`, `ring-add-sub`, and `sub` also `ring-sub-swap`; `mul`, `ring-mul-add`; `new`, `encode`, `centered` and `residue` have no rule at the call, and their bodies are in scope. `SecretInt`: `add`, `sub`: `add-sub`. `mul`: `mul-add`, `low-checked`. `mul_low`: `low-checked`. `mul_word`: `word-mul-add`. `neg`, `abs`: `drop-neg`. `shl`, `shr`: `shift-dir`, `shift-count`. `shl_secret`, `shr_secret`: `shift-dir`; the count is a secret word and has no rule. `select`: `select-swap`. `swap`: `drop-swap`. `ct_eq`: `cmp-negate`. `ct_lt`: `cmp-negate`, `cmp-swap`, `cmp-boundary`. `mark_if`: `drop-mark`. `bit_length`: `length-count`. `is_negative`, `is_odd`: `pred-negate`. `low_bits_zero`: `pred-negate`, `shift-count`. `magnitude_bit`: `index-count`. `resize`, `truncate`: `resize-truncate`, `truncate-resize`. `div_word`: no rule. It is called once, in the reducer's quotient estimate, where the divisor and the dividend are already sites of other rules; no nearest wrong form of a division by a word type-checks without choosing another operation by hand. `declassify`, `export_le_bytes`: no rule; they are the exits `check_secret_exits.py` counts. `zero`, `one`, `from_u64`, `from_i64`, `from_public`, `from_le_bytes`: no rule; a constructor has no nearest form. `SecretBit`: `and`: `and-or`, `drop-conjunct`. `or`: `and-or`. `not`: `drop-not`. `declassify`: an exit, no rule.

Public `Int` in `prism-norm-equation`: `add`, `sub`: `add-sub`. `mul`: `mul-add`. `neg`: `drop-neg`. `shl`, `shr`: `shift-dir`, `shift-count`. `mul_mod`: `modmul-add`. `pow_mod`: `exponent-count`. `rem_euclid`: `drop-rem`. `div_exact`: `drop-div`. `low_bits`: `shift-count`. `bit_length`: `length-count`. `is_odd`, `is_zero`: `pred-negate`. Outside the brief's list and without a rule at the call: `div_round` (three calls), `jacobi` (two), `div_rem_trunc`, `sqrt_exact`, `trailing_zeros` and `to_le_bytes` (one each); in the ideal layer `sqrt_floor` (three), `to_le_bytes` (two) and `trailing_zeros` (one).

**Ran.** [Twelve shards dispatched on this branch](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51855087460) at `63cf594`, on the Foundation's runners. 786 sites: 740 caught, 31 missed, 15 unviable, no timeout. Against the kept record: 31 missed explained and none not; no entry that matches no mutant. The first control (`.skip(1)`) was caught and the second (`.skip(0)`) was missed, as each must be. The run took 90 minutes from dispatch to summary. The slowest shard was shard 1 at 1,598 s of mutants, 1,647 s for the job, against a step limit of 80 minutes; the others took 1,439 to 1,569 s. With 606 sites the shards took 942 to 1,055 s. The count of shards stays twelve.

| Rule | `prism-ideal` | caught | missed | unviable | `prism-norm-equation` | caught |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| add-sub | 56 | 56 | 0 | 0 | 37 | 37 |
| and-or | 35 | 33 | 2 | 0 | | |
| cmp-boundary | 18 | 17 | 1 | 0 | | |
| cmp-negate | 34 | 34 | 0 | 0 | | |
| cmp-swap | 18 | 18 | 0 | 0 | | |
| drop-conjunct | 70 | 66 | 4 | 0 | | |
| drop-div | | | | | 1 | 1 |
| drop-mark | 2 | 2 | 0 | 0 | | |
| drop-neg | 11 | 11 | 0 | 0 | 10 | 10 |
| drop-not | 13 | 13 | 0 | 0 | | |
| drop-rem | 2 | 2 | 0 | 0 | 7 | 7 |
| drop-swap | 2 | 2 | 0 | 0 | | |
| exponent-count | | | | | 14 | 14 |
| index-count | 2 | 2 | 0 | 0 | | |
| length-count | 26 | 13 | 1 | 12 | 10 | 10 |
| low-checked | 42 | 30 | 11 | 1 | | |
| modmul-add | | | | | 10 | 10 |
| mul-add | 37 | 37 | 0 | 0 | 36 | 36 |
| pred-negate | 27 | 27 | 0 | 0 | 19 | 19 |
| resize-truncate | 31 | 19 | 12 | 0 | | |
| ring-add-sub | 12 | 12 | 0 | 0 | | |
| ring-mul-add | 18 | 18 | 0 | 0 | | |
| ring-sub-swap | 5 | 5 | 0 | 0 | | |
| select-swap | 15 | 15 | 0 | 0 | | |
| shift-count | 74 | 74 | 0 | 0 | 34 | 34 |
| shift-dir | 35 | 33 | 0 | 2 | 14 | 14 |
| truncate-resize | 2 | 2 | 0 | 0 | | |
| word-mul-add | 7 | 7 | 0 | 0 | | |
| All | 594 | 548 | 31 | 15 | 192 | 192 |

No site of `prism-norm-equation` was missed, unviable or timed out. Of the 786, 180 names are new: 123 in `prism-ideal` (98 caught, 12 missed, 13 unviable) and 57 in `prism-norm-equation`, all caught.

**The survivors, and what was done with each.** The first trial of the new sites, on the development machine, left 19 alive. Seven were given a test:

- `a_product_that_does_not_fit_marks_its_check` in `prism-ideal/src/admission.rs`, five of `low-checked`: the two squares of the determinant's parts, and `p·cap²`, `cap²` and `c²` of the guard. Each product is driven past the width in turn, and the check it belongs to must be marked and refuse.
- `a_prime_that_fills_the_width_is_reduced_before_it_is_added` in `prism-norm-equation/src/sample.rs`, two of `drop-rem`: a prime that fills its one limb, so that a residue left unreduced overflows the sum.

Twelve are entries of `MUTANTS.toml`, each with the argument line by line. Eleven are `low-checked` on a product whose two factors are bounded by the widths table so that the product fits, where the low limbs and the checked product are the same integer: the square of the norm in admission; `norm·q` in the intersection; the two products of the ring's reduction; `q²` and `q²·p` in the reducer's bounds, which `starting_bounds_match_the_integer_formulas` holds to the integers; the two squares of the determinant; the two squares of the starting form; and the square in `from_intersection`. One is `length-count`, the length of the exponent one more: the loop reads one more bit, which is zero. No structural removal was made.

**Unviable, 15.** Twelve are by construction: in the ideal layer a length is taken of public and of secret integers and the text does not say which, so `length-count` writes both forms at each site and the form of the other type does not build. Six method sites give 24 names, of which the 12 of the other type do not build, and the function item gives two more. One `low-checked` is a product of public integers, which have no `mul_low`. Two `shift-dir` are from C3b and unchanged.

**Catches that are only a check in the code.** The second local pass at `63cf594` kept the whole test log of each new or changed site, 214 sites, and the failing assertions of each of the 189 caught were read. That pass stops at the first test binary that fails; the sites below were run again through every binary.

In `prism-norm-equation` six were caught only by an identity the code itself checks (`Error::Invariant`), in every binary. Two are the shifts inside `require_reduced` and `require_close` and one is the helper `magnitude` both call: these are the checks themselves. Three were in `tonelli_shanks`, caught only by `sqrt_mod`'s check that the root squares to the operand, the oracle's vectors included; `the_branch_for_one_modulo_eight_returns_a_root_of_its_operand` (`f5058fa`) now reads the branch by itself, and each of the three fails it, applied by hand. A seventh, `x.neg()` in `reduce_lattice_within`, is caught by that check in the unit tests and by value in the oracle's vectors.

In `prism-ideal` no error names an identity, and a function's own check shows as a refusal. Four were caught only because the function returned `None` where a test expected a value, and by no compared value: the two public forms of `length-count` on `degree` in `intersection`, and the two `drop-rem` in `Modulus::new`. In each the function's check stops the wrong value before a test can read it. The other 94 fail an assertion on a value, a mark or a boundary a test states.

**F8's files.** The pull request for F8 adds `candidate.rs` to the tool's list. With this tool its inventory goes from 65 to 73 sites, and `equivalent.rs` from 38 to 42. Trialled against that branch's tree at `aea4844`: the 32 new or changed sites of the two files are all caught. Whichever of the two pull requests merges second reruns the job at the merged head.

**Departures from the brief, and why.**

- `length-count` in the ideal layer writes both the secret and the public form at every site, which makes 12 names that never build. The alternative is a list of which receiver is of which type, kept by hand.
- In `prism-norm-equation` the replacement text of three existing rules changed, under the same names: `shift-dir` moves the `?` with the direction (`shl` returns a `Result`, `shr` does not), `drop-neg` leaves `.clone()`, and `pred-negate` wraps the complement in brackets. Before, some of these did not build. The three rules have 43 sites there, 34 with an earlier name and the nine new ones of `is_zero`, and all are caught.
- `drop-swap` and `pred-negate` on public `is_zero` are not in the brief. `swap` is a public method of the secret type with no rule, and `is_zero` stands beside `is_odd`.
- `Scalar::bit_length` as a function item is mutated through a closure, because a count cannot be added to a path.
- One assertion of the existing self-test changed, from two names to four: a secret product is now a site of two rules.
- The dispatch is at `63cf594`, not at the head. The commits after it change the test modules of `square_root.rs` and `admission.rs` and documents only, and the list of sites at the head is the list the twelve shards ran, name for name. **Ruled by Rick, 2026-12-25:** the run at `63cf594` is accepted without a second dispatch; a miss in the nightly on `dev` is fixed in the next pull request.
- The admission test first read its two marks with `declassify`, which the secret-exit count and the taint check refuse in that file (hosted CI was red on it at `7ae2faa`). It reads them through the crate's test fixture `fixture_bit` now; the five mutants it was written for still fail it, applied by the tool one at a time.

**Gates.** `test_arith_mutants.py` (six tests: golden text for each new rule and form, the non-sites, the 606 names, the receivers), `mutants_scope.py --selftest`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, the tests of the two crates, the commit-trailer check: pass.

**Who.** The reviewer wrote the brief of 2026-12-25 (the rules, the constraints and the wargame). The coding agent (Claude Code) wrote the rules, the tests and the entries.

## 2026-12-25 — Stage 3 part 3c, second pull request: the equivalent ideal of small prime norm (F8)

**Built.** In `prism-norm-equation`: F8, `equivalent::small_prime_equivalent`, with the type `Equivalent` and the refusal kinds `Refusal`; its code is the private module `candidate`. The exit X1 is row 8 of 2.1.3 (`candidate.rs::enter`), counted by `check_secret_exits.py`: 8 sites, 8 rows. The caps `box` (65,536) and `gauss` (32) are errors of their own. F8 applies the statement of 2.4.2 through the function F9 uses and not through F9's terminal test, as the ruling of 2026-12-25 asks: its pair `(Û, W)` is not reduced. Not built: F10, any curve, any constant-time work, a caller's retry.

**Stage 2 is not changed.** No line of `prism-ideal` or `prism-int` is in the pull request, test lines included, so the taint check and the assembly scan were not re-run.

**The oracle before the Rust.** `scripts/stage3c_oracle.py`, with `--check` in CI (it now takes about 75 seconds), writes 3,380 lines. Oracle commits `be5b253` (the completion), `fcd7a02` (one candidate, held to the product of lattices), `7d01ce2` (F8 at the five sets) and `151171a` (the edge of the guard) precede the Rust's `7016c65`; `9a2ca03` (the largest candidate) precedes its test in `a3a0ee9`, and the turned pairs' lines precede theirs.

**Disagreements between the oracle and the Rust: none.** The completion (37 lines, and every pair of a box of radius 4, 6,561 pairs, against a search for a divisor), the candidates (1,008 toy lines: 634 even, 90 above the bound, 151 composite, 2 not coprime, 131 offered), F8 on nine ideals at each set and the refused class at each set agreed on the first run. One thing the oracle found before any Rust: its first "short class", made to be refused, never returned, which is how the next finding was met.

**Found: admission's guard is a property of the class (Derived; Checked at toy size).** 3.5.2 has the argument. Admission refuses every candidate of a class or none; a class is refused when its least norm is below `√p/1024`; a call on such a class counts 4 to 16 refusals by admission in 2,048 candidates at the five sets and exhausts the box whatever the cap. A call that returns has counted none. The oracle's `check_candidates` holds the reduced form of each of 2,028 offered toy candidates to the input's `F00` and `F22`.

**Postconditions.** P-a to P-d on every output the tests see. P-b and P-d are recomputed by the oracle in unbounded integers at toy size (16,104 candidates, 2,028 offered: the lattice `I·β̄/T` as a product of lattices against the generic form of the root) and again on each of the 45 ideals at set size. The Rust's test recomputes P-a and P-b from the returned coefficients and holds the rest to the oracle's line, and uses the recorded stream to its last byte.

**Every refusal and cap is reached.** Even, above the bound, composite and not coprime by the toy candidates; admission by the refused class at each set, through the private search at a cap of 2,048; `box` through the public function on a stream of the constant byte 64, which draws exactly `4·65,536` bytes; `gauss` at one step fewer than each of the oracle's pairs needs, the most being within the 14 of 3.2. Six invariants of F8's own, each by a test that names it (28 names in all). `Above the bound` is reached only at toy size with a bound that bites: in a class inside the guard `N' ≤ 2²³·√p` (3.2), so at a set it cannot be met.

**Ran: widths.** `python3 -B -S scripts/ideal_widths.py` recomputes F8's three rows of 3.7 from the box's radius, which it reads from `candidate.rs`, and the completion's bound of 128, now derived in 3.7; no cell changed. `the_largest_candidate_crosses_and_a_width_too_small_is_an_overflow` gives one candidate, at each set, the prime `2^L − 1`, an ideal whose norm has the length of `D` and coefficients at the corner of the box: it crosses at the general width with the oracle's values, and at a width that holds the inputs and not the element's norm it is the integer layer's overflow. With a figure of the test changed the script fails.

**Measured** (`cargo run --release -p prism-norm-equation --example measure_3c -- <set> 0 0 512`, on the development machine; the binary built at `06197c5` and again at `5921d45`, the output byte for byte the same at each of the five sets; and a third time at `9e0d699`, after the crate gained a unit test and the oracle's file its turned lines, the same again; the stream SHAKE256 of a fixed label). The example calls the public surface only. 512 keys a set: each is an ideal of norm `D` sampled by F7, reduced by Stage 2 and given to F8. **At `p324` and `p664` these figures are the only evidence: there is no reference build and nothing to compare with.**

F8:

| Set | Keys | Candidates | Mean per key | Most for a key | Even | Composite | Above `2^B` | Not coprime | Admission | Reached `box` | Bits of `N'`: least, most common, most | `B` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `p248` | 512 | 76,328 | 149 | 832 | 47,756 | 28,060 | 0 | 0 | 0 | 0 | 133, 137, 140 | 158 |
| `p324` | 512 | 98,962 | 193 | 1,263 | 61,695 | 36,755 | 0 | 0 | 0 | 0 | 170, 175, 178 | 195 |
| `p376` | 512 | 116,875 | 228 | 1,702 | 73,132 | 43,231 | 0 | 0 | 0 | 0 | 199, 203, 207 | 224 |
| `p500` | 512 | 143,801 | 281 | 1,831 | 89,899 | 53,390 | 0 | 0 | 0 | 0 | 258, 265, 267 | 285 |
| `p664` | 512 | 203,460 | 397 | 2,670 | 127,102 | 75,846 | 0 | 0 | 0 | 0 | 341, 346, 350 | 367 |

What it says of the estimate 3.2 made before any measurement:

| Set | Even | Odd candidates that are prime | The same for odd integers of that size, `2/ln N'` | Ratio | Odd primes accepted (`σ`) | Accepted per candidate | 3.2's estimate, `1/(B·ln 2)` | Candidates for `2⁻⁶⁴` | log2 of the chance that 65,536 all fail |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | 0.6257 | 1.79% | 2.11% | 0.85 | 512 of 512 | 0.00671 | 0.00913 | 6,613 | −634 |
| `p324` | 0.6234 | 1.37% | 1.65% | 0.83 | 512 of 512 | 0.00517 | 0.00740 | 8,574 | −489 |
| `p376` | 0.6257 | 1.17% | 1.42% | 0.82 | 512 of 512 | 0.00438 | 0.00644 | 10,126 | −414 |
| `p500` | 0.6252 | 0.95% | 1.09% | 0.87 | 512 of 512 | 0.00356 | 0.00506 | 12,459 | −337 |
| `p664` | 0.6247 | 0.67% | 0.83% | 0.80 | 512 of 512 | 0.00252 | 0.00393 | 17,628 | −238 |

- **Both of 3.2's assumptions were wrong, in the direction that costs candidates, and the cap holds anyway.** Five candidates in eight are even, not one in two: derived now, from `4·F00·F22 − F20² − F21² = p`. And the form's odd values are prime four fifths as often as integers of their size. A candidate is accepted about 0.7 times as often as 3.2 estimated.
- **`σ` is 1**, where 3.2 needed 0.075 to 0.173: no odd prime candidate was refused, for the bound, for coprimality or by admission. 3.2 now derives why for each.
- **The cap `box` stays at 65,536** (O-3.4, for `box` and R2's 64). It is at least 3.7 times what `2⁻⁶⁴` needs at the measured rate. The last column takes the pooled rate as each class's; the most candidates for one key are what a geometric count of the set's mean gives as the largest of 512.
- **That is for a class admission takes.** A refused class exhausts the box at any cap, and the question that leaves is below.

The least norm of each key's class, which is F9 run on F8's input (bits: count):

| Set | Least, most common, most | Keys by bit length |
| --- | --- | --- |
| `p248` | 120, 124, 125 | 120: 1, 121: 3, 122: 15, 123: 68, 124: 260, 125: 165 |
| `p324` | 158, 162, 163 | 158: 1, 159: 3, 160: 14, 161: 110, 162: 374, 163: 10 |
| `p376` | 185, 190, 191 | 185: 1, 187: 9, 188: 19, 189: 80, 190: 297, 191: 106 |
| `p500` | 248, 252, 252 | 248: 2, 249: 11, 250: 53, 251: 189, 252: 257 |
| `p664` | 329, 333, 334 | 329: 2, 330: 5, 331: 19, 332: 78, 333: 291, 334: 117 |

The share of keys with `n < 2^k` is `c·4^k/p` with `c` between 2.9 and 3.5 at every `k` with 87 keys or more below it. The guard refuses below `√p/1024`, five to seven bits under the least `n` seen, where that law gives about `3.3·2⁻²⁰`.

**Measured: the tail, where it can be counted** (`cd scripts && python3 -B class_tail.py 500000 <label>` for the labels 1 to 8, the counts added; standard library and the oracle; about ten minutes a label). At the prime `2⁶⁰ + 91`, of 61 bits, and a prime norm of 128 bits, 4,000,000 ideals drawn by the sampler's rule and reduced by the oracle's exact step:

| `n` below `√p/2^k`, `k` | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Ideals | 3,275,114 | 819,425 | 204,805 | 51,215 | 12,960 | 3,343 | 813 | 202 | 53 | 11 |
| `c` | 3.28 | 3.28 | 3.28 | 3.28 | 3.32 | 3.42 | 3.33 | 3.31 | 3.47 | 2.88 |

The guard, tested on each ideal's form, refuses 11 of them, the count of the last column. So the law holds down to the guard at that size, and the mass of the refused classes is about `3·10⁻⁶`: one call of key generation in about 320,000. This is one small prime and not a set; the sets' own tails are not counted.

F9 on a key's signing intersections, which is the measurement 3.10 asks: each of the 512 keys with 8 challenge ideals, sampled by F7 at the oracle's three challenge degrees, the intersection taken in the guarded class and reduced by Stage 2.

| Set | Intersections | Refused by the constructor | Refused by F9 | `n` even | Bits of `⌊√(p/2)⌋` | Bits of `n`: least, most common, most | `n` at the bound's length |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `p248` | 4,096 | 0 | 0 | 2,048 | 125 | 118, 124, 125 | 1,393 |
| `p324` | 4,096 | 0 | 0 | 2,046 | 163 | 157, 162, 163 | 110 |
| `p376` | 4,096 | 0 | 0 | 2,064 | 191 | 185, 190, 191 | 764 |
| `p500` | 4,096 | 0 | 0 | 2,063 | 252 | 245, 252, 252 | 2,103 |
| `p664` | 4,096 | 0 | 0 | 2,025 | 334 | 328, 333, 334 | 956 |

Half are even, as on the ideals of norm `D` of the first pull request, and the lengths are the same. 3.5.1 quoted two in five from the rows of 2.4.2 and now gives both.

**Ran: mutation.** `cargo mutants -p prism-norm-equation --test-package prism-norm-equation --no-shuffle -f` on `candidate.rs`, `equivalent.rs` and `error.rs` (cargo-mutants 27.1.0, the development machine) at `a3a0ee9`: 195 mutants, 72 caught, 121 unviable, 2 missed. Both are fixed in `5921d45` by a test or a structural change, with no entry in `MUTANTS.toml`: `&&` for `||` in the test of the completion's determinant, an invariant no test reached, which is now a function a test gives five wrong completions; and the tally's hand-written `drop` removed, which is now two fields of `Zeroizing` and no `drop`. `candidate.rs` again at `5921d45`: 99 mutants, 32 caught, 67 unviable, 0 missed. The arithmetic tool's sites in `candidate.rs` and `equivalent.rs`, by the scratch driver of the first pull request that calls the tool's own `inventory` and `trial`, at `a3a0ee9`: 103 sites, 89 caught, 12 unviable, 2 missed. The two are the sum and the difference in the root `conj(ε)·g`: every pair the tests gave F8 was the reducer's or the order's, whose unit is 1, so half of each expression was zero. The oracle now writes 792 lines `turned`, the candidates of every sixty-fourth toy ideal on the pair `(Jᵏ·U, V)` for `k` = 1, 2, 3, each offer held to the product of lattices, and across them the unit is each of the four; the Rust's test of them fails with either sign exchanged (applied by hand, both). The oracle's file is 3,380 lines. The tool's sites in `candidate.rs` again at `9e0d699`: 65 sites, 59 caught, 6 unviable, 0 missed. The nightly's `mutants-norm-equation` job was dispatched on this branch at `5d1ae88` (https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51845824856); the commits after it are a test, the oracle's lines and documents. The twelve arithmetic shards were not dispatched and have not run this crate's sites on a hosted runner: the scheduled run on `dev` is that evidence.

**Gates.** `check_norm_equation_surface.py`: 119 lines, and its self-test; `Equivalent` and the tally are marked secret, with no `Debug`, `Display` or comparison, and two `compile_fail` doctests hold that. `no_error_formats_an_integer` covers the two new caps. `check_secret_exits.py`, the signer label, copyright, `test_arith_mutants.py`, `mutants_scope.py --selftest`, the commit-trailer check, `cargo fmt` and `cargo clippy --all-targets -- -D warnings`: pass.

**Departures from the section and the brief, and why.**

- F8's code is a private module `candidate`, re-exported from `equivalent`, where R10 names the module `equivalent` for F8 and F9: the two together are 1,600 lines, and the arithmetic list names files.
- `Above the bound` and `not coprime` are reached at toy size only, and admission's refusal through the private search with a small cap: the first cannot happen at a set, the second needs a principal ideal, and the third at the public cap is 65,536 candidates.
- The estimate of 3.2 is replaced by the measurement and two derivations, not kept beside them.
- `scripts/class_tail.py` is a measurement the brief did not ask for. It is not in CI.
- The tally of refusals is returned with the key and wiped with it. The brief asks that exhaustions are counted and never retried silently: F8 retries nothing, and a call that fails returns the error alone.

**Open, put to Rick.** What F8 or key generation does with a class admission refuses. As built such a call draws 65,536 candidates and ends in `Exhausted(box)`, about once in 320,000 calls, which is not below the `2⁻⁶⁴` the brief sets and which no cap changes. Ledger O45 has the finding; O-3.4 is closed for `box` and R2's 64 and open for this.

**Not run here.** The big-endian job (it leaves this crate out); `cargo deny` locally (CI runs it); anything of F10.

**Who.** Rick ruled (2026-12-25: F8 does not go through F9's terminal test) and briefed (2026-12-24). The coding agent (Claude Code, `claude-fable-5-2`) wrote the oracle, the code, the checks and this entry. Not reviewed.

**Follow-up, 2026-12-25: the ruling on the refused class (R16), and what was built for it.** Rick ruled on the question above: not stop at the first refusal, but test the guard up front. Before any draw F8 tests `F22² ≤ 65,536·p` on the input's form, the constant from one place; a class that fails returns an error variant of its own with no byte drawn; after the test a refusal by admission is an `Invariant` with its own name and the call ends, and the count of refusals by admission goes. Stage 5 owes the answer: a new ideal of norm `D`, under a cap its section sets.

- *The constant.* A11 in `admission.rs` is `p·(N'·2^(DENOMINATOR_SQUARE_BITS + GUARD_BITS))² ≥ N4(V)²` and `N4(V) = 2^DENOMINATOR_SQUARE_BITS·N'·F22`, so the test is `F22² ≤ 2^(2·GUARD_BITS)·p`: 65,536 with `GUARD_BITS = 8`, as ruled. `candidate.rs` reads `prism_ideal::geometry::GUARD_BITS`, which is where admission reads it; `ideal_widths.py` holds that line and the constant's value to the specification's `2¹⁶`.
- *Oracle first.* `552e1c1`, the oracle and its file (3,399 lines); the Rust is `96863ad`; the specification and ledger are `f17ae4d`, which changes comments in the Rust and no code.
- *Built.* `Error::RefusedClass`; the invariant `small_prime_equivalent: admission refused a candidate of a class inside the guard`; `Refusal` has four kinds. Surface: `Refusal::Admission` out, `Error::RefusedClass` in; 119 lines. No line of `prism-ideal` or `prism-int` changed.
- *Tests (Ran).* At each set the ideal of a class just outside the guard returns `RefusedClass` from a source holding 64 bytes, none taken. The test takes the largest `F22` within its bound and refuses the next at each set (ten lines), and takes equality at 9 and 25 given in the prime's place (no prime gives equality, `2¹⁶·p` being no square). The invariant is reached by name at each set: the refused ideal with its second diagonal replaced by 1, and the bytes of the candidate `(1, 0, 0, 0)`, which does not read that entry and whose `N'` is the class's least norm, a prime; admission refuses it, after four bytes. The oracle still walks 2,048 candidates of each refused ideal and asserts admission refuses every one offered. The cap `box` is reached, as before, through the public function on a constant stream. The crate's tests: 68 pass.
- *Measured again* (the binary built at `96863ad`; `measure_3c <set> 0 0 512`): at each of the five sets the output is the earlier one byte for byte but for the line of refusals by admission, which is gone, and a new line, classes refused before a draw: 0 of 512 at every set. Exhausted: 0.
- *Mutation again* (at `96863ad`). `cargo mutants` on `candidate.rs` and `error.rs`: 114 mutants, 45 caught, 69 unviable, 0 missed, 0 timeout. The arithmetic tool's sites in `candidate.rs`: 69 sites, 62 caught, 7 unviable (a shift or a negation whose other form does not type-check on the public integer), 0 missed. The nightly's `mutants-norm-equation` job, dispatched on this branch at `f17ae4d`: https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/51871293037, did not complete; see the hosted job below.
- *The earlier hosted run*, at `5d1ae88` (run 51845824856), completed with 455 mutants, 222 caught, 233 unviable, 0 missed, 0 timeout, and needed no entry of the kept record.
- *Gates.* `stage3c_oracle.py --check`, `ideal_widths.py`, the three surface checks, `check_secret_exits.py` (8 call sites, 8 rows), `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`, the commit-trailer check: pass.
- *The hosted job, and its shards.* Run 51871293037 at `f17ae4d` failed on time and on nothing else: each of its two shards reached the 80 minutes its step has, with 224 and 229 mutants done of the crate's 460, none missed and none timed out. The run before the ruling (51845824856) had passed with its shards at 78 and 80 minutes of job time, which the entry above did not notice; the three tests of the ruling took it over. A gate runner's unmutated test pass is 66 seconds and a mutant some 20. The limit stands for a shard that is stuck, so it is not raised: the job is dealt into four, each some 40 minutes (`mutants_report.py`, its self-test, and the row of `docs/PRISM_CI_DESIGN.md`). The whole is the same runner time but for two more builds and unmutated passes.

The paragraphs above this follow-up are the record of the pull request before the ruling: where they say a refused class exhausts the box, or that admission's refusal is counted, the code no longer does.

**Follow-up, 2026-12-26: the hosted job at four shards, and F8's test of its input.**

- *The hosted job again (Ran).* Run 51880648414 at `d4150e7`, four shards: 461 mutants, 228 caught, 233 unviable, 0 missed, 0 timeout; no entry of the kept record used, none stale. The shards took 39 to 42 minutes of job time against the 80 minutes the step has.
- *What the review asked (2026-12-25, of `d4150e7`).* F8 did not test its input. F9 computes the form again from the pair and tests the terminal state; F8 took the same input and tested neither, and read `F22` from the form for the test of the class. Since R16 that test has a normal-looking outcome, `RefusedClass`, so a pair that is not reduced or a form that is not the pair's was refused or taken on a number that is not the class's, with no error. The test of the earlier follow-up showed it: a form with its second diagonal replaced by 1 reached admission. Not a wrong key (admission is the authority on what is taken); the same gap as F9's, in the function that makes the key.
- *Built.* Oracle first, `ba669a2`: `held_input` before the test of the class, and F9 and F8 share `pair_form` and `terminal_form`. Rust, `029c1bc`: F9's test of its input is two functions, `pair_form` and `is_terminal`, which F8 calls with six invariant names of its own (`invariant::ALL` is 35) and without F9's bound. The pair of a candidate is not reduced and is not tested for the terminal state, as ruled. No public item changes (`surface.txt` is as it was, 119 lines); no line of `prism-ideal` or `prism-int` changes; no new exit (8 call sites, 8 rows).
- *The test that reached admission's invariant had to change.* Its input was forged, and the new test refuses it. The invariant is now reached by an input every test of F8 takes: the terminal pair and form of an ideal of norm `D` for another prime (the largest below the set's that is 3 modulo 4), given with that prime, where admission holds the set's. The first candidate offered is no ideal for the set's prime. The oracle's admission tests that the offered root is one for its prime, and the Rust takes the oracle's count of bytes exactly at each set (787, 1,287, 585, 4,196 and 4,649).
- *Tests (Ran).* At toy size, each identity of the input and each comparison of the terminal state alone, by its name, on the cases of F9's own tests; the two exchanged pairs F9 refuses by its bound are refused here as not terminal. At each set, with a source of 64 bytes and none taken: that refused ideal's pair with `V` moved by `U`, true and not terminal and outside the guard, is `not terminal` and not `RefusedClass`; its terminal pair with a second diagonal of 1 is `the form is not the input pair's`. The crate: 53 unit tests, 5 integration binaries, 9 doc tests, all pass. The file of vectors is 3,409 lines.
- *Mutation (Ran, the development machine, at `029c1bc`).* `cargo mutants` on `candidate.rs`, `equivalent.rs` and `error.rs`: 209 mutants, 80 caught, 129 unviable, 0 missed, 0 timeout. The arithmetic tool with the rules of C3c, which this branch now has from `dev`, on `candidate.rs` and `equivalent.rs`: 119 sites, 119 caught.
- *Measured again* (`measure_3c <set> 0 0 512`, built at `029c1bc`): the output at each of the five sets is the output of the earlier follow-up byte for byte. Exhausted 0, classes refused 0.
- *Gates.* `stage3c_oracle.py --check`, `ideal_widths.py`, the surface check and its self-test, `check_secret_exits.py`, the label check, `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`: pass.
- *The hosted job at `53edf37` (Ran).* Run 51901210195, four shards: 466 mutants, 229 caught, 237 unviable, 0 missed, 0 timeout; no entry of the kept record used, none stale. The `cargo mutants` step of shards 0 to 3 took 40 min 41 s, 41 min 16 s, 41 min 47 s and 41 min 50 s against the 80 minutes it has. The pull request's checks at that head: 16 of 16 pass, both architectures.
- *Re-reviewed at `53edf37`* (2026-12-26): the test of the input is as asked.
- *Ruled by Rick, 2026-12-26, on the prime.* F8 takes its prime apart from the set, and nothing ties the two; a caller's wrong prime ends in the invariant of step 5. F8's signature stays as it is. For Stage 5's specification: no entry point of key generation or of signing takes a prime or bounds from the caller; both are read from the set. F10 in part 3d takes its prime as F8 does. The ruling is recorded in the specification and the ledger with part 3d, since this pull request takes no change after its review but this entry.

### 2026-12-30 — Stage 3d rulings and a width question before implementation

**Question.** Which measurements belong in 3d, and do the specified widths cover every pass its counters include?

**Expected.** The row for `m` in 3.7 should accommodate every signed value counted at step 2, including a pass that drops its generator.

**Ruled by Rick.** R17 records the December 26 prime ruling above. R18 assigns O4 and O-3.3 to the independent isogeny review before any release. The 3d measurements are pooled within each set, input kind and exponent. The planned F10 module is `equation`. The reference file `normeq.c` implements the sampler.

**Read, 2026-12-30.** The upstream issue was open with zero comments. The blob for `src/quaternion/ref/generic/qlapoti.c` was `2441b0293680573b57b7e1ca26caeb7ca53dbaee` on upstream `main` and at pin `87fad7d`. [Upstream issue 1](https://github.com/mariascrs/PRISM_v2/issues/1)

**Derived from 3.6 at `dec7b86`.** At `p248`, take `t = e`, `n = 1`, the first multiplier and Gaussian coefficient `b = 2`. The final Gaussian component of the generator in numerator coordinates is `2ε`, with `|ε| = 1`. Hence its reduced norm is at least `p`, so `m ≤ 2^248 − 2p`. Step 2 drops this generator. Its pass still counts under the brief.

**Ran.** With `p = 5·2^248 − 1` from the parameter table, `python3 -c 'print((2*(5*2**248-1)-2**248).bit_length())'` prints `252`. Section 3.7 gives the row containing `m` 249 bits at this set.

**Open.** Rick's ruling on the width of signed `m` for dropped passes. This lower bound exhibits the conflict. The five-set upper bound remains to be established.

**Who.** Rick supplied the rulings and brief. Codex checked the pin, compared the two specification sections and recorded the finding. Independent review is pending.

**Follow-up ruled by Rick, 2026-12-30 (R19).** Step 2 drops first. A pass that reaches the target calculation can count toward the nonpositive tally, and a drop counts only toward its own tally. Each consumes one pass. This resolves the width question above.

**Derived and checked.** The bound on the second Gaussian component follows from the strict kept-pass inequality. Section 3.7 bounds the first component using the coefficient and multiplier caps. Against the parameter files at `c0f60ff`, `python3 -B scripts/ideal_widths.py` with the R19 check prints `F10 kept-target magnitude bits: 249 325 377 501 665`. These bounds cover the full closed interval of exponents from 4 to each set's `e`. Codex recorded Rick's ruling, derived the bound and ran the check.

**The first 3d oracle (Ran).** From the specification at `1ad257a`, Codex wrote `scripts/stage3d_oracle.py` before the Rust. It calls the existing number and ideal oracles. Run `python3 -B scripts/stage3d_oracle.py --check` to regenerate 20 published fixtures in memory and compare the complete streams, results and counters with `equation.tsv`. Each set uses the first public F8 result of 3c and its intersection with a public challenge ideal. Both are exercised at `e` and `e − 2`. Every returned witness passes E1–E6 using its input pair and output alone. Six toy negative controls reach E1–E6 by name. The step-7 enumeration gives 32 integral classes, 8 native and 7 accepted by the pinned table. Their sole difference is `(2, 2, 0, 3)`. Step 2 is tested for drops before evaluating the norm and for positive, zero and negative kept targets. Comparison with Rust and the reference witnesses is pending.

### 2026-12-31 — Corrections to the 3d measurements

**Read.** Rick clarified that the count of nonpositive targets includes only passes kept at step 2 (R19). A step-2 drop counts toward the drop and the pass budget. It never enters the nonpositive-target count.

**Read.** The December 25 entry already reports F9 on 512 keys with eight challenge ideals per key, 4,096 intersections at each of the five sets. All five rows report zero refusals at construction and at F9. Section 3.10 links to that table as the evidence for PR 2. [F9 measurement at `9e0d699`](https://github.com/Shekyl-Foundation/shekyl-prism/blob/9e0d699/docs/lab/NOTEBOOK.md#L2107-L2115)

**Who.** Rick supplied the corrections. Codex checked the table with `git show 9e0d699:docs/lab/NOTEBOOK.md`.

## 2026-12-31 — Stage 3 part 3d, first pull request: the norm equation (F10)

**Built.** In `prism-norm-equation`: F10, `equation::norm_equation`, with the output type `Solution` and the events of its tally, `Event`. It takes what F9 takes, then the exponent and the source. The thirteen integers leave Stage 2's type through F9's exit, X2, which stays one site (`check_secret_exits.py`: 8 sites, 8 rows; row 7 of 2.1.3 names both callers). The cap `passes` (400,000) is `Exhausted`, and a generator has 20,000 passes. Not built: the measurements of 3.10's rows for part 3d, which are this part's second pull request (R20); any curve; any constant-time work; a caller's retry.

**Who wrote what.** Pull request 97 has commits by two coding agents, each committed under Rick's name on the development machine. Codex wrote `c0f60ff` (R17, R18 and the flag on 3.7's row for `m`), `1ad257a` (R19 and that row's check in `scripts/ideal_widths.py`), `9044401` (the oracle `scripts/stage3d_oracle.py` and `equation.tsv` with 20 lines) and `aada41d` (the citation of F9's measurement), and the two entries above this one. Claude Code wrote the others: as `claude-opus-5-5`, `5d4e342`, `c0f2d32`, `03fc318`, `61fc2b3`, `372c642`, `5c0cc31` and `52ae062`; as `claude-fable-5-2`, `a6a6b09`, `8f0b294`, `0163b08`, `47916b4`, `4048b5f` and the commits after it, this entry among them. Rick ruled and briefed. The reviewer (Claude, in a chat session) wrote the briefs of 2026-12-26, 2026-12-30 and 2026-12-31. Not reviewed.

**Rulings, with their dates.** R17 (Rick, 2026-12-26): F10 takes the prime as F8 takes it. R18 (Rick, 2026-12-30): the outside review reviews the per-key discard rate and the paired run, and both stay conditions of a release until it has. R19 (Rick, 2026-12-30): step 2 drops before the target is formed, and a drop and a kept pass with `m ≤ 0` are counted apart. R20 (Rick, 2026-12-31: "We need to have our agent actually conduct all of the coding"): part 3d makes both measurements itself. The brief of 2026-12-31 asks for R20's record first; it is `a6a6b09`, after the Rust's first commits, because the ruling arrived while the Rust was being written. No code depends on it.

**Stage 2 is not changed.** `git diff origin/dev..HEAD --stat -- prism-ideal prism-int prism-prime` prints nothing: no line of the three crates is in the pull request, test lines included. In this crate, F9's file changes by three words: `leave`, `leave_each` and `from_pair` become visible to the crate, so that F10 calls F9's exit and F9's tests and has none of its own.

**The oracle before the Rust, and its two authors.** `9044401` (Codex: the algorithm, the check of E1 to E6, six named controls, step 7's residue enumeration, 20 lines) and then `c0f2d32` and `03fc318` (Claude Code: the branches by name at toy primes, step 7's four outcomes at each set, the order) precede the Rust's `61fc2b3`. `0163b08` (a rounding tie, and `n = 1` at each set's width) precedes the tests that read its lines, in `47916b4`. One oracle change shares a commit with a Rust test: the name of a refused exponent, in `8f0b294`, one word that follows 3.6 as amended. The later lines run the first author's algorithm. Of his lines, `git diff aada41d..HEAD -- scripts/stage3d_oracle.py` shows these changed and no others: `candidate` and its call take a flag, `reduce_target`, that only the control of the rounding tie passes as false; `equation`'s two caps take their defaults from named constants, and it takes a `trace` the toy lines read to say which branch a pass reached, which is not an output, and passes the flag on; the refused exponent is named `refused:count` where it was `invariant:parameters`; the loop that wrote the 20 lines became a function a stream index is given to, and the 20 lines are byte for byte what they were; the header and the closing line say what the file now holds; an import. `python3 -B scripts/stage3d_oracle.py --check` takes about 19 seconds and prints `37 F10 lines at the sets, 10 of the order and 23 at toy primes; E1–E6 checked on every witness`.

**The oracle against the Rust.** All 70 lines agree on the first comparison of each, in the witness, the tally and the count of bytes used: no disagreement between the two in a result. Where the two texts differed, with the side that was wrong:

- *The name of a refused exponent.* The oracle said `invariant:parameters`, the Rust `Count`. The oracle was wrong: 3.6 as amended by the brief's item 3 says a bad `t` is refused as F7 refuses a bad modulus, and an `Invariant` names a failed identity. Changed in the oracle (`8f0b294`).
- *The range of `t` and the count of passes.* The first oracle refused `t > e` and counted a draw and its first multiplier as one pass; 3.6 said neither. The specification was the side that was silent, and `5d4e342` states both (the brief's items 1 and 2), with 3.2 agreeing. Neither program changed.
- *The reduction of `τ`.* Both reduce `τ` modulo `n` before F6b rounds, and no line told that from not reducing: the arithmetic mutation tool removed the reduction in the Rust and every test passed. Neither side was wrong; the line `rounding_tie` now holds it (below).
- *The order at a set.* A note of mine in the oracle, and the message of `0163b08`, said the order has no solution at a set. That was wrong, in a comment and in no result; `4048b5f` corrects it and computes what is true (below).

**The reference's witnesses (Ran).** `scripts/c/equation_conventions.c` builds each ideal of the `shortest` lines of `ideal.tsv` in the reference at its three levels, 16 a level, and calls `quat_qlapoti` at the reference's own exponent, `e − 2`, with its own bounds and a stream from a fixed public seed. `scripts/check_equation_conventions.sh`, in the `c-vectors` job, fails unless what that writes is the committed `prism-norm-equation/tests/data/reference.tsv`; the file reproduced on a second run and on the hosted compiler. The crate's test `the_references_witnesses_pass_our_postconditions` forms `β_k = μ_k·small/n` and `d_k` with our arithmetic, takes the reference's `θ` as it is, and runs `check`:

| Level | Set | `t` | Witnesses | Pass E1 to E6 | `b = 0` | `b = 1` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | `p248` | 246 | 16 | 16 | 14 | 2 |
| 3 | `p376` | 374 | 16 | 16 | 13 | 3 |
| 5 | `p500` | 498 | 16 | 16 | 14 | 2 |

No convention differs: none of the 48 fails, so there is no finding to report from this check. Three controls say the check can fail. The conjugate of the reference's `θ` is refused by E5's product. `small·μ_k/n`, the product in the other order, is refused. With one digit of a `θ` changed in the file, the script exits 1 and the crate's test fails at E5. With another seed all 48 pairs `(μ₁, μ₂)` differ and `small` does not, and those 48 pass as well (run once, not committed). The reference is linked with `scripts/c/cornacchia-positive.patch`, through `scripts/c/patched_quaternion.sh`, which the S5 exporter now sources too: without the patch this export divides by zero, the fault of the entry of 2026-11-11.

**Found: the search returns nothing on the order at a set, and at `p324` that is not because the class has no solution (Derived; computed by the oracle's `check_order`).** With `n = 1` both `γ_k` have the generator's `z₂ = λ·b·ε`. If `b ≠ 0`, step 2 drops the generator, since `p > 2^(e+1)`. If `b = 0`, both are Gaussian integers, whose odd norms are 1 modulo 4, so `d₁ + d₂` is 2 modulo 4. So F10 exhausts on the order at every set and every `t`. My first note went further and said the class has no solution, on the ground that an element of `O0` of norm below `p` is a Gaussian integer. That is false: the bound is `(p + 1)/4`. At `p248`, `p376`, `p500` and `p664`, `(p + 1)/4 > 2^e`, and the class has no witness of E1 to E6. At `p324`, where `f = 3`, it has one at `t = e`: `γ₁ = 18 + i`, of norm 325, and `γ₂ = (a + b·i + j)/2` with `a² + b² = 2³²⁶ − p − 1300`, a prime. The oracle builds it at every run and its own E1 to E6 pass. It is outside the family `γ_k = α + n·(a_k + b_k·i)`, whose two members share a `z₂`. What this changes: nothing in the code; 3.6 and 3.9 say that `Exhausted` is not a statement that no solution exists. **How often `n = 1` occurs:** a drawn class is principal with probability about `14/p` (3.2's law at `X = 2`), below `2⁻²⁴⁶` at every set, so never on what F8 or an intersection gives. The steps that are empty when `n = 1` are run at each set's width by the five `gaussian` lines, and to an accepted witness at a toy prime by the line `n1_accept`.

**Found: the reduction of `τ` matters at a tie.** Any representative of `τ` gives a point of the same coset. F6b rounds a tie toward zero, so the unreduced product, which has the sign of `m`, can round another way. The toy line `rounding_tie` (`p = 47`, norm 59, `n = 4`, `t = 37`) is a call where it does: one generator's pass is refused where the reduced target gives a candidate. One stream in 40,000 of that class and exponent has such a pass. With the reduction removed from the Rust by hand, that line fails. 3.6's step 4 now says where the residue is taken.

**The wargame.**

- *A convention error in `θ` that the oracle and the Rust share.* The reference's witnesses are the check that does not rest on our reading: its `θ`, as it wrote it, satisfies our E5 with our `β_k`, and its conjugate does not. Step 7's enumeration is run through the built `step_seven` on a `θ` of each residue vector modulo 4, at three primes and with three representatives a class: 32 integral classes of norm 7 modulo 8, 8 accepted, the reference's 7 and `(2, 2, 0, 3)`; the other 128 vectors that are neither class are the invariant of `θ`'s class.
- *A step skipped when `n = 1`.* Above.
- *The fixed choices.* Listed in 3.9 under ledger O4: F5's factor, the exchange of `u` and `v`, the order of the search, and step 7's choice of `γ₁'`.
- *`Exhausted` as a signal.* A paragraph of 3.9 beside H12. Retries are Stage 5's (O-3.13).

**Widths (Ran).** `python3 -B -S scripts/ideal_widths.py` recomputes every row of F10 in 3.7 from the parameter files and prints `F10 rows of 3.7, and the test of the largest values: 7 rows a set`. The test `the_largest_values_fit_at_every_set` takes operands at the bounds through F10's own arithmetic at each set, reaches E1's dividend exactly, and gets the integer layer's overflow one bit past the general width.

| Bits of | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| A numerator of `λ·α₀` | 160 | 198 | 226 | 287 | 369 |
| `4·nrd(λ·α₀)` | 321 | 397 | 453 | 575 | 739 |
| `2^t`, `m` on a kept pass, `d₁`, `d₂` | 249 | 325 | 377 | 501 | 665 |
| `M` | 250 | 326 | 378 | 502 | 666 |
| `n·d_k`, and a term of `γ₂·conj(γ₁)` | 375 | 489 | 569 | 754 | 1,000 |
| A term of `γ_k·s` | 579 | 750 | 870 | 1,148 | 1,517 |
| `4·T·d_k`, and a term of `β₂·conj(β₁)` | 900 | 1,165 | 1,350 | 1,783 | 2,357 |
| E1's dividend, the largest value | 1,425 | 1,841 | 2,133 | 2,813 | 3,715 |
| The general width | 1,664 | 2,112 | 2,432 | 3,136 | 4,160 |

The primality test's width is 1,024 or 1,344 bits at a set and `M` has at most `e + 2`. `norm_equation` holds that where it is compiled: with `DegreeLimbs<2>` at `p248` it does not build (error E0080, a compile-fail example). `the_largest_sum_has_its_pair_at_every_set` puts `2^(e+1)` and the largest prime below it (`2^(e+1) − k`, `k` = 75, 399, 259, 91, 2115) through F5 at each set.

**Every refusal, cap and identity is reached.** The eighteen events by the toy lines, each named. The cap `passes` at toy size and by the order at each set at a cap of 4,096; the generator's cap at toy size. A `t` of 3 and of `e + 1` is `Count` from a source that holds bytes, and none is taken. Each of E1 to E6 by a control that fails it alone, E5 by three. Each of the nine names inside the search by a test on forged arguments of the private functions, since no input F9's tests accept reaches one; three uses can be reached by nothing, and the test says which and why. The invariants are 52, and `no_error_formats_an_integer` runs over all of them.

**Secrets.** `Solution` and the four private types that hold a candidate or a count have no `Debug`, `Display` or comparison (the surface check, 162 lines, and compile-fail examples). Their integers are `Int`, wiped on drop; the counts and the bit `b` are in `Zeroizing`. F1 wipes its buffer. Not wiped: machine words on the stack that are functions of secret values, which are the counter of a generator's passes, the loop's flags and a sum of two parities. 3.9 lists what each value reveals. No `unsafe`, no new dependency.

**Ran: mutation, on a development machine.** Two passes of both tools on the changed sources.

- *First pass, at `52ae062`.* `cargo mutants -p prism-norm-equation --test-package prism-norm-equation --no-shuffle -f` on `equation.rs`, `equivalent.rs` and `error.rs`: 263 mutants, 121 caught, 138 unviable, 4 missed. The arithmetic tool (`scripts/ci/arith_mutants.py`, its `inventory` and `trial` on `equation.rs`): 168 sites, 150 caught, 14 missed, 4 timed out on a machine that was running both tools at once.
- *What the 22 were, and what was done (`47916b4`, `0163b08`). None is kept.* Thirteen were in tests of a parity written as a subtraction (the exchange of `u` and `v`, step 7's two classes, `θ` in the order in E5): seven missed and two timed out in the arithmetic tool, and the four of `cargo mutants`, an `&&` or `||` of those conditions. There the sign of a difference does not change its parity, so `add` for `sub` was the same program. They are comparisons of parities now, and step 7's classes are one match on two parities, which the enumeration holds on all 256 residue vectors. Four were reductions modulo `n`: three did nothing (an operand of `inv_mod`, which takes any integer, and a factor of a product reduced afterwards) and are removed; the fourth, of `τ`, is not idle, and the line `rounding_tie` holds it. Five were in E1's membership test, three missed and two timed out, where one component of the determinant is zero on every pair an ideal has; `membership_is_the_lattices` asks it about 2,401 elements on each of 18 pairs whose determinant is real, imaginary and neither, against divisibility found by trying every quotient. E5's three clauses had one name, so no control failed one alone; each has its name and its control. The four that timed out did so on a loaded machine; at the second pass no site timed out.
- *Second pass, at `47916b4`.* The arithmetic tool on `equation.rs`, three trees at a time: 160 sites, 160 caught, 0 missed, 0 unviable, 0 timed out, in 2,416 seconds. `cargo mutants`, the same command with `-j 3`, on the tree of `43f8bc4`, which is `47916b4` and changes to comments and documents: 270 mutants, 124 caught, 146 unviable, 0 missed, 0 timed out, in 919 seconds; its unmutated pass took 24 seconds to build and 67 to test.
- *The hosted jobs* (`mutants-norm-equation` and `mutants-arith` of `nightly.yml`) are not run at this commit. They are dispatched once at the pushed head, and their counts and shard times are in an entry of their own.

**Shards.** One unmutated pass of the crate's tests takes 54 seconds on the development machine where it took 28 before F10 (test profile), and 25 against 11 in release. The last nightly on `dev` (run 52979526430, at `dec7b86`) took 41 to 43 minutes on each of the four shards of `mutants-norm-equation`, with 466 mutants, and 31 to 34 on each of the twelve of `mutants-arith`, with 863 sites. The crate now has 627 mutants and the list 1,023 sites, so `9752e7b` deals the first job into twelve and the second into sixteen before any hosted run at this head, each estimated under 40 minutes. The 80-minute limit is not changed.

**Gates.** `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; the crate's tests (64 unit tests, six integration files, 14 documentation tests); `check_norm_equation_surface.py` (162 lines); `check_secret_exits.py` (8 sites, 8 rows); `check_signer_label.py`; `ideal_widths.py`; the three oracles' `--check`; `check_copyright.py` (244 files); `check_commit_trailers.py`; `mutants_report.py --selftest` and `mutants_scope.py --selftest`; the research boundary, the two isolation checks, the dependency order, the consumer build, the vectors manifest, the rule scope and the runner boundary.

**Departures from 3.6 and the brief, and why.**

- *R20's record is not the first commit.* Above.
- *The order runs to a cap of 4,096 passes at a set, not to the public cap.* The brief asks for step 2's drop at real size, and it is reached: every generator of that run is dropped at its first multiplier. The public cap's 400,000 passes take tens of seconds a set in a test build, and every mutant of the mutation job would pay them. The loop is the one the toy lines run to their caps.
- *E1 to E6 are eight names, not six.* E5 is three tests, each with its name, so that a control fails each alone.
- *One oracle change shares a commit with a Rust test* (`8f0b294`, the name of a refused exponent).
- *The private entry also refuses a primality width below `e + 2` bits, as `Count`.* The public function cannot reach that: the same bound is a compile error there. The private entry has it because the tests call it at toy widths, where the width is a value.
- *The tally is read through three public methods of `Solution`* (passes, generators, the count of an event). The integration test holds the public function's counts to the oracle's through them, line by line. A call that ends at a cap returns no `Solution`, so 3.10's measurements read the tally inside the crate. 3.9 says what the counts reveal and that Stage 5 returns none of them.
- *The export of the witnesses links a patched archive.* Above.

**Open, put to Rick.** Nothing blocks. The finding on the order at `p324` is recorded under ledger O4, for the review that R18 names.

**Not run here.** The measurements of 3.10 for part 3d; the taint check and the assembly scan, since Stage 2 is not changed.

## 2026-12-31 — The estate copy of rule 35 (secure memory), from shekyl-core #2169

Question: does prism's copy of estate rule 35 match shekyl-core's after #2169 gave its OS-level bullet Rick's sentence on locked storage (2026-12-29)?

Expected: the copy taken byte for byte from shekyl-core `docs/rules-locked-storage` at `7f7f2a1c59` matches shekyl-core `dev`'s manifest once #2169 merges, and not before, since the estate check reads `dev`.

Done: `a114e3b` copies `.cursor/rules/35-secure-memory.mdc` from that commit (manifest hash `f66f9dc8ff19fd6be8b0e4d295392c969abc5e1713f81b597e2a8eed8fa0988e`). `9e428b3` merges `dev`, which brought rule 83 from #99. Commands: `check_estate_manifest.py --repo prism --against <shekyl-core dev's ESTATE_MANIFEST>`, `check_rule_scope.py --repo prism`, `check_vacated_rule_numbers.py --repo prism`.

Result (Ran): before #2169 merged, the checks passed locally against #2169's manifest. After it merged (as `0f51d20827`), the first run of `lint` failed only on rule 83, which shekyl-core #2151 had changed and prism's `dev` did not yet hold. After the merge of `dev`, all three pass locally against shekyl-core `dev`, and CI run 53062768768 at `9e428b3` passes.

Conclusion: prism's estate copies match shekyl-core `dev`. No prism code or evidence changed, so no row of `LEDGER.md` changes.

Who: Rick ruled the text and the pairing (shekyl-core `SECRET_STORAGE.md` §12). The coding agent (Claude Code, `claude-opus-5-5`) copied the file, ran the checks and wrote this entry. Not reviewed.

## 2026-12-31 — The review of part 3d's first pull request, before it leaves draft

**What the review found.** Pull request 97 was reviewed at `aa0e16c` before leaving draft. The reviewer recomputed E1 to E6 independently on all 37 lines at the sets, and all hold. Of ten faults planted in `prism-norm-equation/src/equation.rs`, the tests caught seven. The review names three changes that every test passed: E1 without its test of `β₂`; step 8's `length >= root` as `>`; and step 2's drop at `>`. It also confirmed independently what `M` modulo 8 decides in step 7, and asked for it in 3.6.

**What changed, and what did not.** Tests and documents only. `9619829` (the oracle: step 8's line at equality, and controls), `f2439a5` (the Rust tests), `56354e7` (the oracle's check of `M` modulo 8), `7e1abec` (the merge of `dev`, which brings the estate copy of rule 35 and its entry above), `e21f891` (the oracle: a line at `m = 0` and `M = 0`), `e1a6cf4` (the Rust test reads it) and the commit of this entry with 3.6, the ledger and the contributions row. At `e1a6cf4`, the last commit here that changes a source file: `git diff --name-only aa0e16c..e1a6cf4 -- '*.rs' '*.toml' '*.lock'` names one file, `prism-norm-equation/src/equation.rs`; its first 921 lines, all that is above `mod tests`, are the same bytes as at `aa0e16c` (`head -921 | sha256sum` gives `ff30e4258a549afd…` for both); and the mutant lists are the same bytes as at `aa0e16c`: `cargo mutants --list -p prism-norm-equation`, 634 lines, and `python3 -B scripts/ci/arith_mutants.py --list`, 1,023 lines. All of these commits are by Claude Code as `claude-fable-5-2`.

**One name, two statements: the audit the review asked for.** Each postcondition, what it says, and whether each part could fail alone in a control before this change:

| Name | What it tests | Before | Added |
| --- | --- | --- | --- |
| E1 | `β₁` in `I`; `β₂` in `I` | `β₁` outside alone | `β₂ = 1/2` with `β₁ = 1` |
| E2 | for each of `β₁`, `β₂`: the degree at least one; the norm `T·d` | `β₁`'s norm (`d₁ = 3`); `β₂`'s degree (`β₂ = 0`, `d₂ = 0`) | `β₂`'s norm (`d₂ = 29` for `β₂ = j`); `β₁`'s degree (`β₁ = 0`, `d₁ = 0`) |
| E3 | one equality, `d₁ + d₂ = 2^(t − b)` | its control | none in the Rust, where `b` is a `bool`; the oracle's `b` is an integer, and its test of `b` in `{0, 1}` has a control now, `b = −1` with `1 + 63 = 2⁶` |
| E4 | `d₁` odd | its control | none |
| E5, order | `a ≡ d` and `b ≡ c` modulo 2 | `θ = 1/2`, the first alone | `θ = i/2`, the second alone |
| E5, norm; E5, product | one equality each | a control each | none |
| E6 | some coordinate of `θ` odd | `θ = j` | none: a refusal needs all four even |

The control asserts which of its elements are in the ideal (1, `j` and 0 are; 1/2 is not), so "the other inside" is tested and not assumed. The oracle's `check_controls` has the same variants under its six names. Its E5 is one name for the three clauses, and only the product can fail alone there, because the product implies the other two once E1 and E2 hold; its comment says so. Two tests that are not postconditions have the same shape. `within` refuses `t < 4`, `t > e` and a narrow primality width under one error, and `the_exponent_is_refused_outside_its_range_before_a_draw` has each. Step 8 puts two conditions and a bound under the event `not_retained`; that is the next paragraph.

**Step 8 at equality (the oracle first, `9619829`).** Step 8 keeps a generator only if `gcd(x₀, x₁) = 1` and the longer reduced vector has squared length below `⌊√p⌋`. No line had that length at the bound. The oracle's step 8 is now a function, `retained`, and `check_step_eight` runs every toy line under three changes of it: kept at equality, without the gcd, without the length. Before the new line the first changed no toy line's result, the second changed twelve and the third ten, so each condition was already alone on a line and the bound was on none. The new toy line `not_retained_at_equality` is at `p = 31`, where `⌊√p⌋ = 5`, on the ideal of norm 3 the toy root gives, whose `n` is 3, at `t = 58`, `e = 60`, stream 0. A lattice of determinant 3 has a reduced basis of squared lengths 2 and 5, or 1 and 9, so as specified no generator of the line is kept: 64 passes on 64 generators, 1,647 bytes, `Exhausted`. Kept at equality the same stream ends on 32 generators and 864 bytes. `check_step_eight` fails unless the equality changes that line and no other, the gcd changes the line `not_retained` and the length does not, and the length changes `rounding_tie` and the gcd does not. `equation.tsv` gains that one line at `9619829` and no other line changes. The Rust test of the toy lines names the line. On stream 4 of the same ideal at `t = e = 60` the two rules part further: as specified the call exhausts its 64 passes, and kept at equality it returns a witness at its 14th (`toy_run("not_retained_at_equality", 31, 3, 60, 60, 2, 64, 8, 4)` with and without `retained=STEP_EIGHT_CHANGES["at equality"]`). The bound decides which witness a call returns, which is ledger O4's subject, and not only what a call costs.

**Step 2 at equality.** The drop is `p·λ²·|b|² ≥ 2·n·2^t`. Equality needs `p` to divide `n·2^(t+1)`, so `n`, and F9's `n` is between 1 and `⌊√(p/2)⌋`. So `>` is the same function on every input F10 accepts, and the planted `>` passes every test because no test could fail it. 3.6 says so ("Step 2's drop at equality"). The oracle's unit check `check_kept_target` reaches the equality with `n = p = 7`; its comment said the equality "is possible even when the generator fails other steps" and now says it is reached there with `n = p` and by no input of F10.

**The faults planted again, and the other bounds (Ran).** On a build host each change below was made alone in `equation.rs`, `cargo test -p prism-norm-equation --no-fail-fast` run (test profile), and the file restored: at `aa0e16c`, and at the head. Unchanged, the crate's 94 tests pass in 8 test binaries at both. The first eleven rows are the halves of the audit above; the last five, with the row of step 8's bound, are the six comparisons of the file outside its tests that include an equality, each moved one step inward, which neither mutation tool does (ledger O53). At the head the first row, step 8's bound, step 2, the two of `m` and `M` and the compiled width were run at `e1a6cf4`, and the others at `f2439a5`; between those two commits the Rust differs by the toy test's count and one assertion.

| Change, alone | At `aa0e16c` | At the head |
| --- | --- | --- |
| E1 without its test of `β₂` | passes all 94 | caught: `each_identity_has_its_refusal` |
| E1 without its test of `β₁` | caught: `each_identity_has_its_refusal` | caught: `each_identity_has_its_refusal` |
| E2 on `β₁` alone | caught: `each_identity_has_its_refusal` | caught: `each_identity_has_its_refusal` |
| E2 on `β₂` alone | caught: `each_identity_has_its_refusal` | caught: `each_identity_has_its_refusal` |
| E2 without `d ≥ 1` | caught: `each_identity_has_its_refusal` | caught: `each_identity_has_its_refusal` |
| E2 without the norm | caught: `each_identity_has_its_refusal` | caught: `each_identity_has_its_refusal` |
| E5's order without `b ≡ c` | passes all 94 | caught: `each_identity_has_its_refusal` |
| E5's order without `a ≡ d` | caught: `each_identity_has_its_refusal` | caught: `each_identity_has_its_refusal` |
| Step 8: `length > root` for `>=` | passes all 94 | caught: `the_toy_lines_agree_with_the_oracle` |
| Step 8 without the gcd | caught: `the_order_on_gaussian_generators_at_every_set`, `the_toy_lines_agree_with_the_oracle`, the lines at the 5 sets | caught: `the_order_on_gaussian_generators_at_every_set`, `the_toy_lines_agree_with_the_oracle`, the lines at the 5 sets |
| Step 8 without the length | caught: `the_toy_lines_agree_with_the_oracle`, the lines at the 5 sets | caught: `the_toy_lines_agree_with_the_oracle`, the lines at the 5 sets |
| Step 2: the drop at `>` for `>=` | passes all 94 | passes all 94 |
| Step 2: `m < 0` counted for `m <= 0` | passes all 94 | caught: `the_toy_lines_agree_with_the_oracle` |
| Step 5: `M < 0` refused for `M <= 0` | passes all 94 | caught: `the_toy_lines_agree_with_the_oracle` |
| `within`: the width `<` for `<=` | caught: `the_exponent_is_refused_outside_its_range_before_a_draw` | caught: `the_exponent_is_refused_outside_its_range_before_a_draw` |
| The compiled width: `>` for `>=` | passes all 94 | passes all 94 |

At `aa0e16c` seven of the sixteen pass every test: the review's three, the second parity of E5's test of the order, the two bounds at zero, and the compiled width. At the head two do, and each is the same function as the code it replaces:

- *Step 2's drop.* Above.
- *The compiled width.* `Fits::SUM` asserts `P::BITS >= e + 2` where the public function is compiled. `DegreeWidth` is sealed, its `BITS` is the limb count times 64 (`prism-field/src/width.rs`, a default that no implementation replaces), and `e + 2` is 250, 326, 378, 502 and 666, none a multiple of 64. So no width there is equals `e + 2` at a set. The same bound at run time, in the private entry's `within`, is reached at equality by a test at a toy `e = 62` and 64 bits.

**The bounds at zero (the oracle first, `e21f891`; then `e1a6cf4`).** Step 2 counts a kept pass with `m ≤ 0`, and step 5 refuses `M ≤ 0`. No line had `m = 0` or `M = 0`. `m = 0` needs `λ²·nrd(α₀)/n` to be a power of two. No search over streams was tried for it: the oracle's line `m_zero_M_zero` gives its generator by its four coefficients, as `check_controls` already gave one: `a = 4`, `b = 0` on the order at `p = 7`, `t = 5`, where `nrd(α₀) = 16` and `m = 32 − 2·16`. With `n = 1` the coset is the lattice, `(A, B) = (0, 0)` and `M = 2·m = 0`. The line is one pass and the cap: `m_nonpositive`, `M_nonpositive`, `not_retained`. The oracle holds it to `m = 0` on its trace, to `n = 1` and to the close vector `(0, 0)`. The toy lines are 25 and `equation.tsv` has 72 lines.

**`M` modulo 8 (`56354e7`, and 3.6, "The sum modulo 8").** `γ₁ − γ₂ = n·(u + v·i)` and `θ = d₁ − (u + v·i)·conj(γ₁)`. If `M ≡ 0` modulo 4 then `u` and `v` are even, `θ ≡ d₁` modulo `2·O0`, and in the class of 1 the transformed pair has `d₁' = n·M/4`. So a pass in the class of 1 is accepted exactly when `n` is odd and `M ≡ 4` modulo 8. A pass with `M ≡ 0` modulo 8 is never accepted; neither is one with `M ≡ 0` modulo 4 when `n` is even. The reviewer derived the first independently. 3.6 has the derivation both ways; the converse, that the class of 1 has `M ≡ 0` modulo 4, uses that `n` is the least norm of its class. The oracle's `check_sum_modulo_eight` wraps step 7 for 500 streams on four toy ideals (`n` = 4, 3, 5, 2) and a key's line at each set and holds every statement on every candidate: 2,325 candidates with `M ≡ 0` modulo 8 and 1,160 with `M ≡ 4` modulo 8 and `n` even, none accepted; 170 accepted in the class of 1. Two controls were run and restored: with the claim turned to "accepted exactly when `M ≡ 4` modulo 8" it fails on a dropped candidate with `n` even, and with the refusal widened to every `M ≡ 0` modulo 4 it fails on an accepted one. **Not adopted** (the review, 2026-12-31: "Do not adopt the exit in 3d"): a refusal before F5 changes which generators are kept and so which witnesses are returned. The search, `equation.tsv` and the Rust are unchanged by this. The reference's test on `M` modulo 8 behind a switch, and the figures at the five sets with and without it, are this part's second pull request, and the decision is Rick's on those figures.

**The hosted mutation jobs (Ran, at `aa0e16c`).** Both were dispatched once, at the commit the review read, through `nightly.yml`.

| Job | Run | Mutants | Caught | Missed | Timeout | Unviable | Slowest shard | Fastest |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `mutants-norm-equation`, 12 shards | [53050539803](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/53050539803) | 634 | 313 | 0 | 0 | 321 | 34 min 27 s | 24 min 56 s |
| `mutants-arith`, 16 shards | [53053462733](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/53053462733) | 1,023 | 977 | 31 | 0 | 15 | 37 min 36 s | 32 min 18 s |

Against the kept record, `docs/lab/MUTANTS.toml`: the crate job has nothing missed; the arithmetic job's summary has 31 missed, each explained by an entry, none unexplained, and no entry that matches no mutant. Nothing is added to the record. The last nightly on `dev` had 863 sites; the 160 more are those of `equation.rs`, which the local pass caught in full (the entry above). The slowest shard of either job is under half of its 80-minute limit and under the 60 minutes at which shards are added; the limit is unchanged. **A departure from the brief, which asks for these jobs at the head.** The head is past `aa0e16c` by the commits listed above. They change no line outside a test module, the oracle, a fixture, an estate rule's copy and documents; both mutant lists are the same bytes at the two commits; and the tests at the head are those of `aa0e16c` with assertions and two fixture lines added and none removed. The jobs were not dispatched again, which would cost about fifteen runner-hours for the same lists. Put to Rick.

**Ledger.** O53 is new: neither mutation tool moves a comparison's bound inward (`>=` to `>`, `<=` to `<`), so a record with nothing missed says nothing of an equality. The rule for the arithmetic tool is its own later change (the review, item 4). For `equation.rs` the last rows of the table above are that check made by hand.

**Gates at the head (Ran).** On a build host at `e1a6cf4`, `cargo test -p prism-norm-equation --no-fail-fast`: 94 tests in 8 binaries, none failed. On the development machine, at the commit of this entry: every `run` step of the `lint` job of `ci.yml`, taken from the file, but the fetch of dependencies (38 of its 39 steps, among them `cargo fmt --all --check`, the four `cargo clippy` runs with `-D warnings`, the five `cargo doc` runs, the three oracles' checks, the surface, label and secret-exit checks, and the estate copies against shekyl-core `dev` at `e29ad955d6`), and the `hygiene` job's gates with the trailer check over `origin/dev..HEAD`: all pass. Not run here: the `test` jobs on the other architecture, `c-vectors`, `deny`, and the hosted mutation jobs at this head (above).

### 2026-12-31 — The norm equation's search ends as a type

Question: can F10's generator loop say why it stopped, and can the numerator operations have one home, without a witness or a tally changing?

Expected: every line of `equation.tsv` still agrees, in the witness, the tally and the bytes used. Step 1, `nrd(α₀)/n`, the lattice and step 8 are each a property of the generator, so each is computed once; a generator that stops is not also counted at its cap.

Done: this commit. `cargo fmt --all --check`. `cargo clippy -p prism-norm-equation --all-targets --locked -- -D warnings`. `cargo test -p prism-norm-equation --locked`: 64 tests in the library, 16 in the six integration binaries, 14 doc tests, none failed. `scripts/ci/check_norm_equation_surface.py` and `scripts/ideal_widths.py` pass. The public surface is unchanged.

Result: **Ran.** `GeneratorEnd` is how one generator stops (`Found`, `Dropped`, `Capped`), and `Call` is the ideal and the bounds every generator reads. The product, the conjugate, the determinant and the reduced norm live in `equivalent` beside `inner` and `turned`; F9's determinant is that function. The module's tests are `src/equation/tests.rs`. Both test crates write a witness line through `tests/support/oracle_line.rs`. Step 8 keeps a generator when `gcd(x₀, x₁) = 1` and the squared length is below `⌊√p⌋`, so equality still drops it; the line `not_retained_at_equality` is that bound. 3.6's "As built" paragraph says the same.

Conclusion: the search is the steps, and the arithmetic of a numerator is one place. No output changed.

Who: proposed by the structure review of PR #97 / implemented by the coding agent (Grok, xAI, in Grok Build) / checked by the crate's tests

### 2026-12-31 — The discard rate bounds the distance, and is not the distance

Question: is the total-variation distance of a published response from uniform equal to the probability that a draw is discarded?

Expected: 3.4, the measurement row of 3.10, O-3.13 and ledger O4 said that it is.

Done: this commit. No code.

Result: **Derived.** A uniform draw that succeeds with probability `p` is published with probability `p/E[p]`. The distance from uniform is `E[(p − E[p])₊]/E[p]`, which is at most `1 − E[p]`, with equality when every success probability is 0 or 1. F10's success also depends on the stream, so `p` lies between. Two ideals, each of probability 1/2, succeeding with probabilities 1/4 and 3/4, are discarded with probability 1/2 and published at distance 1/4. The four sentences now say the bound. The equality is withdrawn.

**Correction, 2027-01-01 (raised by Copilot on PR #101).** `p/E[p]` is the published ideal's density against uniform, not its probability: an ideal of uniform probability `w` is published with probability `w·p/E[p]`. In the example the two ideals are published with probabilities 1/4 and 3/4, and `p/E[p]` is 1/2 and 3/2. The distance and the bound are as stated. 3.4 says "times its uniform probability" now.

Conclusion: part 3d's per-key figure is the discard probability, and it upper-bounds the distance.

Who: raised by Copilot on PR #97 / evaluated and written by the coding agent (Grok, xAI, in Grok Build) / the two-response arithmetic is the check

## 2027-01-01 — Stage 3 part 3d, second pull request: the measurements of the norm equation (F10)

**Built.** The measurements 3.10 asks of part 3d, as ignored tests of `prism-norm-equation` in a module compiled only for its tests (`measure`): F10 as 3.6 has it at the five sets on part 3c's keys and signing intersections, at `t = e` and `t = e − 2`; the discard of a signing draw key by key (R20, ledger O4); and the paired run with the reference's two conditions switched on (R20, O-3.3), with a third switch for the refusal 3.6 derives from the sum modulo 8. With them: the switch itself, three crate-private fields of the search; the oracle's lines for it; the output of the five runs and the script that prints every table from it (`docs/benchmarks/stage3d/`, `scripts/stage3d_tables.py`); two tests that hold the harness to its counts, in CI; and a generator's cap as a type that has no zero, which the review of pull request 97 asked for. Not built: any change to 3.6's steps; any exit on the sum; a retry; anything of Stage 4; any constant-time work.

**Who wrote what.** Every commit of this pull request is by Claude Code as `claude-fable-5-2`, committed under Rick's name on the development machine. It is built on pull request 97, whose two last commits, `fc72657` and `2352592`, are by another coding agent (Grok, xAI, in Grok Build) and are recorded in that pull request's entries above. Rick ruled and briefed. The reviewer (Claude, in a chat session) wrote the brief of 2026-12-31 and the two reviews below. Not reviewed.

**Read: the brief, the rulings and the reviews, with their dates.**

- *R20 (Rick, 2026-12-31).* Part 3d makes both measurements itself; the independent isogeny review reviews them, and O4 and O-3.3 stay open as conditions of any release until it has (R18, 2026-12-30).
- *The brief of 2026-12-31* ("all coding in this lane"): 3.10's row for each set, input kind and exponent on part 3c's keys and challenges, at least 256 calls from key generation and 2,048 from signing; the discard rate for each key by kind, and how many challenges a key and why; the paired run with a switch that the public surface does not reach and that leaves the default path unchanged; `passes` kept or changed with the distributions; F9 on intersections cited from 2026-12-25 and not run again; and beside the figures, that a measured rate is not a bound and not a proof that refusals are independent of the key.
- *The review of pull request 97 at `aa0e16c` (2026-12-31).* `M ≡ 0` modulo 8 is not adopted as an exit in 3d: it is kept as the measured switch and brought to Rick with the five-set figures, with the stronger exit the same derivation gives.
- *The review of pull request 97 at `2352592` (2027-01-01).* The stronger exit as the union of the two refusals is what was meant, with no arm for the even `n` alone, since the split by the parity of `n` covers it. For this pull request: the per-key discard rate is reported as an upper bound on the distance from uniform and not as the distance; a generator's cap of zero is rejected, or its arm removed, and tested; and neither exit is adopted in 3d, the five-set figures going to Rick.

**The oracle before the Rust, a commit of its own each time.** `a64edc2` (the reference's two conditions behind a switch) before `6cb59fb`; `3753cec` (the third switch) before `7980a49`; `a0b319b` (the third switch on an odd `n`, and its control) before `0603412`; `7f723b8` (a generator has at least one pass) before `b228447`. `2688a3e` is the oracle alone (what `M` modulo 8 decides, on every candidate; pull request 97 has the same check). The harness has no oracle of its own: it is not one of F1 to F10, and what holds it is below. *Oracle against Rust:* no disagreement. The Rust agreed with the oracle's 13 lines of the first two switches at its first run, and it agrees with the three lines of the third switch and with the toy line of the least cap; the oracle's file has 89 lines now, 37 at the sets, 10 of the order, 26 at toy primes and 16 with a switch on.

**How the switch is done, and that the default path is unchanged.** `Conditions` is a crate-private type of three booleans, a field of the crate-private `Caps`; the public `norm_equation` builds `Caps` with the constant `PLAIN`, all three off, and no public item names either type. The three tests are lines of the search: the reference's second generator condition after step 1, its refusal of `M ≡ 0` modulo 8 and the refusal of `M ≡ 0` modulo 4 on an even `n` in step 5, before F5. Each is counted in a tally of its own, which is zero in every call of the public function. `measure` is declared under `cfg(test)` and calls the search's private entry after the same exit from the secret type (`leave`, X2 of 3.9), so no new site leaves the secret type outside a test. What holds the default path: the surface check's list is the 162 lines it was at pull request 97; every line of the oracle's file without a switch agrees as before, in the witness, the tally and the bytes used; the test `measure::tests::public_path_at_every_set` holds the plain arm's passes, generators and events to the public function's on a set's first key and first intersection at both exponents; and the output of the smallest set is the same file before and after each later change to the search (below). No non-test line of `prism-ideal`, `prism-int` or `prism-prime` is changed: `git diff origin/dev...HEAD --stat` names none of their files.

**The inputs are part 3c's.** The stream of part 3c's example `measure_3c` is read again, draw for draw: for each of 512 keys an ideal of norm `D` by F7, F8 on it, and eight challenge ideals by F7. A run fails before its first call of F10 unless it counts two figures of the entry of 2026-12-25 again, the candidates F8 drew over the 512 keys and the intersections whose least norm is even: 76,328 and 2,048; 98,962 and 2,046; 116,875 and 2,064; 143,801 and 2,063; 203,460 and 2,025. All five do. F9's measurement on these intersections is that entry's and is not run again ([five-set table at `9e0d699`](https://github.com/Shekyl-Foundation/shekyl-prism/blob/9e0d699/docs/lab/NOTEBOOK.md#L2107-L2115)): none refused at construction, none refused by F9. The harness calls F9 on each input once more only to read the parity of `n` for the split. F10 draws from a stream of its own for each call, named by the set, the input and the exponent, so the arms of a call start from the same bytes. Every key is made from a fixed public stream; no figure here is a time.

**The runs (Ran): the commit and the command of every figure.** On a build host, at `901d22b`:

```text
cargo test --release --locked -p prism-norm-equation --lib -- --ignored --nocapture --exact measure::tests::<set>
```

for each of `p248`, `p324`, `p376`, `p500` and `p664`, with the tab-separated lines of the output kept as `docs/benchmarks/stage3d/<set>.tsv` (`a674a30`). Every table below is printed from those five files by `python3 -B -S scripts/stage3d_tables.py`, and `docs/benchmarks/stage3d/TABLES.md` is that output whole. A run took from 10 minutes (`p248`) to 5.4 hours (`p664`) on 16 cores that other runs shared; the counts do not depend on the machine, its load or its threads. Three checks that a file is what the command gives:

- *Two machines.* `p248` at the earlier commit `05aa26f`, on two build hosts at 8 and at 12 threads: the same file. `p324` at `901d22b`, on two build hosts: the same file.
- *Every set against an earlier commit.* The harness at `05aa26f` had four arms and no split by the parity of `n`, and all five sets were run there. With the fifth arm's lines, the split, the witnesses against the plain arm's and the third condition's count taken out, each file of `901d22b` is the output of `05aa26f` at its set, byte for byte: 795, 796, 818, 802 and 807 lines. So neither the third switch nor the search as `fc72657` restructured it changes a count of an arm that was there before, at any set.
- *The smallest set at each later commit.* `p248` at `0603412` (before the restructured search was merged in), at `ec19608` (the harness's check of each kind of discard) and at `b228447` (the cap's type): each is the committed `p248.tsv`, byte for byte.

`python3 -B -S scripts/stage3d_tables.py --check`, which CI runs, holds the identities of the counts over all five files and holds `TABLES.md` to what the script prints: every pass ends in exactly one way, and every generator in exactly one way unless the cap `passes` of its call stopped it; a witness is one of step 7's three acceptances; an arm's split by the parity of `n` adds up to the arm; where `n` is odd the arm `derived` is the arm `sum`, count for count; and the intersections made and refused are eight a key. Two controls were run and restored: one figure changed in `TABLES.md`, and one witness fewer in `p324.tsv`; the check fails on each.

**Result: F10 as 3.6 has it (Measured).** 46,080 calls, and every one returns a witness.

| Set | Input | `t` | Calls | Witnesses | At `passes` | Other ends | Passes a call, mean | most | Generators a call, mean | most | `b = 1` | Step 2 drops | `m ≤ 0` | Generator caps |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | key | 248 | 512 | 512 | 0 | 0 | 664.5 | 3,977 | 21.52 | 171 | 0.271 | 0 | 0 | 0 |
| `p248` | key | 246 | 512 | 512 | 0 | 0 | 563.8 | 5,195 | 18.50 | 153 | 0.211 | 0 | 0 | 0 |
| `p248` | signing | 248 | 4,096 | 4,096 | 0 | 0 | 627.3 | 11,739 | 19.91 | 366 | 0.247 | 0 | 0 | 0 |
| `p248` | signing | 246 | 4,096 | 4,096 | 0 | 0 | 637.9 | 8,212 | 20.54 | 207 | 0.237 | 0 | 0 | 0 |
| `p324` | key | 324 | 512 | 512 | 0 | 0 | 856.7 | 5,625 | 19.81 | 132 | 0.232 | 0 | 0 | 0 |
| `p324` | key | 322 | 512 | 512 | 0 | 0 | 862.5 | 8,254 | 21.79 | 123 | 0.246 | 0 | 0 | 0 |
| `p324` | signing | 324 | 4,096 | 4,096 | 0 | 0 | 850.0 | 12,166 | 20.26 | 233 | 0.242 | 0 | 0 | 0 |
| `p324` | signing | 322 | 4,096 | 4,096 | 0 | 0 | 806.7 | 8,833 | 19.64 | 187 | 0.242 | 0 | 0 | 0 |
| `p376` | key | 376 | 512 | 512 | 0 | 0 | 1,908.9 | 21,895 | 21.04 | 197 | 0.258 | 0 | 0 | 0 |
| `p376` | key | 374 | 512 | 512 | 0 | 0 | 5,990.7 | 58,523 | 19.22 | 121 | 0.244 | 0 | 0 | 0 |
| `p376` | signing | 376 | 4,096 | 4,096 | 0 | 0 | 1,737.9 | 19,426 | 20.04 | 185 | 0.236 | 0 | 0 | 0 |
| `p376` | signing | 374 | 4,096 | 4,096 | 0 | 0 | 6,225.8 | 101,721 | 20.73 | 234 | 0.231 | 0 | 0 | 16 |
| `p500` | key | 500 | 512 | 512 | 0 | 0 | 1,426.8 | 14,133 | 19.65 | 112 | 0.248 | 0 | 0 | 0 |
| `p500` | key | 498 | 512 | 512 | 0 | 0 | 2,948.6 | 30,152 | 18.31 | 136 | 0.203 | 0 | 0 | 0 |
| `p500` | signing | 500 | 4,096 | 4,096 | 0 | 0 | 1,437.7 | 13,996 | 19.59 | 159 | 0.245 | 0 | 0 | 0 |
| `p500` | signing | 498 | 4,096 | 4,096 | 0 | 0 | 3,593.7 | 66,559 | 20.82 | 194 | 0.234 | 0 | 0 | 1 |
| `p664` | key | 664 | 512 | 512 | 0 | 0 | 1,779.1 | 12,804 | 20.79 | 118 | 0.227 | 0 | 0 | 0 |
| `p664` | key | 662 | 512 | 512 | 0 | 0 | 3,215.4 | 33,557 | 22.50 | 171 | 0.217 | 0 | 0 | 0 |
| `p664` | signing | 664 | 4,096 | 4,096 | 0 | 0 | 1,803.9 | 19,349 | 20.79 | 248 | 0.234 | 0 | 0 | 0 |
| `p664` | signing | 662 | 4,096 | 4,096 | 0 | 0 | 3,191.2 | 37,935 | 20.43 | 241 | 0.246 | 0 | 0 | 0 |

No call ends at the cap `passes`, none is refused by F9's tests, none ends any other way. No generator is dropped at step 2 and no kept pass has `m ≤ 0`, at any set, exponent or arm: step 2's bound is not reached on a drawn input, as 3.6 derives ("Step 2's drop at the five sets"). A generator reaches its cap of 20,000 only at `t = e − 2`: 16 at `p376` and one at `p500`, each in a call that went on to a witness. Where the passes go is in `TABLES.md`: 46 to 48 in 100 are multipliers skipped for sharing a factor with `n`, and of the rest most end at step 5 (the residue of `M`, its sign) or with F5 finding no pair.

**Step 5's refusal of `M ≤ 0` follows the cofactor (Derived to first order; Measured).** The sets do not cost in the order of their size: `p376` takes more passes than `p500` at both exponents. The reason is 3.6's new paragraph. With `γ̄ = (γ₁ + γ₂)/2 = α + n·(A + B·i)/2`, the parallelogram identity gives `2^t = 2·nrd(γ̄)/n + n·M/2`, so `M > 0` exactly when `nrd(γ̄) < n·2^(t−1)`. To first order `nrd(γ̄)` is `n²·(A² + B²)/4`, and the test reads `(A² + B²)/n < (2/(f·2^(e−t)))·(p + 1)/n²`: the left side is the squared length of a coset's short representative in a lattice scaled to determinant 1, and `p/n²` has the same law at every set. So to first order the share refused depends on the set and the exponent through `f·2^(e−t)` alone, and grows with it. Measured, both input kinds pooled:

| `f·2^(e − t)` | Set | `t` | `f` | Passes that reached step 5 | `M ≤ 0` | Share | Passes a call, mean | That mean, times the share not refused, over `e` | Most passes of a call | The cap `passes` over it |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | `p324` | 324 | 3 | 2,030,660 | 1,158 | 0.0006 | 850.8 | 2.62 | 12,166 | 32.9 |
| 5 | `p248` | 248 | 5 | 1,530,889 | 1,900 | 0.0012 | 631.5 | 2.54 | 11,739 | 34.1 |
| 12 | `p324` | 322 | 3 | 1,967,873 | 7,670 | 0.0039 | 812.9 | 2.50 | 8,833 | 45.3 |
| 17 | `p664` | 664 | 17 | 4,357,642 | 69,552 | 0.0160 | 1,801.2 | 2.67 | 30,459 | 13.1 |
| 20 | `p248` | 246 | 5 | 1,537,049 | 61,534 | 0.0400 | 629.6 | 2.44 | 8,212 | 48.7 |
| 27 | `p500` | 500 | 27 | 3,412,618 | 335,000 | 0.0982 | 1,436.5 | 2.59 | 16,261 | 24.6 |
| 65 | `p376` | 376 | 65 | 4,208,996 | 1,912,885 | 0.4545 | 1,756.9 | 2.55 | 28,134 | 14.2 |
| 68 | `p664` | 662 | 17 | 7,734,958 | 3,612,131 | 0.4670 | 3,193.9 | 2.56 | 37,935 | 10.5 |
| 108 | `p500` | 498 | 27 | 8,504,122 | 5,472,438 | 0.6435 | 3,522.0 | 2.51 | 66,559 | 6.0 |
| 260 | `p376` | 374 | 65 | 14,652,000 | 12,385,639 | 0.8453 | 6,199.7 | 2.55 | 101,721 | 3.9 |

The share grows along all ten. No two rows have the same `f·2^(e−t)`; the nearest pair, 65 and 68, is two different sets and has 0.4545 and 0.4670. That is as far as "alone" is tested: it is not shown. The column after the mean is a second regularity: the mean passes of a call, times the share of the passes reaching step 5 that step 5 does not refuse this way, over `e`, is 2.44 to 2.67 in all ten. So the cost of a call follows the bit length and the cofactor and nothing else that these ten rows show. At `t = e − 2`, the reference's exponent, the cofactor counts four times: `p376` there refuses 85 in 100. The reference does not refuse such an `M`; it prints a debug line and calls Cornacchia on it (3.6, "Where we differ").

**The caps are kept (O-3.4).** The last two columns above are the largest call at each exponent, over the arms' calls and, at `t = e`, the 8,192 draws of the run key by key as well.

- *`passes` = 400,000.* At `t = e`, the native signer's exponent, the largest of 64,000 calls took 30,459 passes (`p664`), 13.1 times under the cap; `p376` is next at 28,134. At `t = e − 2`, test-only, the largest of 23,040 took 101,721 (`p376`), 3.9 times under it. Kept.
- *A generator's 20,000.* Not reached at `t = e`. Reached by 17 generators at `t = e − 2`. Kept.
- *R2's 17 bits of a generator's coefficients.* Not varied: every figure here is at 17. Kept because nothing here speaks against it, and for no stronger reason.
- *What this is not.* Room on these inputs, and not a probability. The largest call is 6.0 to 18.7 times the mean of its row. Passes that each succeed at one rate would give about 6.8 times among 512 calls and 8.9 among 4,096 (the mean of the largest of `N` geometric counts is near `ln N + 0.58` means), so the tail is a mixture over inputs, and the argument part 3c makes for `box`, a rate and `exp(−K·rate)`, is not made for `passes`. The probability that a call exhausts is not established; it is the hardening stage's (O-3.10, ledger O29).
- *`p324` and `p664`.* The reference does not build there. These figures are the only evidence.

The spread of passes a call, by powers of two, for each of the twenty rows is in `TABLES.md`.

**The discard of a signing draw, key by key (Measured; R20, ledger O4).** For each of a set's first 32 keys, 256 further challenge ideals from a stream of the key's own, at `t = e`, conditions off.

| Set | Keys | Draws a key | Draws | Intersection refused | F9 | F10 at `passes` | Other | Pooled | Most for a key | Mean over keys | A key's mean passes a call, least to most | The mean of those | Their standard deviation | Most passes of a call |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: | ---: |
| `p248` | 32 | 256 | 8,192 | 0 | 0 | 0 | 0 | 0 | 0 | 0.000 | 559 to 720 | 628 | 46 | 6,932 |
| `p324` | 32 | 256 | 8,192 | 0 | 0 | 0 | 0 | 0 | 0 | 0.000 | 648 to 946 | 836 | 68 | 9,317 |
| `p376` | 32 | 256 | 8,192 | 0 | 0 | 0 | 0 | 0 | 0 | 0.000 | 1,477 to 2,103 | 1,774 | 147 | 28,134 |
| `p500` | 32 | 256 | 8,192 | 0 | 0 | 0 | 0 | 0 | 0 | 0.000 | 1,210 to 1,580 | 1,392 | 92 | 16,261 |
| `p664` | 32 | 256 | 8,192 | 0 | 0 | 0 | 0 | 0 | 0 | 0.000 | 1,584 to 1,979 | 1,765 | 100 | 30,459 |

No draw is discarded, of any kind, at any set. The rate is 0 for every key, so 0 at the most, 0 in the mean and 0 pooled.

- *How many challenges a key, and why.* 256. A rate for one key means something down to about one in a hundred at that count: a key that discards one draw in 50 shows a discard among 256 with probability `1 − 0.98²⁵⁶ = 0.994`, and no discard in 256 puts one key's rate below `3/256`, 1.2 in 100, at 95 in 100. The 32 keys make the pooled count 8,192, which puts a rate common to the keys below `3/8,192`, 4 in 10,000. A smaller rate is not resolved key by key. More draws a key would lower both, at a cost linear in them.
- *An upper bound, not the distance.* The discard rate upper-bounds the total-variation distance of the response distribution from uniform for the key in use (3.4; the entry above of 2026-12-31, "The discard rate bounds the distance"). It is not that distance.
- *A measured rate is not a bound.* The true rate is not zero: F10 exhausts on the principal class with certainty (3.6), and a drawn class is principal with probability about `14/p`. Zero of 8,192 is a statement about 8,192 draws.
- *Not a proof that refusals are independent of the key.* With no discard there is nothing to compare between keys. These figures show neither that refusals depend on the key nor that they do not.
- *What does vary with the input is the work.* A key's mean passes a call has a standard deviation over the 32 keys of 6 to 8 in 100 of the mean, which is of the size chance gives a mean of 256 counts whose own spread is near their mean (one part in sixteen). So the keys are not told apart by it. The parity of `n` is: an input with `n` even takes 1.48 to 1.93 times the passes of one with `n` odd, at every set, kind and exponent (`TABLES.md`, "Passes a call by the parity of `n`"). Every second multiplier of such an input shares the factor 2 with `n` and is a skipped pass, which accounts for most of that: Derived, since the files do not count skipped passes by the parity of `n`, and not all of it, since half an even input's passes is below an odd input's in most rows. An even input calls F5 less often than an odd one, not more. 3.9 says what the counts reveal, and Stage 5 returns none of them.

**The harness is held to its counts.** A table of zeros is also what a counter that cannot move prints. Three things stand against that.

- *Each kind is made to happen.* `measure::tests::each_kind_of_discard_is_counted_at_every_set`, at every set: an intersection refused (a challenge scalar of no bytes, on the stream that gives an intersection with the set's own scalar); F10 at the cap `passes` (a cap of one pass); F9's refusal (a key's norm with an intersection's reduced basis); another end (an exponent of 3). The calls are then counted by the function that writes the pooled lines and the discard lines, in unequal numbers: one witness, two at the cap, three refused by F9 and four other ends, and the count must be those four figures.
- *The plain arm is the public function.* `measure::tests::public_path_at_every_set`, above.
- *The totals.* The intersections made are 4,096 a set, eight a key, and the draws key by key that returned a witness are 8,192 a set, 256 a key: a refusal that went uncounted would leave one of those short, and `--check` holds both. A control was run and restored: with one draw fewer returning a witness in `p500.tsv` and no discard counted for it, the check fails.

CI runs the two tests in release by their full names in both test jobs and fails unless the log shows two passed. *Planted faults in the harness (Ran, on a build host).* each change made alone in `measure.rs`, the two tests run in release, the file restored. At `a674a30`, seven changes: the three that switch a condition on in the harness's call, or give it a generator's cap of one pass, fail `public_path_at_every_set`; and four pass both tests. Three of the four were a finding against the test itself: the count of the cap's calls put under the witnesses' name, F9's refusals under the other ends' and the other ends under F9's all pass, because the test made one call of each kind and held the count to one of each, which a kind counted under another's name also gives. `550e76f` makes the numbers unequal, and at `550e76f` those three and a fourth, the cap's calls and F9's refusals exchanged, fail `each_kind_of_discard_is_counted_at_every_set`: eight changes, seven caught. The one that still passes both tests is a refused intersection of the run key by key left uncounted. No test reaches that line, since the tests refuse an intersection through the function the run calls and not through the run; what holds it is the total above, by the control on `p500.tsv`. The function that counts, `by_end`, is not changed by `550e76f`; and the committed outputs were printed at `901d22b`, before it existed, and `p248` printed through it at `ec19608` is the same file.

**The zero cap (the review of 2027-01-01).** A cap of zero passes on a generator drew generators without a pass spent, so the call ended only when the source did. Only the crate's tests could give one. The oracle first (`7f723b8`): `equation()` refuses a cap below one before a byte is drawn, its controls hold that nothing is used and nothing counted, and a toy line `least_generator_cap` runs a cap of one to exhaustion, 16 passes on 16 generators, every multiplier 1. Two controls were run and restored: without the refusal the check fails with the source's end, and with the line at a cap of two it fails as not reaching its branch. Then the Rust (`b228447`, a change to non-test code): the cap is `NonZeroU32`, the public function's is a constant built from `PER_GENERATOR` at compile time, the arm that answered a zero is gone, and a test holds the constant to the public figure. `p248` is byte for byte the same file after it.

**Mutation and planted faults (Ran).**

- *Pull request 97's head, `2352592`, recorded here because that head is the reviewed one and takes no further commit.* The hosted jobs, both dispatched once at that head through `nightly.yml`: `mutants-norm-equation`, [run 53090029041](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/53090029041), 666 mutants, 321 caught, 0 missed, 0 timed out, 345 unviable, its twelve shards 21 min 49 s to 38 min 0 s; `mutants-arith`, [run 53097049149](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/53097049149), 1,009 sites, 963 caught, 31 missed, 0 timed out, 15 unviable, its sixteen shards 32 min 31 s to 39 min 3 s. The 31 are each explained by an entry of `docs/lab/MUTANTS.toml`, all in `prism-ideal`; none is unexplained and no entry matches no mutant. The slowest shard of either is under half of the 80-minute limit. Planted by hand at the same head on a build host, each alone with the crate's tests run: 24 changes, 20 caught, 4 pass every test. The four: step 2's drop at `>` and the compiled width at `>`, each the same function as the code it replaces (the entry above); the zero cap's arm answering "dropped" for "capped", which is the arm this pull request removes; and the test of the pass cap before step 1 in `one_generator` answering "capped" for "dropped", which no call reaches, because the loop that calls it runs only while passes remain.
- *This branch, at `b228447`, on a build host.* The crate's tests: 95 pass in 8 binaries. `cargo mutants --in-diff` on what the branch changes in the crate's sources since `2352592`: 42 mutants, 14 caught, 28 unviable, 0 missed, in 362 seconds. Planted by hand: 36 changes, which are 23 of the 24 above (the zero cap's arm is gone), 11 on the switches and 2 on the cap; 33 caught, 3 pass. The three are step 2's drop, the compiled width and the pass cap before step 1. All eleven changes to a switch (its test without its condition, at the wrong residue, on the wrong parity, without the switch, counted as another's) are caught by `the_paired_lines_agree_with_the_oracle`, and the two on the cap by the toy line and by the test of the constant.
- *The arithmetic tool on this branch.* Its list (`python3 -B scripts/ci/arith_mutants.py --list`) has 1,010 sites at this head and 1,009 at `2352592`; with the line numbers taken out, the two differ by one site, the negation of `n.is_odd()` in the third switch. That change is one of the eleven planted above ("the third switch on an odd `n`") and is caught. The tool's own inventory and trial were then run on `equation.rs` at `a049e2c` on a build host, five trees at a time: 99 sites, 99 caught, 0 missed, 0 unviable, 0 timed out, in 2,073 seconds. Its hosted run over every file is the record for the rest.
- *What neither tool mutates.* `measure.rs` is a test module: `cargo mutants` leaves out a module declared under `cfg(test)`, and the arithmetic tool's list is the crate's library modules. What holds it is the paragraph above.
- *The hosted jobs at this pull request's head* are dispatched once its head is final, one at a time, and their counts and shard times go in an entry of their own. No shard is added before them. At `b228447`, whose library sources are this head's, the crate has 683 mutants where pull request 97's head has 666, none of them in `measure.rs`, and the arithmetic tool's list has 1,010 sites where it had 1,009. A planted build and run of the crate's tests took 169 seconds in the mean at `2352592` and 171 at `b228447` on a build host. So the slowest shards are expected near 39 minutes each, where they were 38 min 0 s and 39 min 3 s, under the 60 at which shards are added. The 80-minute limit is unchanged.

**Review findings on pull request 101 (2027-01-01), each fixed here.** *The generator identity of `stage3d_tables.py`* (Copilot, and Cursor Bugbot): it added one generator for every call that ends at the cap `passes`, but such a call has a generator with no end of its own only when the cap stops one between two multipliers, and none when its last pass ended its generator, as on the order at a set (4,096 generators, 4,096 drops at step 2). No committed file has a call at the cap, so the identity held as written and would have failed a correct run that had one. It is a bracket now: the generators are at least the ends counted and at most those plus the calls at the cap. *`p/E[p]` in 3.4* (Copilot): a density against uniform and not a probability; 3.4 is reworded and the entry of 2026-12-31 has a dated correction. That text came with pull request 97.

**Ledger O53, a correction.** Its sentence on the arithmetic tool said the tool has no rule for a comparison. It has three, `cmp-swap`, `cmp-boundary` and `cmp-negate`, for the constant-time method `ct_lt`, which the public integers of F10 do not use; it has none for a comparison operator. The row says that now. What the row asks for is unchanged.

**Gates (Ran).** On a build host at `550e76f`, the last commit that changes a source file: `cargo test -p prism-norm-equation --locked --no-fail-fast`, 95 tests in 8 binaries, none failed, 7 ignored; and CI's step of the two harness tests in release, both passed. On the development machine, on the tree of this entry's commit: every `run` step of the `lint` job of `ci.yml`, taken from the file, but the fetch of dependencies (39 of its 40 steps, among them `cargo fmt --all --check`, the `cargo clippy` runs with `-D warnings`, the `cargo doc` runs, the three oracles' checks, `stage3d_tables.py --check`, the surface, label and secret-exit checks, the runner boundary and the estate copies), and the `hygiene` job's gates with the trailer check over `origin/dev..HEAD`: all pass. Not run here: the `test` jobs on the other architecture, `c-vectors`, `deny`, and the hosted mutation jobs.

**Departures from 3.6 and the brief, and why.**

- *Three switches, not two.* The brief names the reference's two conditions. The third is the stronger refusal the review of 2026-12-31 asked to be measured with them; the review of 2027-01-01 confirmed the union.
- *The single-switch arms do not run on the signing inputs at `t = e − 2`.* The arm `both`, which is the paired run the brief names, runs on every call of the first row. `generator`, `sum` and `derived` run on the keys at both exponents and on the signing inputs at `t = e`: 25,600 calls each. The fourth cell would add 61,440 calls at the costliest exponent to split an effect that 15 cells already split.
- *The measurements are tests inside the crate, where part 3c's are an example on the public surface.* The switch and the tally of a call that ends at a cap are not public, and are not made public for this.
- *A change to non-test code after pull request 97's review* (`b228447`, the cap's type; and the switch itself, `6cb59fb`, `7980a49`). Both are this pull request's to be reviewed in.
- *3.6 gains a paragraph* ("Step 5's refusal of `M ≤ 0`, and the cofactor"). It changes no step. It is there because the measurement could not be read without it.
- *Pull request 97's hosted figures and its planted faults at its head are in this entry,* not in one of its own, since its head is frozen at the reviewed commit.

**For Rick: the two refusals on the sum, at the five sets.** The signing inputs at `t = e`, 4,096 calls a set; the ratio of each arm to the plain arm, and the calls in 100 that return another witness than 3.6's. The last four columns are the inputs with `n` even, about half, where alone the second refusal acts.

| Set | `sum`: passes | generators | F5 calls | another witness | `derived`: passes | generators | F5 calls | another witness | `derived`, `n` even: passes | generators | F5 calls | another witness |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | 1.032 | 0.804 | 0.767 | 19.7 | 1.073 | 0.701 | 0.672 | 29.2 | 1.116 | 0.611 | 0.559 | 38.6 |
| `p324` | 1.015 | 0.794 | 0.752 | 20.2 | 1.043 | 0.690 | 0.652 | 30.2 | 1.073 | 0.602 | 0.535 | 40.3 |
| `p376` | 1.046 | 0.818 | 0.773 | 19.5 | 1.094 | 0.708 | 0.676 | 30.0 | 1.151 | 0.630 | 0.573 | 39.3 |
| `p500` | 1.021 | 0.807 | 0.764 | 19.2 | 1.057 | 0.695 | 0.659 | 29.7 | 1.084 | 0.603 | 0.540 | 39.4 |
| `p664` | 1.011 | 0.782 | 0.755 | 21.0 | 1.020 | 0.677 | 0.653 | 30.6 | 1.041 | 0.588 | 0.526 | 39.5 |

Over every row of an arm at the five sets, keys and both exponents included:

| Arm | `n` | Cells | Passes to plain | Generators to plain | F5 calls to plain | Another witness, share of key calls | of signing calls | None, plain has one | One, plain has none |
| --- | --- | ---: | --- | --- | --- | --- | --- | ---: | ---: |
| both | all | 20 | 0.947 to 1.157 | 1.381 to 1.993 | 0.704 to 0.843 | 0.441 to 0.549 | 0.480 to 0.499 | 0 | 0 |
| generator | all | 15 | 0.914 to 1.161 | 1.724 to 2.375 | 0.910 to 1.074 | 0.352 to 0.443 | 0.397 to 0.406 | 0 | 0 |
| sum | all | 15 | 0.980 to 1.057 | 0.759 to 0.844 | 0.733 to 0.787 | 0.174 to 0.252 | 0.192 to 0.210 | 0 | 0 |
| sum | even | 15 | 0.976 to 1.089 | 0.759 to 0.880 | 0.733 to 0.830 | 0.155 to 0.247 | 0.184 to 0.204 | 0 | 0 |
| sum | odd | 15 | 0.890 to 1.050 | 0.699 to 0.831 | 0.682 to 0.775 | 0.161 to 0.298 | 0.198 to 0.220 | 0 | 0 |
| derived | all | 15 | 0.940 to 1.158 | 0.649 to 0.736 | 0.623 to 0.702 | 0.268 to 0.355 | 0.292 to 0.306 | 0 | 0 |
| derived | even | 15 | 0.917 to 1.266 | 0.526 to 0.669 | 0.463 to 0.604 | 0.347 to 0.485 | 0.386 to 0.403 | 0 | 0 |
| derived | odd | 15 | 0.890 to 1.050 | 0.699 to 0.831 | 0.682 to 0.775 | 0.161 to 0.298 | 0.198 to 0.220 | 0 | 0 |

What the figures say. No refusal, and neither condition of the reference, changes whether a call returns a witness: 168,960 calls, none gained and none lost. The refusal of `M ≡ 0` modulo 8 saves about a quarter of the calls of F5 and a fifth of the generators; the union saves about a third of the calls of F5, and nearly half on an even `n`. The passes of a call do not fall with them: they rise by 1 to 5 in 100 on the signing inputs at `t = e` under `sum` and by 2 to 9 under `derived`, because a refused pass is still a pass and its generator goes on to step 8 where step 7 would have dropped it. Either refusal returns another witness in a fifth to three tenths of calls, so every recorded line at a set would change with it. These are counts; no time is measured, and how much of a call's time F5 is has not been measured either. The reference's generator condition alone about doubles the generators a call draws and saves nothing here.

**Open, put to Rick.**

1. Whether either refusal on the sum becomes a step of 3.6, on the figures above (O-3.3). Neither is taken here.
2. The caps are kept on room and not on a probability (O-3.4). Whether that lifts R2's "provisional" at `p324` and `p664` is his word; 3.2 says the label stands until he changes it.
3. The resolution of the discard rate: 256 draws for each of 32 keys. If the outside review wants a finer figure, the run is the same command with two constants changed, and its cost is linear in them.
4. The test of the pass cap before step 1 in `one_generator` is unreachable and is left as it is: it is the second of two tests of one bound, and removing it is a change to the search that nothing here asked for.

**Not run here.** The hosted mutation jobs at this pull request's head (above); the taint check and the assembly scan, since Stage 2 is not changed; any timing.

**Conclusion.** On 512 keys and 4,096 signing intersections a set, F10 as 3.6 has it returns a witness every time at all five sets and both exponents, with 13 times the largest call's passes to spare under the cap at the native exponent. No signing draw of 8,192 a set is discarded, which bounds a key's rate near one in a hundred and proves nothing smaller. The reference's two conditions change which witness is returned and never whether one is. What a call costs is set by the bit length and by the cofactor `f` through step 5's test of the sign of `M`.

**Who.** Rick ruled (R20) and briefed / the reviewer reviewed pull request 97 twice and set this pull request's three items / implemented, run and written by the coding agent (Claude Code, `claude-fable-5-2`) / checked by the oracle's lines, the identities of the counts, the byte-for-byte comparisons and the two tests of the harness; not reviewed.

## 2027-01-01 — The hosted mutation jobs at the head of part 3d's second pull request

Question: do the two hosted mutation jobs the brief asks for pass at the head of pull request 101 with no unexplained survivor, and is the slowest shard of each under the 60 minutes at which shards are added?

Expected (the entry above): 683 mutants in the crate and 1,010 sites in the arithmetic tool's list, nothing missed outside the kept record, and the slowest shard of each near 39 minutes.

Done: pull request 97 merged into `dev` as `4f12493`. Both jobs were then dispatched once through `nightly.yml` at `3ff2fdf`, one at a time: `gh workflow run nightly.yml --ref feat/stage3d-measurements -f only=mutants-norm-equation`, and the same with `only=mutants-arith` once the first had ended.

Result (Ran):

| Job | Run | Mutants | Caught | Missed | Timeout | Unviable | Slowest shard | Fastest | All shards |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| `mutants-norm-equation`, 12 shards | [53134761252](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/53134761252) | 683 | 334 | 0 | 0 | 349 | 44 min 10 s | 35 min 22 s | 466 min |
| `mutants-arith`, 16 shards | [53145236893](https://github.com/Shekyl-Foundation/shekyl-prism/actions/runs/53145236893) | 1,010 | 964 | 31 | 0 | 15 | 41 min 8 s | 37 min 47 s | 629 min |

The times are each shard's job, from its start to its end. Against the kept record, `docs/lab/MUTANTS.toml`: the crate job has nothing missed. The arithmetic job's summary has 31 missed, each explained by an entry, none unexplained, and no entry that matches no mutant. The 31 are the same lines as in the run at pull request 97's head (run 53097049149; the two lists compared byte for byte), all in `prism-ideal`: 6 in `admission.rs`, 3 in `intersection.rs`, 6 in `modulus.rs`, 16 in `reduce.rs`. So the one site this pull request adds, the negation of `n.is_odd()` in the third switch, is caught on the hosted run as it was when planted by hand. Nothing is added to the record.

**Shard times (Measured, on runners other work shares).** The slowest shard of either job is 44 min 10 s, under the 60 minutes at which shards are added and the 80 of the limit. The count of shards stays at twelve and sixteen and the limit is unchanged. The estimate of 39 minutes in the entry above was low for the crate job by five minutes. At pull request 97's head the same job's shards took 21 min 49 s to 38 min 0 s and 361 minutes together, and the arithmetic job's took 32 min 31 s to 39 min 3 s and 564 minutes together. The unmutated pass `cargo mutants` prints at the start of each crate shard took 55 to 63 seconds of build and 118 to 130 of tests at `2352592`, and 60 to 73 and 138 to 152 at `3ff2fdf`. On a build host the same two sources took 169 and 171 seconds for a planted build and run of the crate's tests (the entry above). The arithmetic job rose by a ninth for one more site among 1,010, most of which run the tests of crates this pull request does not change. Those two figures point to slower runners during the second pair of runs (an inference, not a measurement), and this pull request's share of the crate job's rise is not separated from that. The next scheduled run on `dev` after the merge is the next figure.

**A departure from the brief, which asks for these jobs at the head.** The branch's head is past `3ff2fdf` by the merge of `dev` (`d2ae241`) and by this entry's commit. The merge's tree is the tree of `3ff2fdf` (`a0a7fc890fe6`): pull request 97's head was already in this branch, and `dev` held nothing else. This entry's commit changes this file alone. The jobs are not dispatched again.

Conclusion: at the sources of pull request 101's head, neither hosted job has an unexplained survivor, and no shard is added.

Who: Rick briefed. The coding agent (Claude Code, `claude-fable-5-2`) dispatched the jobs, read their summaries and wrote this entry. Not reviewed.

## 2027-01-01 — Rulings R21 to R24, on part 3d's figures

Question: what do part 3d's four open items become, now that pull request 101 is reviewed at `979994f` and Rick has ruled on each?

**The rulings (Rick, 2027-01-01), as given, numbered here.**

- *R21.* Neither refusal on the sum becomes a step of 3.6. O-3.3 stays open for the outside review; revisit in hardening.
- *R22.* R2's "provisional" on `passes`, the generator's 20,000 and the 17 bits is replaced at all five sets by: kept; measured workable (2027-01-01); exhaustion probability not established (O-3.10, ledger O29).
- *R23.* 256 draws for each of 32 keys stands. No rerun.
- *R24.* The pass-cap test before step 1 stays. Its comment says it is unreachable from `search` and why.

With them: the hosted mutation jobs at `3ff2fdf` stand for pull request 101, whose head differs from that commit by the notebook only; and these rulings are recorded in a pull request of their own, after that one merges.

**Done.** Documents and one comment.

- `docs/SIGNER_SPEC.md`: R21 to R24 in "Rulings", and a pointer on R2. Section 1's rows for items 24 and 26, the paragraph under them, and the line on `shared.txt`. 3.2's row for `passes` and its paragraph on R2's four bounds. 3.6's paragraph on the sum modulo 8 and the two rows of "Where we differ" that said "not taken". 3.10's paragraphs on the caps and on the discard. 3.11's rows O-3.3 and O-3.4.
- `docs/lab/LEDGER.md`: rows R21 to R24; R2's pointer; dated notes on O26 and O29; the status of O4 and O-3.3.
- `prism-norm-equation/src/equation.rs`, `one_generator`: four comment lines above the first `begin_pass`. `search` calls `one_generator` only while `tally.passes` is below the cap, and the draws of the coefficients before that line spend no pass, so the refusal is not reached from `search`, which is the function's one caller (**Read**: `grep one_generator` over the crate gives its definition, that call and a mention in a doc comment).

**The change to the source is comments only (Ran).** `git diff -U0` on `equation.rs` shows four added lines, each a `//` comment, and none removed. `python3 -B scripts/ci/arith_mutants.py --list` gives the same 1,010 lines at this commit and at `979994f`, byte for byte. `cargo mutants` forms its mutants from the syntax tree, in which a comment is not a node. So the hosted jobs at `3ff2fdf` are not dispatched again: their mutants are this tree's.

**A disagreement the ruling leaves, put to Rick and not settled here.** R2's label is on four bounds, and R22 names two of them (17 and 20,000) with `passes`. The other two keep R2's label as the documents now say: 64, which part 3c kept on its own measurements, and the 32 primality rounds, which have no native counterpart. The generated file `prism-vectors/data/signer/shared.txt` marks the four together with one line, `provisional_at p324 p664`, under a comment that says "The four bounds are PROVISIONAL". For 17 and 20,000 that is no longer the label. Making the file agree is a change to the generator (`scripts/signer_constants.py`), to the file, to its digest in `prism-vectors/data.sha256`, and to the documentation and a test of the reader (`prism-vectors/src/signer.rs`): not documents, so not made under this ruling. Section 1 and ledger O26 say what the file carries and what it does not. Two questions went to Rick: whether the file's line changes, and in which pull request; and whether 64 takes R22's words.

**Gates (Ran).** On the development machine, on this entry's tree: every `run` step of the `lint` job of `ci.yml`, taken from the file, but the fetch of dependencies, and the `hygiene` job's gates with the trailer check over `origin/dev..HEAD`: all pass. Not run here: the `test` jobs, `c-vectors`, `deny`; hosted CI at the pushed head is their record.

Conclusion: part 3d's open items are ruled. What stays open after it: O-3.3 and O4 for the independent isogeny review (R18); the probability that a call exhausts (O-3.10, ledger O29), for the hardening stage; and the line of the generated file.

Who: Rick ruled. The reviewer reviewed pull request 101 at `979994f`. The coding agent (Claude Code, `claude-fable-5-2`) recorded the rulings, wrote the comment and this entry. Not reviewed.

## 2027-01-01 — R22 amended: the other two bounds, and the generated file takes the labels

Question: R22 named two of R2's four bounds. What are the other two labelled, and what does the generated file's line `provisional_at` become?

**The answers (Rick, 2027-01-01), as given.** They are to the two questions the entry above left.

1. `shared.txt` changes, in pull request 102: the `provisional_at` line, with the generator, the digest and the reader's documentation and test. The follow-up says it is owed, and the note in ledger O26 is closed when it lands.
2. 64 takes R22's words, with its own date: kept; measured workable at all five sets (2026-12-25, part 3c); exhaustion probability not established (O-3.4 for `box`). The 32 primality rounds are labelled "not used by the native signer" (F3 is the deterministic test), not provisional. Both are recorded as an amendment to R22.

The first is read here as: the change is in this pull request; `3e0f79d` says it is owed and `f675248` makes it and closes the note.

**Done, in two commits.**

- `3e0f79d`, documents. R22 carries its amendment in the specification's "Rulings" and in the ledger, and R2 points to R22 for all four labels. 1.7's rows for items 20 and 22 and the paragraph under them, 3.2's paragraph on the four bounds and 3.11's O-3.4 take the labels. 3.2 and 1.7 no longer say "if F3 is the deterministic test" or "Stage 3 may replace the test": F3 is that test (3.3; O-3.1, closed in part 3b).
- `f675248`, the file. With the amendment no bound is provisional at any set, so the row `provisional_at p324 p664` has nothing to name. `scripts/signer_constants.py` writes each bound's label as the comment above its row, in the ruling's words, and writes no such row; `PROVISIONAL_AT` is removed. `prism-vectors/src/signer.rs` loses the public field `Shared::provisional_at`, which nothing read (**Read**: `grep -rn provisional_at` over the Rust, Python and workflow files gave the generator, the reader and the file alone). The four values are unchanged: 32, 64, 17, 20,000.

**The file is the generator's, and only it changed (Ran).** On the development machine at `f675248`'s tree: `python3 -B scripts/signer_constants.py --write` wrote six files and `git status` showed `shared.txt` alone as changed; the script's own check then held ("6 files are what the script generates, at 5 sets; equal to the C reference at 3 and to sqisign-rs at 3"). `python3 -B scripts/ci/check_vectors_manifest.py --write` changed one line of `prism-vectors/data.sha256`: the file's SHA-256 goes from `509d12ef055b19c0b53b24381f99f8c29fc10419dd2df6f1557da1f4f4908f7e` to `e34d46758b0c9554485689132ce8e296b01639d68a2c8408a317669efd1f21f0`.

**The reader's test, green and red (Ran).** `the_shared_file_has_the_list_and_each_bound_under_its_label` holds three things: the file's rows are the six names, in order; the word "provisional" is not in the file, in either case; each label is the comment that ends on the line above its row. On a build machine, a clone at `f675248`, `cargo test -p prism-vectors --locked`:

| The file | Result |
| --- | --- |
| as committed | 26 passed, 0 failed |
| as it is on `dev` (`git show origin/dev:prism-vectors/data/signer/shared.txt`) | that test fails: the rows end in `provisional_at` |
| as committed, with the label of `generator_bits` moved below its row | that test fails, at the label's assertion |
| as committed again (`git checkout`, then `touch`) | 26 passed, 0 failed |

The parser itself takes a file with a row it does not know, as it did; it is this test that holds the list of rows.

**A finding of the review of pull request 102, fixed in `3e0f79d` (Read).** R21 is on the two refusals on the sum. The entry above says it was written on "the two rows of 'Where we differ' that said 'not taken'"; one of those is the row of the reference's second generator condition, which R21 does not rule on, and 3.11's O-3.3 cited R21 for both conditions. The generator condition's row says "Not taken", as it did before R21, and O-3.3 now says neither is taken in part 3d and cites R21 for the sum alone. O-3.3 stays open for the outside review (R18) in both.

**Mutation: the reason of the entry above no longer covers this pull request, and this one does (Read, Ran).** That entry's reason was that the source change is comments only. `f675248` removes a field and a line of the parser in `prism-vectors`. No hosted mutation job mutates that crate: `prism-vectors` is named in neither `nightly.yml` nor `mutants-shard.yml`, and the arithmetic tool has no site in it. In the crates the jobs do mutate nothing but the four comment lines has changed since `3ff2fdf`, and `python3 -B scripts/ci/arith_mutants.py --list` gives the same 1,010 lines at `f675248` as at `979994f`, byte for byte. So the runs at `3ff2fdf` stand and are not dispatched again. Their slowest shards: 44 min 10 s (`mutants-norm-equation`) and 41 min 8 s (`mutants-arith`), each of an 80-minute limit.

**Two places where the labels meet text that was there, left as they are and told to Rick.**

- 3.2 keeps the cap `box` on a figure: under the pooled rate, taken as each class's, the cap is exhausted with probability `2⁻⁶³⁴` to `2⁻²³⁸`. The label of 64 says the exhaustion probability is not established. The two stand side by side; whether 3.2's figure is reworded is not decided here.
- The file's first lines and 1.8 say every row is shipped to the signer, and item 20's row in 1.3 marks it needed, "as a decision: 1.5". The label of item 20 says the native signer does not use it. Neither the file's line, 1.8's "all shipped" nor 1.3's column is changed here.

**Gates (Ran).** On the development machine at `f675248`'s tree: every `run` step of the `lint` job of `ci.yml` but the fetch of dependencies (it holds the generator's `--selftest` and `--check`, the manifest's checks, `cargo fmt`, clippy and the documentation builds), the `hygiene` job's gates, the runner-boundary check and the trailer check over `origin/dev..HEAD`: all pass. Hosted CI passed at `432366f`, the head before these commits (run 53216046257); the `test`, `c-vectors` and `deny` jobs at the new head are hosted CI's to record.

Conclusion: none of R2's four bounds is labelled provisional, in the documents or in the generated file. What stays open is what the labels name: the probability that a call exhausts, for `passes`, 20,000 and 17 (O-3.10, ledger O29) and for `box` (O-3.4).

Who: Rick ruled. A review bot's finding on pull request 102 is the R21 correction. The coding agent (Claude Code, `claude-fable-5-2`) made the changes, ran the checks and wrote this entry. Not reviewed.

## 2027-01-01 — The operation-count records take the new digest of their sources

Question: hosted CI at `61c846d` failed in both `op-counts` jobs and passed in every other. Why, and what changes?

**Read (run 53218987529, both jobs' logs).** The three records of the verifier's operation counts (`docs/benchmarks/op-counts.txt`, `negative-verdicts.tsv`, `op-counts-typed.txt`) each carry a SHA-256 of the sources they were counted from, and `prism-vectors` with its data is among those sources (`scripts/op_counts.sh`). `f675248` changed `prism-vectors/src/signer.rs`, `src/lib.rs`, `data/signer/shared.txt` and `data.sha256`, so the digest changed. On x86_64 and on aarch64 the job's fresh records differ from the committed ones in that one line of each file and in nothing else: no count and no verdict changed.

**Ran.** On the development machine at `61c846d`'s tree, the script's own digest command (`git ls-files -co --exclude-standard` over its paths, sorted, `sha256sum` of each, `sha256sum` of that list) gives `cd0a49433fb58147990bd66b343f86a2309dd37c39ee5954d89c5c42b08d87aa`, the value both jobs computed. The line `# Sources: sha256 …` of each record is changed from `1e4e084e…` to it. The script itself was not run here: it builds and runs the reporter, which is a build machine's work, and the two hosted jobs had already shown what it writes. Their `--check` at the next head is the record that the three files are what the script writes.

**What I missed.** The local gates run before the push were the `lint` and `hygiene` jobs' steps. The `op-counts` jobs are not among them, and a change under `prism-vectors` always moves this digest.

Conclusion: the records differ by their digest line alone. No operation count changed.

Who: the coding agent (Claude Code, `claude-fable-5-2`) read the logs, made the change and wrote this entry. Not reviewed.

## 2027-01-02 — Pull request 102's review: the label of 64, and the primality rounds

Question: the entry of 2027-01-01 on R22's amendment left two places where the new labels met older text. What does each become?

**The review (Rick, 2027-01-02, at `06b066d`), as given.** The file change, the removed field and the rulings are right. Two changes:

1. 64's label. "Exhaustion probability not established" contradicts 3.2, which gives figures for `box` under its pooled-rate assumption. The label changes, not 3.2: kept; measured workable at all five sets (2026-12-25, part 3c); exhaustion estimated under 3.2's assumption, not proved. In R22's amendment, 1.5, the ledger, `shared.txt`'s comment, the generator, the reader's documentation and test, and the digests (`data.sha256` and the three operation-count records).
2. The 32 primality rounds. The row stays in `shared.txt` as the reference's constant. The file header, 1.3, 1.5's row for item 20, 1.8 and the Stage 2 sentence are corrected so that none says the native signer needs it or is shipped it, and none is conditional on the deterministic test.

**Done, in two commits: `deaf291` (the generator, the file, its digest, the reader, the three records) and `fc08d44` (the specification and the ledger).**

*The label of 64.* It is in R22's amendment (the specification's "Rulings" and the ledger's row, which says the words on 64 are of 2027-01-02), in 1.7's row for item 22 and the paragraph under the table, in 3.2's sentence on the four bounds, in 3.11's O-3.4 and in ledger O26. 3.2's figures and its assumption are as they were. In the generated file the label names the document, since the file's own numbers are section 1's: "exhaustion estimated under docs/SIGNER_SPEC.md 3.2's assumption, not proved."

*The primality rounds.* The file's first lines say which rows are shipped to the signer (items 17, 22, 23, 24 and 26) and that item 20 is the reference's constant, which the native signer does not use. 1.3 marks item 20 not needed, with no stage of ours as its reader. 1.5's row says the native signer has no such parameter. 1.8 lists the file's rows the same way as the file. 2.1.4 and 2.1.5 say stage 3's primality is F3, the test of `prism-prime`, and that there is one test in the workspace (R11; ledger O34).

**What changed beyond the review's list (Read, Derived).**

- The review names 1.5 for the label of 64. 1.5's row for item 22 has no label; the label is 1.7's, and that is the row changed.
- 1.7's totals follow 1.3 (**Derived**, recounted from the tables): 14 items are needed and not 15, 37 are not needed and not 36; of the 37, 22 have no reader and 15 have one that is not ours, item 20 among them; the needed or open are 15, with 5 tunables and not 6. The table of oracles keeps its row for item 20 and says it is not needed. No script reads these counts (**Read**: `grep -rn "Needed" scripts`). Ledger C21 states the same counts and takes them, in `d0d4983` after the first push of this entry: a search of `docs` for the old figures found it.
- "The Stage 2 sentence" was three: 2.1.4's "Whether it is the reference's randomized test or the verifier's Baillie–PSW is that stage's decision", 2.1.5's "if stage 3 takes the deterministic test", and 2.1.5's close, which said the question of one test or two was still open. R11 answered it on 2026-12-24. 2.1.4 also listed the operations a primality test built on the integer crate would need from it; F3 is built on `prism-prime`'s own integers and takes the operand from this crate as little-endian bytes (**Read**: `prism-norm-equation/src/prime.rs`).
- 1.3's "Read by" cell for item 20 named Stage 3 as the stage of ours that would consume it. It says none.
- 3.11's O-3.4 ended "No probability of exhaustion is claimed", after both halves of the row. It says so of `passes`, 20,000 and 17, and gives `box` its label.
- The reader's test has one assertion more: the file's first lines are the two that name the shipped rows. Nothing else held them.

**The file is the generator's (Ran).** On the development machine: `python3 -B scripts/signer_constants.py --write` wrote six files and `git status` showed `shared.txt` alone as changed, in three lines: the first-lines comment, now two lines, and the label of 64. The script's check held ("6 files are what the script generates, at 5 sets; equal to the C reference at 3 and to sqisign-rs at 3"). `python3 -B scripts/ci/check_vectors_manifest.py --write` changed one line of `prism-vectors/data.sha256`: the file's SHA-256 goes from `e34d46758b0c9554485689132ce8e296b01639d68a2c8408a317669efd1f21f0` to `75934adba634ca5217806f6c6db9b296955445c5bd61831c138372a87c5b1cef`. No value changed: 32, 64, 17, 20,000.

**The operation-count records (Ran).** The digest of their sources, by the command of `scripts/op_counts.sh`, is `94a808463f291053393637e500bd94109367cf16423fe733af1f1e72858a82eb` at `deaf291` and at `fc08d44`, and the line `# Sources: sha256 …` of each of the three records is changed from `cd0a4943…` to it, in `deaf291` with the files that move it. No count changed: nothing the reporter runs is touched. The two hosted `op-counts` jobs' `--check` at the pushed head is the record that the rest of each file is what the script writes.

**The reader's test, green and red (Ran).** On a build machine, a clone at `fc08d44`, `cargo test -p prism-vectors --locked`:

| The file | Result |
| --- | --- |
| as committed | 26 passed, 0 failed |
| as committed, with the label of 64 as it was at `06b066d` | `the_shared_file_has_the_list_and_each_bound_under_its_label` fails, at the labels' assertion; 25 passed, 1 failed |
| as committed, with the first lines as they were at `06b066d` ("All are shipped to the signer.") | that test fails, at the new assertion; 25 passed, 1 failed |
| as committed again (`git checkout`, then `touch`) | 26 passed, 0 failed |

**Mutation: not dispatched again, for the reason of the entry of 2027-01-01 (Read).** These commits change `prism-vectors` (documentation, and a test), a script, data and documents. No hosted mutation job mutates `prism-vectors`, and no line of a crate they mutate has changed since the four comment lines of `9a0face`. The runs at `3ff2fdf` stand; their slowest shard is 44 min 10 s of the 80-minute limit.

**Gates (Ran).** On the development machine at the head that carries this entry: every `run` step of the `lint` job of `ci.yml` but the fetch of dependencies, the `hygiene` job's gates, the runner-boundary check and the trailer check over `origin/dev..HEAD`: all pass. The `test`, `op-counts`, `c-vectors` and `deny` jobs at the pushed head are hosted CI's to record.

Conclusion: the label of 64 says what 3.2 gives, an estimate under an assumption. Nothing says the native signer needs the 32 rounds, is shipped them, or has yet to decide on its test. What stays open is what the labels name: the probability that a call exhausts for `passes`, 20,000 and 17 (O-3.10, ledger O29), and a proof for `box`.

Who: Rick reviewed and ruled. The coding agent (Claude Code, `claude-fable-5-2`) made the changes, ran the checks and wrote this entry. Rick's review said a push with only these two changes needs no further review; the six items under "What changed beyond the review's list", and ledger C21 with them, are told to him.
