# Signer specification

Status: begun 2026-11-21, last brought into line with the code on 2026-11-28. Section 1 (the constants) is written, and its values are generated and committed (stage 1b, `scripts/signer_constants.py`, `prism-vectors/data/signer/`). Section 2.1 (the integers, stage 2a) is written and reviewed, and its crate, `prism-int`, exists. Sections 2.2 to 2.4 (the ideal layer, the reduction, the intersection: stages 2b to 2d) were written after their prototype code and are not reviewed; the table at the head of section 2 gives the state of each part, and 2.5 lists the checkers that are not yet on `dev`. Section 3 (stage 3: sampling, equivalent ideals, the norm equation) was written on 2026-12-24 as a functional specification under the ruling of that date (G8) and reviewed that day; its rulings R8 to R10 followed. Part 3b builds its number theory (3.3); part 3c builds the sampler (3.4) and the shortest equivalent ideal (2.4.2, 3.5.3). This is a research specification, not an adopted standard, and it makes no security claim.

## What this document is

It is the specification our signer is held to. It is written one layer at a time, and each layer's section is written and reviewed before that layer's code (ruling G3 below). A section says what each object is in mathematical terms, what fixes it uniquely, and how a wrong value would be caught. The code is then built to the section, and a difference between the two is a defect in one of them.

It is the signing-side companion of [VERIFIER_SPEC.md](VERIFIER_SPEC.md). That document fixes the protocol: the five primes, the challenge `s`, the degree `q = 2^(2e−5) − s²`, the bytes of a key and of a signature, and every refusal. This document does not restate them. A signer conforms when the verifier of that specification accepts what it emits, at all five sets, and when each section's defining properties hold.

The paper is ePrint 2026/443 (`docs/papers/2026-443_PRISM_with _salt.pdf`). Our protocol is its Section 5 variant, the prime-degree response of Algorithm 2 (`GenIsogenyStrong`), with the departures the ledger lists (D1 to D15). For key generation and for the subroutines beneath signing the paper gives a sketch (Sections 2.3 and 3.3) and defers to its reference [1], the SQIsign round-2 submission document, by algorithm number (4.1, 3.10, 2.1). That document is not in this repository. The SQIsign specification of 2026-09-01 (`docs/papers/sqisign-20260901.pdf`, called "the 3.0 specification" below) is, and where it defines an object this document cites it by its own numbers.

### Labels

Every statement of fact carries one of four labels. **Ran**: executed, with the output committed. For this section that means one of three commands unless another is named: `python3 scripts/signer_constants.py --check`, which regenerates every value at the five sets, compares it with the committed files and with both oracles, and tests each defining property; `python3 scripts/signer_constants.py --selftest`, which runs the rules at toy primes; and the test `prism-isogeny/tests/signer_constants.rs`. CI runs all three. **Read**: read in the pinned source or document at the place named, and checkable by reading it or by one `grep` or `diff` there. **Derived**: argued, not machine-checked. **Open**: not established.

Stage 1a wrote this section before any script existed and marked what it had computed by hand "Executed, not committed". Stage 1b committed a test for each such statement, and they are now **Ran**. The ledger keeps the earlier label where a row records what was true at the time.

### Rulings (Rick, 2026-11-21)

- **G1.** The signer is new layer crates beneath the front crate, one per mathematical layer, re-exported under `hazmat`. The front crate gains `SecretKey<S>`, key generation and `sign`. `prism-signer` becomes the reference oracle at cutover. Per-set signer constants are not in `prism-field`.
- **G2.** **Amended 2026-11-25.** Each new signer crate documents its public surface, obeys the dependency order and has a place in nightly mutation testing from its first commit. Signer crates forbid unsafe code, with one exception for the audited register barrier in `prism-ct-barrier` (section 0).
- **G3.** Specification first. Each stage's pull request opens with that layer's section of this document, reviewed before code is written.
- **G4.** Constant-time hardening is inside the beta gate. It is the last stage. There is no timeline for it or for anything else here.
- **G5.** The experiments on the second basis point (ledger O21) are their own part, directly after key generation and before signing.
- **G6.** Stage 1 opens with this section.
- **G7 (2026-11-25; amended 2026-12-24 by G8).** Before finalizing the Stage 2c reduction, establish constant-time feasibility under section 0. Since 2026-12-24 this no longer applies to the Stage 3 norm equation and ideal sampling, which are built functionally first. The timing procedure of section 0 stays, for Stage 2 and for the hardening stage. G4 remains the final full-signer hardening gate.
- **G8 (2026-12-24, "confirm the new (old) approach").** Build a working signer first, then harden it for constant time: the order of the rulings of 2026-11-21, where G4 puts hardening last. (1) Stages 3, 4 and 5 are built functionally: correct at all five sets and checked against the oracles, with variable-time code allowed. Their constant-time hardening is the last stage (G4). (2) The fixed-work norm-equation design (3.12) is input to the hardening stage and does not gate Stage 3 code. (3) Stage 2 stays constant-time, and its gates (the taint check, the assembly scan, the mutation jobs) stay on. (4) Guardrails: the signer stays behind the `signer` feature, off by default and labelled not constant-time, until G4 passes; and every place a secret leaves the secret type goes through the counted exits of 2.1.3, so that the hardening stage starts from a complete list (3.9). (5) The extension of the arithmetic mutation inventory (ledger O51) runs alongside the Stage 3 specification and does not gate Stage 3 code. G1, G2, G3 and G5 and the standing rule of Round 0 are unchanged.

Rulings on this section, the same day:

- **R1.** The secret ideal's first norm is the next prime after `2^(2·WIDTH_BITS)` at all five sets (1.7).
- **R2 (its labels are R22's).** The four bounds of the quaternion layer (32 primality rounds, a box of 64, 17 generator bits, 20,000 steps per generator) are the values at all five sets: starting values, fixed at the three reference primes for replay, provisional at `p324` and `p664`, gated on stage 3's measured failure rates.
- **R3.** The Montgomery model of a key (1.6) was to be looked at again when the work reached stage 3. **Ruled 2026-12-24 (R9):** it is looked at in Stage 4's section.

Rulings of 2026-12-24, after the review of section 3. They were given without numbers; R8 to R10 were assigned when they were recorded.

- **R8. No byte replay of the reference** ("yes, 1 works for me"). The production signer has no dependency on the reference. "Replay at `e − 2`" is dropped as a concept. Two test-only cross-checks are kept, at the three sets the reference builds for: the deterministic functions (the square root modulo a prime, Cornacchia) return the reference's values; and the reference's own norm-equation outputs pass our postconditions E1 to E6 (3.6), run with the exponent they were produced at. The end-to-end oracle is the verifier, in Stage 5: a signature verifies or it does not. Where R2 says its values are fixed at the three reference primes "for replay", that reason is gone; the values stay as starting values.
- **R9. The Montgomery model of a key is looked at in Stage 4's section** ("agree"). Ledger O28 stays open until then.
- **R10. The Stage 3 crate is `prism-norm-equation`**, re-exported as `hazmat::norm_equation` ("I actually like prism-norm-equation").
- **R11 (2026-12-24, on part 3b). `prism_prime::is_baillie_psw` is public** ("Also yes to making is_baillie_psw public"). There is one primality test in the workspace, and ledger O34 closes. It adds one function to `prism-prime`'s public surface, which the verifier re-exports.
- **R12 (2026-12-24, on part 3b). `prism-norm-equation` depends on `zeroize` at `prism-int`'s pin** ("It would be hard to create a cryptographic library without Zeroize, so I have no problem adding that"). Standing: a signer crate may take `zeroize` at the workspace's pin without a further ruling. Any other new dependency still needs one.

Rulings of 2026-12-25, on part 3c's first pull request (F7 and F9). They were given without numbers; R13 to R15 were assigned when they were recorded.

- **R13. `sha3` is a development dependency of `prism-norm-equation`**, at the workspace's pin, for the measurement example ("yes to all three"). Any other new dependency still needs a ruling.
- **R14. The test fixture's `declassify` stays as counted row 6 of 2.1.3.**
- **R15. The estate gate honours `repos:`**, in a pull request of its own. A rule whose `repos:` list excludes this repository is not required here; if such a file is present it must still be byte-identical to shekyl-core's; a rule with no `repos:` line stays required.

Ruling of 2026-12-25, on part 3c's second pull request (F8). It was given without a number; R16 was assigned when it was recorded.

- **R16. F8 tests the guard on the class before it draws.** Before any draw F8 tests `F22² ≤ 65,536·p` on the input's form, the constant taken from the place admission takes it. A class that fails returns an error variant of its own, neither `Exhausted` nor `Invariant`, with no byte drawn from the source. After the test passes, a refusal by admission of an offered candidate is an `Invariant` with its own name and the call ends; the count of refusals by admission goes. Key generation (Stage 5) answers the error by drawing a new ideal of norm `D`, under a cap its section sets.

- **R17 (Rick, 2026-12-26).** Stage 5 key generation and signing take their prime and bounds from the parameter set. F8 keeps its signature. F10 takes the prime in the same way as F8.
- **R18 (Rick, 2026-12-30; who measures is R20's).** The independent isogeny review reviews the per-key signing discard rate (O4) and the paired comparison with the reference conditions (O-3.3). Both are open conditions of any release until it has. Who makes the two measurements is R20's.
- **R19 (Rick, 2026-12-30).** F10 tests the step-2 drop before forming the signed target. Only kept passes form `m` and contribute to the count of `m ≤ 0`. A dropped pass counts once toward its existing pass budgets.
- **R20 (Rick, 2026-12-31).** Part 3d makes both measurements itself: the per-key signing discard rate (O4) and the paired run with the reference's conditions (O-3.3), beside its measurements pooled across calls. The independent isogeny review reviews them, and O4 and O-3.3 stay open as conditions of any release until it has. A measured rate is not a bound, and not a proof that refusals are independent of the key.
- **R21 (Rick, 2027-01-01).** Neither refusal on the sum `M` becomes a step of 3.6: not the reference's refusal of `M ≡ 0` modulo 8, and not the refusal 3.6 derives, which adds `M ≡ 0` modulo 4 on an even `n`. O-3.3 stays open for the independent isogeny review (R18), and the hardening stage revisits the question.
- **R22 (Rick, 2027-01-01; amends R2).** On the cap `passes`, a generator's 20,000 steps and the 17 generator bits, R2's "provisional" is replaced at all five sets by: kept; measured workable (2027-01-01); exhaustion probability not established (O-3.10, ledger O29). **Amended by Rick, 2027-01-01,** for R2's other two bounds; the words on 64 are his of 2027-01-02. The box of 64: kept; measured workable at all five sets (2026-12-25, part 3c); exhaustion estimated under 3.2's assumption, not proved. The 32 primality rounds: not used by the native signer (F3 is the deterministic test), and not provisional; the row stays in `shared.txt` as the reference's constant. The generated file `shared.txt` has these labels in place of its line `provisional_at`, with its generator, its digest and its reader's documentation and test (1.8).
- **R23 (Rick, 2027-01-01).** The resolution of the per-key discard rate stands: 256 draws for each of 32 keys a set. No rerun.
- **R24 (Rick, 2027-01-01).** The test of the cap `passes` before step 1 in F10's generator stays. Its comment says that `search` does not reach its refusal, and why.

Standing from Round 0 (2026-11-14): we are not transcribing the C; other code bases are oracles for values and not sources of structure; five sets, one algorithm.

### The layers, in the order they are built

| Stage | Layer | Section here |
| --- | --- | --- |
| 1 | The constants: what each is (1a, this section) and the generator that produces them (1b) | 1 |
| 2 | Integers and the quaternion algebra: the integers (2a), the ideal layer (2b), the reduction of a Gaussian pair (2c), the intersection and the equivalent ideal (2d) | 2.1 integers: reviewed, built. 2.2 ideals, 2.3 reduction, 2.4 intersection: written 2026-11-28 after their prototypes, not reviewed; the shortest-equivalent step of 2.4.2 is built in part 3c as F9 (3.5.3). The table at the head of section 2 has each part. |
| 3 | Cornacchia; the norm equation of the ideal-to-isogeny translation; sampling an ideal of prime norm, with the equivalent prime-norm ideal for key generation. No step that represents an integer by the order's norm form (1.2) | 3: written 2026-12-24 as a functional specification (G8), reviewed the same day. Parts 3b (number theory), 3c (sampling and equivalent ideals), 3d (the norm equation). The fixed-work design round of 2026-12-01 is 3.12, input to hardening |
| 4 | Ideal to isogeny: first the engine's forward chain as the signer needs it (1.9), then the starting curve, its basis, the action of its endomorphisms, and the translation | to be written |
| 5 | Key generation and signing | to be written |
| last | Constant-time hardening (G4) of stages 3 to 5 (G8). Its inputs so far: the inventory of 3.9 and the fixed-work design of 3.12 | to be written |

The table of 1.3 names the stage that consumes each constant by these numbers. The plan of 2026-11-21 divides the stages further; section 1 does not use the finer names, and section 2 does (2a to 2d).

## 0. Constant-time feasibility before algorithm selection

Under G3, the Stage 2c design review must establish the following for the algorithm it intends to implement. Until 2026-12-24 this sentence also named the Stage 3 design review; by G8 the Stage 3 norm equation and ideal sampling are built functionally first, and these three obligations fall on them at the hardening stage (G4), which starts from the inventory of 3.9.

- Identify which operands, addresses, loop counts, retries and failures depend on a key or a derived ideal. Review each exit from a secret type in the PR introducing it, including its downstream uses and the information conveyed by failure (2.1.3). Test logs may expose counts and intermediate invariants on synthetic fixtures only when the recorded values are safe to disclose.
- Derive a public bound for each loop and for every intermediate at each of the five sets. For reduction, prove completion under the actual rounding rule and the input bounds enforced by key generation and import (Q4/Q5). For a randomized search, give a separate bound on exhausting the fixed schedule. A fixed instruction count alone says nothing about the probability of returning a result.
- Give the estimated cost at all five sets and measure the candidate on representative hardware, including the P500 deployment floor, before accepting its cost. Record the toolchain, build settings, input class and oracle. G4 still covers the integrated signer's timing, failure behavior and erasure (O6).

### Stage 2c reduction and the G2 exception

Fixed-schedule Gaussian-integer Lagrange reduction with exact quotients is the correctness baseline, and it defines the oracle. A quotient clamped to 64 bits fails on a valid ideal, and a sticky error on saturation would leave a secret-dependent failure; 2.3 states the counterexample. The candidate is exp64 (2.3), which the prototype implements. **Open (O33):** adequate width and progress on every admitted input, as a reviewed statement with its checker on `dev`. 2.3 states the widths and the progress lemmas and gives the standing of each. [Q5 proof and counterexample](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/q5-width-proof/REPORT.md)

The exception permits one dependency-free `no_std` crate with a safe value/mask API. Its only locally allowed unsafe operation is the register identity in `value_barrier_u64`, using one general-purpose input/output register on x86-64 and AArch64. The crate denies unsafe code elsewhere. Its implementation PR must pin this boundary in the workspace lint check, including a failing test for a second unsafe site. The existing benchmark counter has its own exception. Signing on an unaudited architecture must fail at build time. Verifier-only builds must remain portable, with the existing s390x big-endian verifier tests still executing. Since 2026-11-29 the crate is canonical in shekyl-core as `rust/shekyl-ct-barrier`; this repository's `src/lib.rs`, `AUDIT.md` and `LICENSE` are a hash-checked copy of it (`lint` and the nightly `ct-barrier-copy` job), and `Cargo.toml` stays this repository's own. [Crate audit](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/ct-barrier-policy/prism-ct-barrier/AUDIT.md)

**Read:** in the research reduction on Rust 1.97.1 the isolated barrier passed four build configurations on each supported architecture. On x86-64 the observed timing maxima were |t| = 2.18 at P248 and 1.80 at P500. The ARM64 traces were collected under QEMU. The implementation PR must integrate release assembly inspection, control-flow trace comparisons on both architectures, and x86-64 Valgrind secret-branch/address checks with a known-leaky control. Exercise the consuming operations, especially a shift by a secret amount. Repeat on toolchain, barrier, consumer or code-generation changes. Review shift-count and other instruction-latency findings on the target CPU. Require native timing evidence on each architecture before accepting its timing claim, by the timing procedure below. [Barrier experiment](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/ct-barrier-policy/REPORT.md)

### The timing procedure (G7)

This is the test procedure for timing evidence under G7. It replaces the paired-t contrast of `docs/benchmarks/stage2c/README.md` as the rule; that record stays as data. It was adopted after the review of 2026-11-27, which made three changes to the first draft: a persistent candidate fails the gate until it is explained; a pass must meet a stated largest resolution, measured in the same session; and a class of a fixed secret against random secrets is added. The P248 harness is the `prism-ideal` example `stage2c`. Statistics extraction and the archived campaign are on `research`. The verdict checker is `scripts/g7_verdict.py` (D15 of 2.5). [Rule as run](https://github.com/Shekyl-Foundation/shekyl-prism/blob/1cc5d2650cb017ddf2bab7587b404b58db05f8c8/research/g7-rtlf/RULE-v2.md) · [The run that set the resolutions](https://github.com/Shekyl-Foundation/shekyl-prism/blob/1cc5d2650cb017ddf2bab7587b404b58db05f8c8/research/g7-rtlf/REPORT-v2.md)

**Timing is supporting evidence.** The primary evidence for G7 is structural: identical control-flow traces across the public corpus, the secret-dependent branch and address checks, the taint run, and the assembly scan of the release code. A timing result can add an objection or state a resolution. It cannot close G7, and a timing pass never stands in for a structural check that failed or was not run.

**A run** is a set of fresh process launches of one binary on one machine and core. It is void, and not a pass, unless all of these hold:

1. Every arm goes through the same code before the timed call, and every arm's input is written into one persistent buffer, so the data address is the same across arms.
2. A *null arm*, the reference timed against a copy of itself, runs in the same shuffled rounds as the real arms.
3. Each process shuffles the fixtures with a logged seed, and the first becomes its reference. Arms and phases are timed in a fresh random order every round.
4. At least three fresh processes of at least 4,096 rounds each. The counts and seeds are fixed before the run, and nothing is added after looking, except the re-run below.
5. Every process runs the injected-delay control below.
6. A process whose null arm is flagged is void and is replaced, and the replacement is reported. No comparison is made across processes.

**Flags.** A contrast is flagged in a process when either test flags it: the RTLF decile test at α = 0.01 with a flagged difference of at least three timer ticks, or a Welch t above 4.5 in magnitude. The contrasts are, for each phase: each fixture against the pooled other fixtures; and the fixed secret against random secrets.

**The fixed secret against random secrets.** Besides the fixtures, every process times one fixed key against a fresh random admitted key for every measurement, drawn from a pool generated offline and copied in outside the timed region. Every pool key is checked to pass admission and reduction. This covers key values the chosen fixtures do not.

**Resolution.** Each process times copies of the reference with a known delay added inside the timed interval, at three levels a phase. The three nominal delays establish the order of the controls. At the selected level, report the largest measured median shift (delayed minus reference) among the valid processes. Each must measure a positive delay. A pass is a statement about that resolution and no finer, and each phase has a stated largest resolution a session must meet:

| Phase | Largest resolution for a pass |
| --- | ---: |
| The reducer's constructor (`Basis::from_intersection`) and its drop | 0.25 µs |
| The three Hermitian products | 0.25 µs |
| The full path: that constructor and the reduction | 2.0 µs |
| Key admission (`GuardedIdeal::admit`) and its drop | Open pending floor-device calibration |

**Measured**: these were set on the floor device (a Raspberry Pi 4, Cortex-A72) at P248, generic class, three processes of 8,192 rounds, null arm clean in all three. The lowest injected level was detected every time, so they are upper bounds on what the instrument resolves. They are stated for that set, class and board only; another set, the guarded class or another board states its own before it can pass. The t-test never sets a resolution: it did not reach the control at these levels.

**First-run verdicts.** Apply the first matching row to each planned pooled-fixture and fixed-key contrast. A flagged null in any phase voids the entire process. Check every record, including those of void launches, before using any verdict.

| Row | Condition | Result |
| ---: | --- | --- |
| 0 | A planned record, arm or control is missing, the replacement cap is exceeded, the plan is not three or four processes, or fewer than the planned valid processes completed | Refuse the run and issue no verdicts |
| 1 | Both tests flag in at least two processes that agree in sign | Leak |
| 2 | Either test flags in at least two processes that agree, or both tests flag in one process | Candidate |
| 3 | Any remaining flag | Noise |
| 4 | No flag and the phase has a resolution `r` within its largest, including equality | Pass at `r` |
| 5 | No flag and the resolution is undefined or exceeds its largest | Inconclusive |

**Reviewer's clarifications, confirmed by Rick, 2026-11-28.**

1. Two flagged processes that agree suffice, even if a third disagrees. Noise is the remaining flag pattern with no agreeing pair after testing for a single-process candidate.
2. Use the sign of the median difference. When it is zero, use the sign of the mean. When both are zero, that flag agrees with either sign.
3. Select the lowest control level that the decile test flags there and at every higher level in every valid process. A higher miss above a detection in any one process leaves the phase without a resolution. The largest permitted resolution still applies.
4. Report **Not reproduced** when a re-run gives Pass or Noise on the original contrast and the phase meets its resolution limit. This retires the candidate.
5. A re-run that is itself a candidate on the same contrast stays a **Candidate**, unless it meets the persistence rule below.
6. Retiring a candidate requires a defined re-run resolution at or below the limit for that phase. An Inconclusive result, or Noise with inadequate resolution, keeps the candidate open for another re-run.

**Candidate re-run.** Use three fresh valid processes with new seeds and four times the rounds. Apply the same table to the re-run. A re-run meeting row 1 is a leak in its own right. A different contrast that first becomes a candidate or a leak during the repeat takes that result, and a new candidate needs its own follow-up. For the contrast that was the candidate, the directions that qualified it are the ones its first-run row used: an agreeing pair's direction, or, when the candidate is one process flagged by both tests, that process's direction. A sign of zero qualified both directions. Two re-run processes that support one of those directions make a **persistent leak**. Otherwise a re-run candidate stays a **Candidate**. A pass or noise with adequate resolution is **Not reproduced** and retires the candidate. If the phase resolution is undefined or exceeds its limit, an inconclusive or noisy re-run leaves the verdict **Candidate**. The gate stays open for every remaining candidate. Run the original candidate again with fresh processes and seeds. A leak fails the gate until explained by a demonstrated mechanism, a control that moves the effect, and a clean repeat. "The t-test does not see it" and "it is small" are not explanations.

**Checker input and output.** Supply one JSON file to `python3 scripts/g7_verdict.py RUN.json`. Add `--rerun SECOND.json` for a candidate. Fix the configuration before collecting data and retain its digest with the plan. The checker emits its SHA-256 over compact ASCII-escaped JSON with sorted object keys and the original array order.

- `config` holds the positive `tick_ns`, `planned` valid process count, `rounds`, `replacement_cap`, ordered string `seeds` for the launches and reserves, fixture names in `fixtures`, and a `phases` object. Each phase supplies three increasing nominal integer delays in `levels_ns` and its `largest_ns`. `planned` is three or four: those are the populations the exhaustive comparison covers, and any other plan is refused until that comparison includes it.
- `processes` lists launches in order with unique `id`, `seed`, chosen fixture `reference` and a list of whole-process `records`. Every record has `phase`, `kind`, `arm`, boolean `rtlf` at α = 0.01, `flagged_ns` (largest absolute difference among flagged deciles, zero when none), signed Welch `t`, signed `median_ns` and `mean_ns`, and paired round `count`.
- Per phase, supply one `pooled` record per fixture against the others, one `keys` record named `fixed-random` (fixed minus random), a `null` named for the reference, a `delay` named by each nominal nanosecond value as a string, and one `reference` per other fixture against the chosen reference. Differences use arm minus comparator.
- The JSON report gives process validity, phase resolutions in nanoseconds, the verdict for each planned contrast and the informational reference comparisons. Exit 2 refuses the input, or reports that the checker itself failed, and the only field is `refused`: no verdicts and no process list. Exit 1 signals a leak, a persistent leak, a candidate, or an inconclusive contrast. Exit 0 completes the observation. The self-test is `python3 -B scripts/ci/test_g7_verdict.py`.

A fixture or key contrast that is a leak in any phase fails G7's timing. The controls are constant delays; a leak that moves a few calls in a hundred has another shape, the decile test is less sensitive to it, and the structural checks remain primary for it.

**Where it has been run. Measured**: P248, generic class, on the floor device: no candidate in the reducer's constructor, the Hermitian products or the full path; no flag for the fixed secret against random secrets; null arm clean in all three processes. Two of the three processes drew the same permutation, so the run has two distinct layouts and not three. The guarded class has no key generator in the harness and has fixtures only. No other set and no x86-64 run exists under this procedure.

**What that run is not** (the review of 2026-11-28).

- **Historical runV2.** The archived `adm` phase timed the reducer constructor and its drop. The example now names it `reducer_constructor`. Its separate `admission` phase times the eleven checks of 2.2.3 and drops the result. No floor-device admission measurement exists.
- **Scope of the checker.** The pinned R reference computes the decile test and the research extractor supplies the other statistics. The checker consumes these records. It cannot establish that the plan preceded collection, the machine was quiet, the inputs shared a buffer, the launches were independent or the harness timed the specified operation. The runV2 replay is a historical observation. Admission timing citations await the authorized floor-device measurement in O46.
- **A pass at `r` describes a session.** It is the observation that no planned contrast flagged while a constant delay of that size was detected in every process. It is not a bound excluding timing differences of size `r`, and three detections in three processes give little confidence about a fourth.
- Replaced void processes are a selection. Their number is stated and capped before the run.

### Stage 3 norm equation (O29) — decisions for the hardening stage since 2026-12-24 (G8); no longer a gate on Stage 3 code

Until 2026-12-24 this subsection said that Stage 3 opens with a design round and no code, reviewed before the first line of stage 3 is written (G3, G7). G8 replaced that: the functional Stage 3 is specified in 3.1 to 3.11 and is built before hardening. The decisions below stand as follows. The target exponent is in force now (3.6). The other three rows describe the hardened design, are the starting point of 3.12, and bind the functional stage only where 3.6 says so.

| Decision | Design and acceptance evidence |
| --- | --- |
| Target exponent | Design the native signer for `e`. The pinned reference stays as a test-only source of values at the three sets it builds for, with no byte replay of it (**ruled 2026-12-24, R8**): its square roots and Cornacchia values are compared, and its norm-equation outputs, produced at `e − 2`, are passed through our postconditions at that exponent. Test ideal equivalence where claimed and key/signature acceptance at all five sets; the end-to-end oracle is the verifier. **Read:** changing the exponent gave 300 successful keygen/sign/verify trials across the three C sets and changed every sampled key and signature. P324 and P664 still need native acceptance evidence. |
| Theta postcondition | Keep the square-root chain and the theta check that supplies odd `d1`. Apply the check as a mask. Include the transformed case's one-step-shorter chain in Stage 4's fixed-schedule design. Removing the check caused the reference to abort in most trials. |
| Even norms | Use the two-stage Qlapoti search for both parities, with a fixed generator pool and oblivious compaction. For the faster Qlapoty alternative, investigate a bounded conversion to an equivalent odd-norm ideal first. Adoption requires a proof of equivalence, width and completion for all accepted inputs, including its stuck first-loop cases. Secret parity must not select a visible path. |
| Failure budget | Use at most 2⁻⁶⁴ per complete norm-equation invocation as the design target. Budget jointly for small norms, pool exhaustion, correlated generator blocks and all other capped stages. State how the bound depends on the key, and compose it across invocations in keygen and signing. Final acceptance needs justified distributional bounds and measured cost. |

**Read:** at P500 the model prices two-stage Qlapoti at `e` at 88.6 times the reference mean work at `e − 2` for the 2⁻⁶⁴ target. The 35.2 figure for Qlapoty covers odd norms only and excludes unsuccessful first-loop searches. **Open:** those estimates extrapolate from simulated ideals. O29 stays open until Stage 3 supports its failure budget and measures its implementation at all five sets. [Norm-equation experiments and C trials](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/qlapoti-redesign/REPORT.md)

## 1. The constants

### 1.1 What was read

- **The reference.** `external/PRISM_v2` at `87fad7d`: the generated files of `src/precomp/ref/lvl1`, `lvl3` and `lvl5` (the reference's names for `p248`, `p376` and `p500`), and the code that reads them, followed from `protocols_keygen` (`src/signature/ref/lvlx/keygen.c`) and `protocols_sign` (`sign.c`) down. Its build file names eight Sage scripts under `scripts/precomp/` that produce these files. That directory is not in the tree (**Read**).
- **Our research signer.** `scripts/c/export_s5_vectors.c`, the program `scripts/export_s5_vectors.sh` builds on the patched reference and the committed salted vectors are regenerated through. It is the only existing implementation of *our* signing path, and it differs from the reference's: see 1.2.
- **`sqisign-rs`.** <https://github.com/anchorageoss/sqisign-rs> at `7a4a01b`, its generator `tools/gen-precomp` and the constant files that generator wrote. It is an implementation of SQIsign 3.0 at `p324`, `p500` and `p664`, and not of PRISM. Its sources point at a `PRECOMP.md` for the derivations; no file of that name is in its tree at that commit.
- **The 3.0 specification**, Section 4.7 (Tables 8 and 9), Section 9.3 and Appendix B (Algorithms B.1 to B.3).

### 1.2 Two signing paths, and which one is ours

The reference signs salt-PRISM (the paper's Section 6): the response ideal has norm `q(2^a − q)` for an `a`-bit prime `q`, a composite norm. Our protocol signs the Section 5 variant: the response ideal has the prime norm `q = 2^(2e−5) − s²`. Below the protocol the two walk different code, and that decides which constants our signer needs. (**Read**; each function is in the reference at the pin.)

| Step | Reference key generation | Reference signing | Our signing (the exporter) |
| --- | --- | --- | --- |
| A random left ideal of the maximal order with a given norm (`quat_sampling_random_ideal_O0_given_norm`) | prime norm: a random trace-zero element and a square root modulo the norm | composite norm: an element of norm `(cofactor)·(norm)` from `quat_represent_integer` | prime norm, as in key generation |
| An equivalent ideal of small prime norm (`quat_lideal_prime_norm_reduced_equivalent`) | yes | no | no |
| Intersection with the secret ideal (`quat_lideal_inter`) | no | yes | yes |
| Ideal to isogeny (`dim2id2iso_arbitrary_isogeny_evaluation`: the norm equation `quat_qlapoti`, the action of an endomorphism on the starting basis, a dimension-two chain from `E0 × E0` with a random Montgomery model of the codomain) | yes | yes | yes |
| The deterministic basis of the codomain and a change-of-basis matrix | yes | yes | yes |

So `quat_represent_integer` is on the reference's signing path only. It is not reached in key generation, and it is not reached in our signing. Three functions that read generated constants have no caller in the library at all: the two translations between a kernel and an ideal (`id2iso_ideal_to_kernel_dlogs_even`, `id2iso_kernel_dlogs_to_ideal_even`) and `fixed_degree_isogeny_and_eval`. A fourth, `find_uv`, is declared and never defined. (**Read**: `grep` over `src`, tests and benchmarks excluded.)

One fact about the reference's signing is recorded because the constant table shows it: `protocols_sign` passes the challenge degree `q` itself where the sampling function expects a precomputed prime cofactor, so it represents `q · q(2^a − q)`, and the precomputed cofactor (item 19) is read by nothing but two benchmarks. Whether that changes the distribution of the reference's responses is **Open** (ledger O30) and is not on our path.

### 1.3 The inventory

An **item** is one numbered row below: one named constant of the generated files (a preprocessor constant, an exported symbol, a field of the two generated structures, a line of `prism_parameters.txt`), or a few names that are one object (the three fields of item 14, the two symbols of item 16, item 38 with its bit length). There are 62. The three reference sets have the same 62 items in the same structure; the only structural fact that varies is the number of machine words (**Read**: the nine headers and six sources compared file by file).

Columns:

- **Value** (third and fourth tables, whose items are small numbers): at `p248` / `p376` / `p500`; one value where the three agree. In the other tables a value that fits is in the first cell.
- **Class**: **Det** (determined by the prime alone), **Conv** (determined once a stated convention is fixed; the convention is in 1.4), **Tun** (a bound or count someone chose; what it trades is in 1.5), **Fmt** (a size or layout of the reference's own encodings).
- **Read by**: the reference function that reads it. `K` reference key generation, `S` reference signing, `S5` our signing; "nothing" means no reader on any of the three. Then the stage of ours that would consume it.
- **Needed**: **Yes**; **No** with the reason; **Has** (the verifier's crates already hold it, at the place named); **Open** (a design question decides).
- **Bytes**: what a different *valid* choice would change. **public** (a byte of a key or signature), **secret** (the secret key's bytes only), **path** (neither), **none** (there is no other valid choice). **+draws** marks an item that changes how many random values are consumed or in what order; a replay test that compares bytes with the reference under one seed depends on every such item, whatever its class. All entries in this column are **Derived** unless marked.
- **Oracle**: where a value to compare with exists. `C`: the reference, at `p248`, `p376`, `p500`. `R`: `sqisign-rs`, at `p324`, `p500`, `p664`, with the name it emits.
- **Property**: a test that catches a wrong value with no oracle.

#### `e0_basis` and `endomorphism_action`

| # | Item | What it is | Class | Read by | Needed | Bytes | Oracle | Property |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1, 2 | `BASIS_E0_PX`, `BASIS_E0_QX` | `x(P0)` and `x(Q0)` of the starting basis (item 4), a second copy. | Conv | The deterministic-basis routine, only when the curve it is given is `E0` (`ec_basis_E0_2f`). | **No**, as separate data: equal to item 4 at all three sets (**Ran**). A key is never `E0` (the verifier refuses `A = 0`, D10). A response curve is `E0` only with negligible probability; what the signer does then is for stage 5's section. | none | as item 4 | as item 4 |
| 3 | `curve` | The starting curve `E0: y² = x³ + x` over `F_{p²}`, `j = 1728`, Montgomery coefficient 0, with `(A + 2)/4 = 1/2` stored beside it. | Det | `K`, `S`, `S5`: ideal to isogeny. Stage 4. | **Yes**, as a definition. No generated data. | none | `C` (**Ran**: `A = 0` at all three) | Supersingular: `p ≡ 3 (mod 4)`. |
| 4 | `basis_even` | `(P0, Q0)`, a basis of `E0[2^e]`, as `x(P0)`, `x(Q0)`, `x(P0 − Q0)`. The paper fixes "a basis" and no rule (Section 3.3); the rule is Algorithm B.1 of the 3.0 specification (1.4.1). | Conv | `K`, `S`, `S5`: the kernel of the chain and the points pushed through it (`dim2id2iso_ideal_to_isogeny_clapotis`). Stage 4. | **Yes** | secret (the matrix of the secret key is written in it); a signature does not depend on it (1.6). | `C`; `R` `E0_BASIS_PX`, `E0_BASIS_QX`, `E0_BASIS_PMQX`. Same points; the reference stores Montgomery-form machine words, `sqisign-rs` canonical little-endian bytes. Equal at `p500`, all three coordinates (**Ran**). | Both points on `E0`, of order exactly `2^e`; `[2^(e−1)]P0 ≠ [2^(e−1)]Q0`; `[2^(e−1)]Q0 = (0, 0)`; the third coordinate is of `P0 − Q0` and not of `P0 + Q0`; and the rule of 1.4.1 run again gives the same points. |
| 5 | `action_i` | The matrix modulo `2^e` of `i: (x, y) ↦ (−x, i·y)` on `(P0, Q0)`: column one is the coordinates of `i(P0)`, column two of `i(Q0)`. | Det, given item 4 and 1.4.2 | Only a function with no caller. | **No** as shipped data. The generator computes it: items 8 to 10 are tested against it. | none | `C`; `R` `ACTION_I`, same layout, equal at `p500` (**Ran**) | `M² = −1`; trace 0, determinant 1; and on points: `[M₁₁]P0 + [M₂₁]Q0 = i(P0)`, likewise for `Q0`. |
| 6 | `action_j` | The matrix of the Frobenius `π: (x, y) ↦ (x^p, y^p)`. | Det, as item 5 | Only a function with no caller. | **No**, as item 5 | none | `C`; `R` `ACTION_J`, equal at `p500` (**Ran**) | `M² = −p`; trace 0, determinant `p`; and on points. |
| 7 | `action_k` | The matrix of `k = i∘π`. | Det | Nothing. | **No** | none | `C`; `R` `ACTION_K`, equal at `p500` (**Ran**) | `M_k = M_i·M_j = −M_j·M_i`. |
| 8 | `action_gen2` | The matrix of the second generator of the maximal order (item 13), which is `i`. | Det | `K`, `S`, `S5`: `endomorphism_application_even_basis`. Stage 4. | **Yes** | none | `C`; `R` `ACTION_GEN2`, equal at `p500` (**Ran**) | Equal to item 5. |
| 9 | `action_gen3` | The matrix of `(i + π)/2`. The endomorphism `i + π` kills `E0[2]`, so it is twice another one. | Det | as item 8 | **Yes** | none | `C`; `R` `ACTION_GEN3`, equal at `p500` (**Ran**) | On points, with a half of each basis point (1.4.3). The identities `2M = M_i + M_j`, `M² = −(p+1)/4`, trace 0 and determinant `(p+1)/4` are necessary and **not sufficient**: 4 of the 16 matrices that differ from the true one only in the top bit of each entry pass all of them, for this item and for item 10, at each of the five sets (**Ran**); the test on points refuses the three wrong ones, and so does the comparison with an oracle. |
| 10 | `action_gen4` | The matrix of `(1 + k)/2`. | Det | as item 8 | **Yes** | none | `C`; `R` `ACTION_GEN4`, equal at `p500` (**Ran**) | On points, as item 9. Necessary: `2M = 1 + M_k`, trace 1, determinant `(p+1)/4`, `M_i·M₉ = M − 1`. |
| 11 | `NUM_ALTERNATE_STARTING_CURVES` | The number of further curves with known endomorphism ring: 0. | Tun | Nothing. | **No.** One starting curve; the reference's code is written for several and is built with one. | — | `C` | — |

#### `quaternion_data`

| # | Item | What it is | Class | Read by | Needed | Bytes | Oracle | Property |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 12 | `QUATALG_PINFTY` | The quaternion algebra over `Q` ramified at `p` and infinity, with `i² = −1`, `j² = −p`, `k = ij`. The stored datum is `p`. | Det | `K`, `S`, `S5`: every norm and product. Stage 2. | **Yes**; the datum is the prime, which `prism-field` defines. | none | `C` (**Ran**: the stored integer is `f·2^e − 1` at all three) | `p ≡ 3 (mod 4)`, so the algebra `(−1, −p)` is ramified exactly at `p` and infinity. |
| 13 | `EXTREMAL_ORDERS[0].order` | The maximal order `O0` with basis `1, i, (i+j)/2, (1+k)/2`, stored as a `4×4` integer matrix over the denominator 2. It is the endomorphism ring of `E0` under `i ↦ i`, `j ↦ π`. | Conv: the order is determined; the basis and its order are a choice. | `K`, `S`, `S5`: creating ideals, and writing an endomorphism in this basis before items 8 to 10 are applied. Stage 2. | **Yes** | secret (an ideal's coordinates), given the choice of basis; path otherwise | `C`, identical at the three sets (**Ran**); `R` `O0_BASIS_NUM`, `O0_DENOM`, written by hand there and not generated, same four elements, rows where the reference has columns. | Closed under multiplication, contains 1, and discriminant `p²` (reduced discriminant `p`), which makes it maximal. |
| 14 | `EXTREMAL_ORDERS[0].z`, `.t`, `.q` | `z = i`, `t = j`, `q = 1`: an element generating the quadratic suborder `Z[i]`, an element of norm `p` orthogonal to it, and the norm form's coefficient. | Det | `S` (`quat_represent_integer`) and a function with no caller. Not `K`, not `S5`. | **No**: our path does not represent integers (1.2). **Yes** if a later stage adds a step that does; that stage's section says so. | — | `C` | `z² = −q`, `t² = −p`, `zt = −tz`. |
| 15 | `NUM_ALTERNATE_EXTREMAL_ORDERS` | 0. | Tun | Tests only. | **No** | — | `C` | — |
| 16 | `CONNECTING_IDEALS`, `CONJUGATING_ELEMENTS` | For each alternate order, an ideal connecting it to `O0` and an element conjugating one to the other. With no alternate order: `O0` itself, and 1. | Det, for the trivial case | Nothing. | **No** | — | `C` (**Ran**: the unit ideal and 1 at all three) | — |
| 17 | `QUAT_small_primes_where_neg_q_square` | 2 and the first 100 primes that are 1 modulo 4: the small primes modulo which `−1` is a square (2, 5, 13, …, 1237). | Conv (1.4.4); its length is item 23 | `K`, `S`, `S5`: the sum-of-two-squares step of the norm equation (`ibz_cornacchia_extended`). Stage 3. | **Yes** | path, +draws | `C`, identical at the three sets, and equal element for element to the list as defined (**Ran**). Not prime-dependent. | Each entry is prime, and is 2 or 1 modulo 4; the list is increasing and misses no such prime below its last. |
| 18 | `QUAT_prods_of_bad_primes` | The product of the 102 primes that are 3 modulo 4 and below 1237: primes that cannot divide a sum of two coprime squares. | Conv | Nothing: the parameters the library builds pass 1 in its place. | **No** | — | `C` (**Ran**: it factors as exactly those 102 primes, the same integer at all three) | — |
| 19 | `QUAT_prime_cofactor` | A prime for the composite-norm sampling: the next prime after `2^⌈log₂ p⌉`. `2^251 + 65`, `2^383 + 369`, `2^505 + 51`. | Conv | Two benchmarks. Not `S`: see 1.2. | **No** | — | `C` (**Ran**: each is that next prime). `R` has `RI_COFACTOR_LE`, by another rule (Algorithm B.3) and for another protocol; not comparable. | Prime. |

#### `quaternion_constants`

| # | Item | Value | What it is | Class | Read by | Needed | Bytes | Oracle | Property |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 20 | `QUAT_primality_num_iter` | 32 | Rounds of the probabilistic primality test inside the quaternion layer. | Tun | `K`: the reduced ideal's norm. `K`, `S`, `S5`: the norm equation. `S`: `quat_represent_integer`. No stage of ours. | **No**: the native signer's test is F3, which is deterministic and has no rounds (3.3). `shared.txt` has the row as the reference's constant (1.8). | path; +draws through a changed verdict only | `C`. `R` has `PRIMALITY_NUM_ITER = ⌈λ/2⌉` (64, 96, 128), a different value at the shared prime (96). | — |
| 21 | `QUAT_repres_bound_input` | 20 / 21 / 21 | Bits by which a dimension-two length exceeds `log₂ p − log₂ u` in the fixed-degree isogeny. | Tun | Only a function with no caller. | **No** | — | `C`. No rule for 20, 21, 21 was looked for. | — |
| 22 | `QUAT_equiv_bound_coeff` | 64 | Half-width of the box of coefficients, on a reduced basis, searched for an equivalent ideal of prime norm; the search gives up after `(2·64 + 1)⁴` draws. | Tun | `K` only (`quat_lideal_prime_norm_reduced_equivalent`). Stage 3. | **Yes** | secret (which representative of the class the secret key holds), +draws | `C`. `R` has `EQUIV_BOUND_COEFF` by Algorithm B.2 (15, 19, 22), a different value at the shared prime (19). | — |
| 23 | `QUAT_good_prime_lists_length` | 101 | The length of item 17. `primes_per_order` of `prism_parameters.txt` is its source. | Tun | as item 17 | **Yes** | path, +draws | `C` | Equal to the length of item 17. |
| 24 | `QUAT_qlapoti_gen_bound_bits` | 17 | Bit length of the random coefficients from which a generator `α` of the ideal is drawn, on a reduced basis. | Tun | `K`, `S`, `S5`: `quat_qlapoti`. Stage 3. | **Yes** | path, +draws | `C`. `R` has none: its norm equation is the 3.0 specification's, a different algorithm whose bounds are computed from the ideal. | — |
| 25 | `QUAT_qlapoti_used_power_of_two` | 246 / 374 / 498 | The exponent of the power of two the two equivalent ideals' norms sum to, and the length of the translation's chain: `e − 2`. The length is one less when the norm equation returns its transformed case. The paper says only that the exponent is at most the 2-valuation of `p + 1` (Section 2.3, equation 2). The 3.0 specification sets `f − 2` in its notation "for technical reasons related to 2-dimensional isogeny computations" (its Section 4.6), and its chain takes kernel points of order `2^(length+2)` (Section 4.5.4). The pinned reference calls the translation's chain *without* that extra torsion, on a kernel of order exactly `2^(e−2)`. This row records the pinned reference value for replay. Section 0 selects `e` for the native design and records the C trials. Stage 3 owns the failure budget (O29) and Stage 4 the chain schedule. | Conv | `K`, `S`, `S5`. Stages 3 and 4. | **Yes** | path, +draws | `C`; `R` `QLAPOTY_USED_POWER_OF_TWO = f − 2` in its notation (322, 498, 662), equal at `p500` (**Read**: both files). | Equal to `e − 2`. |
| 26 | `QUAT_qlapoti_iteration_bound` | 20,000 | Multiples `λ·α` of one generator tried before another is drawn. The search's outer loop ends after 20 times this many passes; the 20 is written in the function and not generated. That is a budget of passes and not a bound on the work: inside a pass, drawing a generator is a rejection loop with no cap (`quat_lideal_generator_small_coprime`), and so is the step to the next multiple coprime to the norm. | Tun | as item 24 | **Yes** | path, +draws | `C`. `R` none, as item 24. | — |
| 27, 28 | `FINDUV_box_size`, `FINDUV_cube_size` | 2, 624 / 3, 2400 / 3, 2400 | Parameters of a search the library declares and does not define. `cube = (2·box + 1)⁴ − 1`. | Tun | Nothing: there is no code. | **No** | — | `C` | — |

#### `torsion_constants` and `ec_params`

| # | Item | Value | What it is | Class | Read by | Needed | Bytes | Oracle | Property |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 29 | `TORSION_2POWER_BYTES` | 32 / 48 / 63 | `⌈(e + 1)/8⌉`: bytes of the integer `2^e`, used for a matrix entry in the reference's secret-key encoding. | Fmt | The reference's secret-key encoder. | **No**: the secret key's format is ours to specify (stage 5). An entry modulo `2^e` needs `⌈e/8⌉`. | — | `C`; `R` `TORSION_2POWER_BYTES`, 63 at `p500` | — |
| 30 | `TWO_TO_SECURITY_BITS` | `2^128` / `2^192` / `2^256` | A power of two named for a level. | Det | Nothing. | **No** | — | `C` | — |
| 31 | `TORSION_PLUS_2POWER` | `2^e` | The modulus of the matrices. | Det | `S`, `S5`: the response matrix. Stage 5. | **Has**: it is `2^E` of `ParameterSet::E` (`prism-field`). No generated data. | none | `C` | — |
| 32 | `TWO_POW_A` | `2^192` / `2^256` / `2^320` | `2^a` of salt-PRISM. | Det | Nothing. | **No** | — | `C` | — |
| 33 | `SEC_DEGREE` | `2^512 + 75` / `2^768 + 183` / `2^1024 + 643` | The prime norm of the ideal key generation first samples. Each is the next prime after a power of two (**Ran**). The paper asks for a norm that makes the key's distribution statistically close to uniform and gives no value (Section 3.3). | Tun | `K`. Stage 5. | **Yes** | public and secret: another prime gives other keys from the same randomness. +draws | `C`. `R` has `DEG_MIX_LE = next_prime(p·2^(2λ))`, the 3.0 specification's rule (Table 8): a different integer at the shared prime. | Prime, and greater than `p²`. |
| 34 | `COM_DEGREE` | equal to item 33 | A commitment degree: SQIsign's, which PRISM does not have. | Tun | Nothing. | **No** | — | `C` | — |
| 35 | `TORSION_EVEN_POWER` | 248 / 376 / 500 | `e`. | Det | everywhere | **Has**: `ParameterSet::E`. | none | `C`; `R` `TWO_ADIC_EXPONENT` | — |
| 36 | `A_POWER` | 192 / 256 / 320 | salt-PRISM's `a`: the challenge prime has `a` bits (the paper's Table 2). | Tun | `S` and the reference's verifier. Not `S5`. | **No**: our degree is `2^(2e−5) − s²` and has no `a` (VERIFIER_SPEC). | — | `C` | — |
| 37 | `SALT_SIZE` | 256 / 384 / 512 | The reference's salt size in bits, as a parameter of a function that returns 32 bits. | Tun | The reference's challenge hash. | **No**: our salt is `ParameterSet::SALT_LEN` bytes. | — | `C` | — |
| 38 | `p_cofactor_for_2f` and its bit length | 5 / 65 / 27 | `f = (p + 1)/2^e`. | Det | The deterministic basis of a codomain. | **Has**: `ParameterSet::COFACTOR`. | none | `C`; `R` `COFACTOR_BITLENGTH` | — |

#### `hd_splitting_transforms`, `encoded_sizes`, `fp_constants`, `prism_parameters.txt`

| # | Item | What it is | Class | Read by | Needed | Bytes | Oracle | Property |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 39 to 42 | `EVEN_INDEX`, `CHI_EVAL`, `FP2_CONSTANTS`, `SPLITTING_TRANSFORMS` | The ten even theta characteristics, the characters' signs, the five field constants `0, 1, i, −1, −i`, and the ten changes of theta basis that take a product structure to the one whose null point shows the splitting. | Det | The last step of every dimension-two chain, signing and verifying. Stage 4. | **Has**: `prism-isogeny/src/splitting.rs`, copied from the reference with its notice. | none | `C`, identical at the three sets (**Ran**: the lines of the three tables hash equal, and the five field constants decode to `0, 1, i, −1, −i` at each). | The engine's own tests of the splitting. |
| 43 | `NORMALIZATION_TRANSFORMS` | Six `4×4` matrices with entries in `0, ±1, ±i`: the identity, one permutation, two of Hadamard type and two with `i`. The signing chains multiply the splitting's change of basis by one of them, chosen by a random index (four random bytes a chain). The reference's header says this "selects a random Montgomery model of the codomain". That the six matrices correspond to the six models one to one was **not verified** here: this row is stated in the reference's terms. | Det | `K`, `S`, `S5`: `theta_chain_compute_and_eval_randomized`. Stage 4. | **Open**: needed if our signer keeps the random model, not needed if it does not (1.6). The engine does not have it: its port states that the six matrices are left out. | public (which coefficient names a key), +draws | `C`, identical at the three sets (**Ran**: the lines hash equal). Not prime-dependent. | **Open**: what the six must satisfy is to be stated by stage 4's section, once the row is understood. |
| 44 to 46 | `SECURITY_BITS`, `SQIsign_response_length`, `HASH_ITERATIONS` | A level (128 / 192 / 256), the length of SQIsign's response (126 / 192 / 253), and a hash iteration count (64 / 256 / 512). | Tun | The first by the reference's challenge hash; the other two by nothing. | **No**: a level is not coded here (ruled 2026-11-14), and the other two are SQIsign's. | — | `C` | — |
| 47, 48 | `FP_ENCODED_BYTES`, `FP2_ENCODED_BYTES` | Bytes of an element of `F_p` (32 / 48 / 64) and of `F_{p²}`. | Det | encoders | **Has**: `ParameterSet::FP_LEN`, `FP2_LEN`. | none | `C` | Pinned by tests in `prism-field`. |
| 49 to 51 | `EC_CURVE_ENCODED_BYTES`, `EC_POINT_ENCODED_BYTES`, `EC_BASIS_ENCODED_BYTES` | Sizes of encodings. | Fmt | Nothing. | **No** | — | `C` | — |
| 52 to 54 | `PUBLICKEY_BYTES`, `SECRETKEY_BYTES`, `SIGNATURE_BYTES` | The reference's key and signature sizes (65, 353, 260 at `p248`). | Fmt | The reference's encoders. | **No**: our key and signature lengths are in `prism-field`; our secret key's is stage 5's. | — | `C` | — |
| 55 to 58 | `NWORDS_FIELD`, `NWORDS_ORDER`, `BITS`, `LOG2P` | Machine words of a field element and of an integer modulo `2^e`, a rounded bit size, and `⌈log₂ log₂ p⌉`. | Fmt | The reference's arithmetic; `LOG2P` by nothing. | **No**: a layout of the reference's integers. Our integer widths are stage 2's. | — | `C`; `R` `NWORDS_ORDER`, `LOG2P` | — |
| 59 to 62 | `lvl`, `p`, `num_orders`, `primes_per_order` | The inputs of the reference's generator: a level, the prime, one order, 101 primes. | — | The absent scripts. | `p`: **Has**. `primes_per_order`: item 23. `lvl`, `num_orders`: **No**. | — | `C` | — |

Every row is the same at the three reference sets except in the value shown. A dash in a cell means the column does not apply to an item that is not needed.

#### What the paper says of each needed item

| Items | In ePrint 2026/443 |
| --- | --- |
| 3, 12, 13, and the maps of 5 and 6 | Section 2.1, Example 1: `E0: y² = x³ + x`, `ι: (x, y) ↦ (−x, √−1·y)` for "a fixed square root of −1", `π` the Frobenius, and `O0 = Z⟨1, i, (i+j)/2, (1+k)/2⟩ ≅ End(E0)` by `i ↦ ι`, `j ↦ π`. This is the definition used here. Which square root is "fixed" is not said; 1.4.2 says it. |
| 4 | Section 3.3: "fix a basis `P0, Q0`" of the starting curve's torsion. No rule. |
| 8, 9, 10 | Nothing: the action of the order on the basis is not mentioned. |
| 25 | Section 2.3, equation (2): the two norms sum to `2^e` with `e` at most the 2-valuation of `p + 1`. No value. |
| 17, 23, 24, 26 | Section 2.3 sketches the norm equation (a solution modulo the norm, a lattice reduction, Cornacchia) and cites its reference [17]. No bound, no list. |
| 20, 22 | Nothing. |
| 33 | Section 3.3: a random ideal "of random prime norm" such that the secret isogeny's distribution is statistically close to uniform, by its reference [1], Algorithm 4.1. No value; and here the norm is one fixed prime, not a random one. |
| 43 | Nothing. |

For every other item the paper says nothing, except item 36 (its Table 2 gives `a`) and item 37 (a salt of `2λ` bits, Section 7.2). The reference is the only source for the items the table marks "nothing".

### 1.4 Conventions, written out

Where a search defines a constant, the search is the definition. This is the lesson of ledger O21, where a value turned out to be defined by the coordinates one routine returns.

#### 1.4.1 The starting basis (item 4)

It is Algorithm B.1 (`GenerateBasisB0`) of the 3.0 specification. In our terms:

1. Order `F_{p²}` by `a + bi ≤ c + di` when `(a, b) ≤ (c, d)` lexicographically, `a, b, c, d` being integers in `[0, p)`.
2. For `m = 1, 2, 3, …` in that order, let `x = 1 + m·i`. If `x³ + x` is not a square, go on to the next `m`.
3. Let `y` be the root of `y² = x³ + x` that is the smaller of the two in the order of step 1, and `R = (x, y)`.
4. Let `n` be the order of `R`. If `2^e` does not divide `n`, go on. Otherwise replace `R` by `[n/2^e]R`: the multiplier is the odd part of the order *of this point*, which divides `f` and need not equal it.
5. The first `R` to arrive is `P0`. After it, the first `R` with `[2^(e−1)]R ≠ [2^(e−1)]P0` is `Q0`. Algorithm B.1 states this test as a Weil pairing (its line 20: `e(P0, R)` raised to `2^(e−1)` is `−1`). The two are the same test: both points have order exactly `2^e`, so that power of the pairing is the pairing of the two points of order 2 above them, which is `−1` when those differ and `1` when they are equal; and the pair is a basis exactly when they differ.
6. Then: if `[2^(e−1)]Q0 = (0, 0)`, keep both. Otherwise, if `[2^(e−1)]P0 = (0, 0)`, exchange them. Otherwise replace `Q0` by `Q0 + P0`.
7. The third stored coordinate is `x(P0 − Q0)`.

**Ran.** A plain implementation of steps 1 to 7 gives the reference's `x(P0)`, `x(Q0)` and `x(P0 − Q0)` exactly, at `p248`, `p376` and `p500`. The values of `m` used are 11 and 12, 10 and 12, 4 and 5. At `p500` the reference's three coordinates equal the three `sqisign-rs` has checked in.

At all five sets (**Ran**; the reviewer's own implementation gave the same on 2026-11-21, uncommitted):

| Set | Candidates `m` | Branch of step 6 | Compared with |
| --- | --- | --- | --- |
| `p248` | 11, 12 | third (`Q0 + P0`) | the reference: equal |
| `p324` | 2, 3 | third | `sqisign-rs`, three coordinates: equal |
| `p376` | 10, 12 | third | the reference: equal |
| `p500` | 4, 5 | third | the reference and `sqisign-rs`: equal |
| `p664` | 9, then 19 refused as dependent on `P0`, then 20 | second (the exchange) | `sqisign-rs`, three coordinates: equal |

- The second and third branches of step 6 are each taken at a set with an oracle. The first branch is taken at none of the five, and at no prime at all: see below.
- In step 4, every accepted point at every set has odd part of order equal to `f` (5, 3, 65, 27, 17). So "multiply by the odd part of the point's order" and "multiply by `f`" give the same points at all five, and no value here tells them apart. The rule adopted is the first, which is Algorithm B.1 as printed (its line 17).
- Step 3's choice of `y` moves the result through step 6's third branch and through step 7. It does at the four sets that take that branch.

**Step 6's first case is never taken.** This is a finding of stage 1b, made when the toy primes that were to reach it could not be found. **Derived**, and held by the script at 65 toy primes and at the five sets (**Ran**):

- For `x = 1 + m·i` the three factors of `x³ + x = (x − i)·x·(x + i)` are `1 + (m−1)i`, `1 + m·i`, `1 + (m+1)i`, and `1 + k·i` is a square in `F_{p²}` exactly when its norm `1 + k²` is a square modulo `p`. Write the three as a word of `S` (square) and `N`.
- A candidate passes step 2 when the product is a square, so the word has no `N` or two. It passes step 4 unless the point is twice another point, which is the word `SSS`. So a candidate that passes both has one of the words `SNN`, `NSN`, `NNS`.
- The `S` marks the point of order 2 under the candidate: `x − x(T)` is a square exactly when `T = [f·2^(e−1)]R`. (The value `x(R) − x(T)` modulo squares is the Tate pairing of `R` with `T`; on `E0(F_{p²})`, where the Frobenius is multiplication by `−p`, that pairing is the Weil pairing of `T` with `[(p+1)/2]R`.) So `NSN` is a point over `(0, 0)`, and the three words are the three points of order 2.
- `1 + 0²` is a square. So the non-squares among `1 + k²`, `k = 0, 1, 2, …`, come in runs that each start after a square. A run of length one gives no passing candidate at its own index. A run of length two or more gives `SNN` at its first index and `NNS` at its last, and nothing between them passes (`NNN` is not on the curve). `NSN` is a square between two non-squares.
- Hence the first point is `NSN` or `SNN`, never `NNS`, whose run's start comes before it. If it is `NSN`, it lies over `(0, 0)` and step 6 exchanges: the second case. If it is `SNN`, the next candidate that passes is the end of the same run, `NNS`: it is independent, it is the second point, and neither lies over `(0, 0)`: the third case. The first case needs a second point over `(0, 0)` after a first point that is not, and the run's end always comes first.

The rule is kept as published, with its first case, and the script's self-test calls that case directly. Algorithm B.1's lines 23 and 24 are dead for the search of its lines 6 to 22; that is a remark on the SQIsign specification and changes no value.

The toy primes `f·2^e − 1` of the self-test, and what each is there for (**Ran**, `--selftest`):

| `e`, `f` | `p` | Reaches |
| --- | --- | --- |
| 3, 1 | 7 | a candidate refused at step 2; third case |
| 3, 9 | 71 | a point refused at step 4 because `2^e` does not divide its order; third case |
| 3, 25 | 199 | the exchange |
| 4, 5 | 79 | a dependent candidate, then the exchange |
| 3, 33 | 263 | both points' orders miss a prime of `f` (odd part 11 of 33): the two readings of step 4 give different bases |
| 3, 91 | 727 | one order misses a prime of `f` (13 of 91); the readings differ |
| 4, 57 | 911 | a dependent candidate and an order that misses a prime of `f`, with the exchange |
| 11, 3 | 6143 | eleven levels of the discrete logarithm |

At each, the basis has the properties of item 4, the six matrices are tested on points, and every one of the fifteen top-bit variants of each matrix is refused on points. Where an order misses a prime of `f`, the test requires the two readings of step 4 to give different points, so the case is a real one. The sweep behind "65 toy primes" is every prime with `e` from 2 to 7 and odd `f` below 64: step 6 takes its second case at 17 and its third at 48.

#### 1.4.2 The action matrices (items 5 to 10)

- `i` is the element of `F_{p²}` with `i² = −1` that the field crate calls `ext_i`, and the endomorphism `i` is `(x, y) ↦ (−x, i·y)`. The other square root of `−1` gives the conjugate convention and other matrices.
- `j` is the `p`-power Frobenius, which on `F_{p²}` is conjugation of both coordinates. `k = i∘j`.
- The matrix `M` of an endomorphism `α` has `α(P0) = [M₁₁]P0 + [M₂₁]Q0` and `α(Q0) = [M₁₂]P0 + [M₂₂]Q0`, entries in `[0, 2^e)`. With this layout the matrix of `α∘β` is `M_α·M_β`.
- These are the conventions of `prism-isogeny/src/endomorphism.rs`, which the verifier's tests already use.

**Ran.** With these conventions, applied on points to the basis of 1.4.1, the reference's `action_i` and `action_j` are reproduced at all three sets, and at each `M_i² = −1`, `M_j² = −p`, `M_k = M_i M_j = −M_j M_i`, `gen2 = M_i`, `2·gen3 = M_i + M_j`, `2·gen4 = 1 + M_k`.

#### 1.4.3 The halved generators (items 9 and 10)

`(i + j)/2` is the endomorphism `β` with `2β = i + j`. On `E0[2^e]` the relation `2M = M_i + M_j` fixes `M` only modulo `2^(e−1)`. The top bit of each entry is fixed by the definition on points: for `R` in the basis, take any `H` with `2H = R`; then `β(R) = (i + j)(H)`, and the result does not depend on which half is taken because `i + j` kills `E0[2]`. A half of a point of order `2^e` is not in `E0(F_{p²})`; `sqisign-rs` takes it in `E0(F_{p⁴})`. Likewise for `(1 + k)/2`.

How the halves are taken (**Ran**). `x³ + x = x(x − i)(x + i)`. For `R = (x, y)` take square roots `r₁² = x`, `r₂² = x − i`, `r₃² = x + i` in `F_{p⁴}`; every element of `F_{p²}` has two there. Then `x_H = x + r₁r₂ + r₂r₃ + r₃r₁` and `y_H = ±(r₁ + r₂)(r₂ + r₃)(r₃ + r₁)`, with the sign for which `2H = R`, found by doubling. Changing the signs of `r₁` and `r₂` together gives another half. `F_{p⁴}` is `F_{p²}(t)` with `t²` the first non-square of the form `k + i`; the Frobenius there sends `t` to `t·(t²)^((p−1)/2)`. On every half used, the script checks `i² = −1`, `π² = −p` and `iπ = −πi` before it trusts the maps, and it computes each image from two different halves and requires them equal.

The row's finding stands as a requirement: a test of items 9 and 10 by matrix identities alone passes four candidates out of sixteen. The test is on points.

#### 1.4.4 The prime list (items 17 and 23)

The primes `ℓ` for which `−1` is a square modulo `ℓ`, in increasing order, starting with 2, the first 101 of them. It does not depend on `p`. The norm equation divides its target by these primes before it tests what is left for primality and writes it as a sum of two squares.

#### 1.4.5 The maximal order's basis (item 13)

`1, i, (i + j)/2, (1 + k)/2`, in that order. Items 8, 9 and 10 are the actions of the second, third and fourth. An endomorphism is applied to a torsion basis by writing it in this basis and combining the three matrices, so the basis and the matrices are one convention.

#### 1.4.6 "The next prime"

Items 19 and 33 are "the next prime after" a power of two: the smallest prime strictly greater. The test is Baillie–PSW as `VERIFIER_SPEC.md` specifies it (departure D15), written in the script: the primes below 100, the strong test to base 2, the strong Lucas test with Selfridge's discriminant among 256 candidates. Every integer between the power of two and the result is refused by a leg that never refuses a prime (a factor, a failed base-2 test, a failed Lucas test); a refusal for want of a discriminant is not a proof and would stop the script. CI verifies pinned ECPP certificates for the four distinct secret norms and five cofactors, and finds a compositeness witness for every integer in each gap. The same checker verifies ECPP and Lucas N+1 certificates for all five field moduli (`scripts/ci/check_signer_prime_certificates.py`, ledger O19). The nightly also asks SymPy for the secret norm at each set (`scripts/ci/check_signer_primes.py`).

One refusal is worth knowing. `2^512 + 1` is the Fermat number `F₉`, a strong pseudoprime to base 2 with no factor below 100. Only the Lucas leg refuses it (**Ran**: `--selftest` holds it).

### 1.5 Tunables, and what each one trades

A tunable that changes the distribution of what the signer outputs, or how often it fails, is part of ledger O4 (the distribution of responses and failures) and is marked so.

| # | Item | Value | What it trades | Meaning |
| --- | --- | --- | --- | --- |
| 20 | Primality rounds in the quaternion layer | 32 at all three | Time against the chance a composite is taken for a prime. | **Completeness.** A composite taken as the reduced secret ideal's norm, or as the cofactor in a sum of two squares, makes a later step fail or loop; ledger C9 is a failure in exactly that step. No effect on what a verifier accepts. The native signer has no such parameter: its test is the verifier's Baillie–PSW, which is deterministic (F3, 3.3). |
| 22 | Box for the equivalent prime-norm ideal | 64 at all three | A larger box finds a prime norm more surely and gives a larger one. | **Completeness** of key generation, and the size and representative of the secret ideal. The key's curve is the same for any representative. |
| 23 | Length of the prime list | 101 | More primes: more targets written as two squares, more divisions per target. | **Completeness and O4**: it changes which solution of the norm equation is found first. |
| 24 | Bits of the generator's coefficients | 17 at all three | Larger: more generators to try, larger numbers. | **Completeness and O4.** |
| 26 | Steps per generator | 20,000 at all three; a budget of 400,000 passes of the outer loop | The failure rate of the translation against the number of passes spent before giving up. It bounds neither the running time nor termination: two loops inside a pass have no cap (item 26's row). | **Completeness.** The reference prints "SHOULDNT HAPPEN" when the bound is reached. No estimate of the rate is in the reference or the paper. **Open.** |
| 33 | Norm of the first secret ideal | next prime after `2^512`, `2^768`, `2^1024` | Larger: the key's curve is closer to uniform; larger integers in key generation. | **Security.** It is the parameter of the claim that a key is statistically close to a uniform supersingular curve. |
| 43 | Random model of a codomain | one of six, four random bytes | — | **Open**, 1.6. |
| 11, 15 | Number of starting curves and orders | one | More: other signing strategies the reference does not build. | Not ours. |
| 21, 27, 28, 34, 36, 37, 44 to 46 | — | — | — | Not needed; not assessed. |

Two of these are not SQIsign 3.0's values. `sqisign-rs` uses `⌈λ/2⌉` rounds (64, 96, 128; the rule is in its generator, and was not found in the specification's text) where the reference has 32 at every set. The specification's Algorithm B.2 gives a box of 14, 17 and 20 at the reference's three primes and levels (**Ran**), and its Table 9 prints 15, 19 and 22 at its own; the reference has 64. The reference's values are constants across its sets and follow no formula in `e` and `f`. Why they were chosen is not written in the reference or the paper: **Open**.

### 1.6 What a signature and a key depend on

**Derived.** A signature is the canonical model of `E_sig` (D5), and on it the points `[s⁻¹]σ(P_vk)` and `[s⁻¹]σ(Q_vk)` with one sign rule, where `σ: E_vk → E_sig` is the response isogeny and `(P_vk, Q_vk)` the key's deterministic basis. None of that mentions `E0`'s basis, the order's basis, or how the norm equation was solved: those cancel between the secret key's matrix and the response's. So for a fixed key and a fixed response ideal the signature's bytes do not depend on any item marked "path" or "secret". They depend on the ideal, and so on every item marked "+draws".

**Open, and a finding.** The same is not established for the **key**. A key is the Montgomery coefficient the key-generation chain returns, and that chain picks the codomain's model by a random index (item 43). The verifier's tests of a key (nonsingular, not 0, a basis index found inside the search bound, and the points it names a basis of `E[2^e]`; `VERIFIER_SPEC.md`, and ledger O15 for what that asks of key generation) do not include a canonical model: of the coefficients of one curve, it accepts each that passes them. So, in the reference and in our exporter, which of up to six coefficients names a key is a random choice, and an item marked "path" can change a key's bytes through the model even when it cannot change the curve. Two ways to settle it, for the section of stage 4 or 5 to choose between and Rick to rule on:

- key generation emits the canonical model, by the rule the response curve already has (D5). Then item 43 is not needed, no "path" item reaches a byte, and one curve has one key;
- or the random model is kept, item 43 is a needed constant, and the specification says why a key's model should be random.

What the 3.0 specification does (**Read**): it does not randomize the model. A curve there is always held by the largest of its six Montgomery coefficients in the specification's order on `F_{p²}`: at the end of a chain `ThetaToMontgomery` (its Algorithm 4.126) chooses, among six theta structures it lists, the one whose coefficient is largest, and `NormalizeMontgomery` (Algorithm 4.96) does the same from a point of order 4. Its six theta structures (the null point, its swap, two sums and differences, two with `i`) look like the six matrices of item 43; that they are the same six was not verified. Our D5 keeps the least. A rule for keys here would be D5's, so that a key and a response curve are normalized one way.

What the choice does to replay against the reference (**Derived**). The reference's keys carry a random model, and a key's bytes enter the challenge. If our key generation emits the canonical model, a key's bytes differ from the reference's for the same curve, and so does every challenge under it. Then a replay of signing has to run on a key imported from the reference, model and all, and a replay of key generation compares the two keys up to the change of model and not byte for byte.

This section does not choose. **Not ruled** (R3, 2026-11-21): it is looked at again when the work reaches stage 3. Ledger O28. **Ruled 2026-12-24 (R9):** it is looked at in Stage 4's section.

### 1.7 Totals, and the constants with no oracle at `p324` and `p664`

Of the 62 items (**Derived** from the tables above; the count is by item number):

| Needed | Count | Items |
| --- | ---: | --- |
| **Yes** | 14 | 3, 4, 8, 9, 10, 12, 13, 17, 22, 23, 24, 25, 26, 33 |
| **Open** | 1 | 43 |
| **Has** (the verifier's crates hold it) | 10 | 31, 35, 38, 39, 40, 41, 42, 47, 48, 60 |
| **No** | 37 | the rest |

Of the 37, 22 have no reader on any of the three paths: 7, 11, 15, 16, 18, 19, 27, 28, 30, 32, 34, 45, 46, 49, 50, 51, 58, 59 and 61, which nothing in the library reads, and 5, 6 and 21, whose only reader is a function with no caller. Of the other 15, 14 are read by the reference's own encodings, its arithmetic layout or its salt-PRISM path, or repeat an item counted elsewhere (1, 2 and 62), and one, item 20, is read by the reference's primality test, whose rounds the native signer's test does not have (F3, 3.3).

By class, all 62: **Det** 22, **Conv** 8, **Tun** 17, **Fmt** 11, and the 4 generator inputs (59 to 62), which have no class. By class, the 15 that are needed or open: **Det** 6 (3, 8, 9, 10, 12, 43), **Conv** 4 (4, 13, 17, 25), **Tun** 5 (22, 23, 24, 26, 33).

Oracles at the two primes the reference does not have, for the 15 and for item 20, which is not needed and which `shared.txt` has as the reference's constant:

| Item | At `p324` and `p664` | Rule proposed |
| --- | --- | --- |
| 3, 12 | none needed | `E0` and the algebra are the same definition at every prime. |
| 4 | `sqisign-rs`, three coordinates | 1.4.1. |
| 8, 9, 10 | `sqisign-rs` | 1.4.2 and 1.4.3. |
| 13, 17, 23, 43 | not prime-dependent | The reference's value, identical at its three sets, is the value at every set. |
| 25 | `sqisign-rs` | `e − 2`. It reproduces 246, 374 and 498. |
| 20 | **none** | 32 at every set, the reference's constant. **Ruled 2026-11-21 (R2) and 2027-01-01 (R22, as amended):** not used by the native signer, whose test F3 is deterministic and has no rounds (3.3); not provisional. |
| 22 | **none** | 64 at every set, the reference's constant. **Ruled 2026-11-21 (R2) and 2027-01-01 (R22, as amended):** at all five sets, kept; measured workable (2026-12-25, part 3c); exhaustion estimated under 3.2's assumption, not proved. |
| 24 | **none** | 17 at every set, the reference's constant. **Ruled 2026-11-21 (R2) and 2027-01-01 (R22):** at all five sets, kept; measured workable (2027-01-01, 3.10); the probability that a call exhausts is not established (O-3.10, ledger O29). |
| 26 | **none** | 20,000 at every set, the reference's constant. **Ruled 2026-11-21 (R2) and 2027-01-01 (R22):** at all five sets, kept; measured workable (2027-01-01, 3.10); the probability that a call exhausts is not established (O-3.10, ledger O29). |
| 33 | **none** | The next prime after `2^(2W)`, `W` being `ParameterSet::WIDTH_BITS` (`e` rounded up to a multiple of 128). **Ruled 2026-11-21 (R1).** It reproduces the three known values (`2W` = 512, 768, 1024) and gives `2^768 + 183` at `p324` and `2^1536 + 75` at `p664` (**Ran**). `W` is at least the bit length of `p` at all five sets (256, 384, 384, 512, 768 against 251, 326, 383, 505, 669), so the norm exceeds `p²`, which is at least `p·2^(2λ)` for every `λ ≤ ½·log₂ p`. No level is coded. The reference's own rule is not written anywhere. |

For items 20, 22, 24 and 26 the three known values are one constant, so "the same constant" reproduces them trivially and says nothing about whether the constant is right at a larger prime. Nothing in the reference, the paper or `sqisign-rs` says how any of the four should grow with `p`. That is a finding (ledger O26, O29), and the reason R2 made the four provisional. Stage 3's measurements are the first evidence (3.2, 3.10), and on them R22 sets the labels in R2's place: items 22, 24 and 26 are kept and measured workable, item 22 with its exhaustion estimated under 3.2's assumption and not proved, items 24 and 26 with no probability of exhaustion established; and item 20 is not used by the native signer. The failure rate of the translation at `p664` under these bounds is **Open** (O-3.10, ledger O29).

`sqisign-rs` is an oracle for the starting basis, the six matrices and `e − 2`, and for nothing else here. Its other constants (`PRIMALITY_NUM_ITER`, `EQUIV_BOUND_COEFF`, `DEG_MIX_LE`, `RI_COFACTOR_LE`) are SQIsign 3.0's, by that specification's formulas, and at the shared prime `p500` each differs from the reference's.

### 1.8 The generator (stage 1b)

`scripts/signer_constants.py`: one Python script, standard library only, Python 3.8 or later. Field arithmetic over `F_{p²}` and `F_{p⁴}`, the order of 1.4.1 step 1, square roots, point arithmetic, discrete logarithms and the primality test are written in it, so that no library's convention can enter a value. Its output is `prism-vectors/data/signer/`, under the manifest `prism-vectors/data.sha256`; `prism_vectors::signer` reads it. A later signer crate holds its own copy of what it needs and a test holds that copy equal to this data; how it embeds it is that stage's decision.

What it writes:

- `<set>.txt` at each of the five sets. Shipped to the signer: items 4, 8, 9, 10, 25 and 33. Test intermediates: items 5, 6 and 7. And the record of how 1.4.1 ran: the candidates, the case of step 6, the odd part of each order.
- `shared.txt`: items 17 and 23 (the prime list) and items 22, 24 and 26 (three bounds of the quaternion layer), shipped to the signer; and item 20 (the fourth, the primality rounds), which is the reference's constant and which the native signer does not use. Above each of the four bounds the file has its label at all five sets, which is R22's (ledger O26, O29), and the reader's test holds each label to its row. No row names a set where a bound is provisional.
- Items 3, 12 and 13 are definitions and have no generated data.

The requirements stage 1a set, and how each is met (**Ran** unless marked):

1. **From the definitions.** The generating functions take a prime and return text. They read no file. `--selftest` holds that the generated bytes are the same with the data directory out of reach.
2. **Deterministic and reproducible.** `--check` regenerates every value and requires the committed files byte for byte, on x86_64 and on aarch64. No value passes through a float; Algorithm B.2 is evaluated in integers.
3. **Checked in with a digest manifest.** `prism-vectors/data.sha256`.
4. **Compared element for element with every oracle.** The values of the C reference and of `sqisign-rs` are committed as extracted, in `oracle_c_reference.txt` and `oracle_sqisign_rs.txt`, each with its repository, its commit and the SHA-256 of every file a value was read from. The comparison is a separate function over two tables and counts what it compares: 17 values a set against the C reference at `p248`, `p376`, `p500` (11 that depend on the prime, 6 that do not), 10 a set against `sqisign-rs` at `p324`, `p500`, `p664`, and the two oracles with each other at `p500`. A corrupted oracle value fails it (`--selftest`), and so does a halved generator's matrix with a wrong top bit that passes every matrix identity: `--check` plants each of the three wrong survivors of each generator at each set against every oracle that has the set, 36 in all, and requires each refused.
5. **Every defining property a committed test**: the bullets stage 1a listed, each at every set it applies to, in `--check`.
6. **Every branch executed.** 1.4.1 has the toy primes and the case no search reaches.
7. **A second implementation.** `prism-isogeny/tests/signer_constants.rs` reads the committed files and checks, with the engine's own field, points and `endomorphism` maps, at five sets: both points on `E0` and of order exactly `2^e`, independent, `[2^(e−1)]Q0 = (0, 0)`; the third coordinate is `x(P0 − Q0)`, and read as `x(P0 + Q0)` the matrices are not the actions; the matrices of `i`, of the Frobenius and of `k` are their actions; `2·gen3 = M_i + M_j` and `2·gen4 = 1 + M_k`. It cannot see the top bit of the entries of items 9 and 10: the engine has no arithmetic over `F_{p⁴}`. Those bits rest on the script's test on points and on the oracles, of which every set has at least one.

Where the oracle files come from, and what holds them:

- The C reference's values are re-extracted by `signer_constants.py --extract-c` from the pinned submodule. CI's `c-reference-pin` job has the submodule and runs it on every pull request: the committed file must be what the pinned tree gives.
- `sqisign-rs`'s values are re-extracted by `--extract-sqisign-rs <checkout>` from a checkout at the commit the file names. **This is not run automatically**: CI has no checkout of that repository. The manifest holds the committed file to its bytes, and the file's own header says what it was read from.

What stage 1a did not know, and what was found:

- Plain Python is enough for everything, the halved generators included. `--check` takes about a minute on the development machine: 23 seconds to generate the five sets, `p664` the slowest at about 12, and the rest to test the properties, most of it the fifteen top-bit variants of each matrix on points.
- The halves are taken over `F_{p⁴}`, by the formulas of 1.4.3.
- The primality test of "the next prime" is 1.4.6.
- The data is in `prism-vectors`.

### 1.9 What the generated files do not contain

Constants the signer's path reads that are written in the reference's code and not in its generated files (**Read**). Each belongs to a later section; they are listed so that the inventory is not mistaken for the whole.

- The extra torsion above a chain's length: 2 (`HD_extra_torsion`). The verifier's chain is given it. The translation's chain is not (item 25), and takes the branch of the reference's chain that works without it.
- The splitting's expected structure. With extra torsion the reference requires the product structure to be the ninth of the ten (index 8), which is what the engine's port requires; without it, as in the translation, any of the ten is accepted. So the signer's chain differs from the engine's verification chain in three ways the engine does not have today: no extra torsion, any splitting index, and the random change of basis of item 43. This is for stage 4's section.
- The factor 20 in the norm equation's total bound (item 26).
- The parameters of the sum-of-two-squares step: the form's coefficient 1, and 1 in place of the bad-primes product (item 18).
- The maximal order's basis a second time, written by hand in `quat_lattice_O0_set`.
- In our exporter: 16 attempts at a response and 64 draws of an ideal per attempt.

## 2. Integers and the quaternion algebra

Section 2.1 is the integers (stage 2a). Section 2.2 is the ideal layer (stage 2b): what an ideal is as integers, and admission. Section 2.3 is the reduction of a Gaussian pair (stage 2c). Section 2.4 is the intersection with a challenge ideal and the equivalent ideal passed on (stage 2d). Section 2.5 lists the checkers that are not yet on `dev`.

**Where each part stands (2026-11-28).** *Reviewed*: its section was reviewed before or with its code (G3). *Implemented as a prototype*: code on `dev` implements a section that has not been reviewed; the code landed first, in PRs #45 to #51, and sections 2.2 to 2.4 were written after it on 2026-11-28. *Proposal*: specified, with no code.

| Part | Section | State | Code on `dev` |
| --- | --- | --- | --- |
| The integers | 2.1 | Reviewed (PR #42) | `prism-int` |
| The representation of an ideal, and admission | 2.2 | Reviewed as mathematics, 2026-11-28: the representation, P1 to P3, the eleven checks and their sufficiency, the exactness of the membership test. Open: one encoding per key, and the distribution of generated keys. Code: implemented as a prototype | `prism-ideal` (`GenericHnf`, `GuardedIdeal::admit`) |
| The exact step, ties and terminal state | 2.3 | Reviewed as mathematics, 2026-11-28, with shortestness of the first vector, the `3M` bound, the class ratios, the starting bounds and W1 to W5 at the level of the source's arithmetic contract | `scripts/stage2c_oracle.py` |
| The exp64 quotient | 2.3 | Implemented as a prototype | `prism-ideal/src/reduce.rs` |
| The reducer's terminal test | 2.3 | Reviewed design (part C2's brief, 2026-11-28). Implemented as a prototype | the same |
| The step table | 2.3 | Proposal. Its arithmetic and both routes were reproduced by the review of 2026-11-28; the interval certificate under them was read and not independently verified. Implemented as a prototype under the name `Schedule::StepTable` (Rick, 2026-11-28; it was `Reviewed`) | the same, and the oracle |
| The widths `W` and `2W` | 2.2.4, 2.3, 2.4.1 | Implemented as a prototype. Unproved: the reduction's rest on lemmas argued in 2.3 and not reviewed, the ideal layer's on a derivation in 2.2.4 | `IdealSet` |
| The guarded intersection | 2.4.1 | Reviewed as mathematics, 2026-11-28: the kernel and the intersection under the unit hypothesis. Code: implemented as a prototype | `GuardedIdeal::intersection` |
| The shortest-equivalent ideal | 2.4.2 | Its identities reviewed as mathematics, 2026-11-28. Built in part 3c as F9 (3.5.3), with the statement checked exhaustively at toy primes and the least norm compared with the reference's at three sets. Its consumer, F10, is built in part 3d (3.6) | `scripts/stage3c_oracle.py`; `prism-norm-equation/tests/shortest.rs`; `scripts/check_shortest_conventions.sh` |
| The norm form passed to a consumer | 2.4.3 | Implemented as a prototype | the reducer's `Reduced::form` |

The prototype's code is in the front crate and under `examples/`. Part C moves the ideal layer to its own crate (G1). No part of 2.2 to 2.4 leaves prototype status before its section is reviewed and its unproved statements are settled.

Rulings that stand over 2.1, from Round 0 (2026-11-14) and the plan of 2026-11-21:

- **S5.** Integers are fixed-width. No value decides a length.
- **S6.** The first signer is correct, wipes its secrets, and classifies every step as secret or public. It makes no constant-time claim.
- **Plan 2.4.** Secret and public integers are different types from the first integer pull request, and a variable-time routine takes only the public type.

### 2.1 The integers (stage 2a)

Labels in this section. **Ran** means run on a build VM with the output committed: `scripts/build_traced_reference.sh` and `scripts/measure_integer_widths.py`, which wrote `docs/benchmarks/integer-widths-reference.tsv`. **Read**, **Derived** and **Open** are as above.

#### 2.1.1 What the layer is for

The signed integers under everything in stages 2b to 5: the coordinates of quaternions, the entries of lattice bases, norms, the numbers of the norm equation, and the matrices modulo `2^e` of the translation.

The reference uses arbitrary-precision integers: `ibz_t` is GMP's `mpz_t` (here its bundled `mini-gmp`), wrapped by 44 functions in `src/quaternion/ref/generic/intbig.c` and one more, `ibz_xgcd`, in `hnf/ibz_division.c` (**Read**). An `mpz_t` grows to fit its value, on the heap, and the time of every operation follows the value's length.

Ours do not grow. Every integer of a parameter set has the same number of 64-bit limbs, fixed by the set (S5). So the layer has to say how many, before the algorithms that fill them are written. That is 2.1.2, and it is the main question of this part.

#### 2.1.2 The width budget

**Notation.** For a set: `e` and `f` with `p = f·2^e − 1`; `L` the bit length of `p` (251, 326, 383, 505, 669); `W` its `WIDTH_BITS` (256, 384, 384, 512, 768); `D` the first norm of the secret ideal, the next prime after `2^(2W)` (ruling R1), of `2W + 1` bits; `q = 2^(2e−5) − s²` the challenge degree, below `2^(2e−5)`. For an integer `N`, `b(N)` is its bit length. A width is counted in bits of magnitude: 2.1.3 holds a sign beside the limbs.

`L` and `W` are kept apart in every formula. `2W/L` is 2.04, 2.01 and 2.03 at the three sets with a reference and 2.36 and 2.30 at `p324` and `p664`, so a formula in `L` alone that fits the three measured sets is wrong at the two that are not measured.

##### Where this budget stands (2026-11-28)

The budget below was written on 2026-11-21, before stages 2b to 2d were designed. It assumes a four-dimensional reduction and a normal form computed with a fixed modulus. The signing path that was then built does neither: it holds an ideal as a Gaussian pair (2.2), intersects without a normal form (2.4) and reduces a normalized two-by-two form (2.3). So the budget is kept, and it is no longer the width of everything. This subsection says who uses which width. Where a statement further down is superseded it is marked there with this date.

**Each consumer, the width it uses, and what proves it.** "General" is `LIMBS` below: 26, 33, 38, 49, 65.

| Consumer | Code on `dev` | Width, limbs | The bound, and its standing |
| --- | --- | --- | --- |
| A norm, a coordinate, an entry of a normal form, a residue modulo `q` (2b, 2d) | `prism-ideal` | `W`: 11, 14, 16, 21, 27 | 2.2.4 and 2.4.1. Reviewed bounds and checked table arithmetic (D16, ledger O39) |
| A product inside admission or the intersection (2b, 2d) | the same | `2W`: 22, 28, 32, 42, 54 | The same |
| The normalized Gram form, a coordinate and the carried norm in the reduction (2c) | `prism-ideal`, module `reduce` | `W` | 2.3, W1 to W4. Unproved lemmas, argued there; their arithmetic is checked on research (`widths.py`) and the observed maxima measured (`bounds_ng.py`) |
| The reducer's constructor: a numerator before the division by `T`, and the check of that division (2c) | the same | `2W` | 2.3. The same |
| The quotient's divisor and digit, and its dividend (2c) | the same | 1 and 2 | 2.3, W5. Checked on research (`check_exp64_words.py`) |
| Sampling, the norm equation, Cornacchia (stage 3) | none | General | Rows 6, 7 and 9 below, for the methods assumed there. Stage 3's own bounds are 3.7 (written 2026-12-24, **Derived**; the checker has part 3b's rows and the rows of F7, F8, F9 and F10), which confirm the general width |
| The step to an equivalent ideal (2d, stage 3) | none | General (3.7, 2026-12-24) | Row 8 below, written for a four-dimensional basis. 2.4.2's form needs no such product; 3.7 states the widths of F8 and F9 |
| The translation (stage 4) | none | General | Row 10 below |
| A normal form computed with the fixed modulus (Q1) | none | General | Row 2 below. Nothing on the signing path computes one (2.2.8) |

So **no code on `dev` uses the general width today.** The integer crate is generic and names no set; its tests and its committed vectors run at the general widths and at the narrow ones. The general width is the budget of stages 3 to 5, and each of those stages confirms or replaces it in its own section. The narrow widths are not a second budget for the same values: they hold different values, the normalized form and a Gaussian pair, and `2W` limbs are fewer than `LIMBS` at every set.

**The status of each obligation.**

| | Status | Reason |
| --- | --- | --- |
| Q1 | **Superseded** for stages 2b to 2d, 2026-11-28. Not built | The layer checks a normal form and never computes one: admission tests a form it is given, the generic constructor writes one from a norm and a root, and the intersection needs none (2.2, 2.4). The method and what research established for it are kept in 2.2.8, not normative |
| Q2 | **In use** | The norm is carried by the admitted ideal, by the intersection and by the reducer, and is never recovered from an index. Its second sentence, on a generator reduced modulo `N·O0`, is stage 3's and is not built |
| Q3 | **Kept as a test oracle.** Superseded on the signing path, 2026-11-28 | The eight-generator sum is what `guarded_intersections_match_the_coprime_lattice_sum` computes in unbounded integers to check the guarded intersection. On the signing path a normal form at the modulus `2·N₁·N₂` would need 31 to 80 limbs, and the formula needs coprime norms where 2.4.1 needs only a unit |
| Q4 | **In use**, and moved: it is tested by admission (2.2.3, A2), at generation and at import, not first at stage 5 | The bound itself, `B = ⌈L/2⌉ + 32`, is still the provisional rule of "the secret norm" below. How often key generation meets it is measured only on simulated ideals (2.3), and it is ruled at stage 5 against real key generation |
| Q5 | **Open** (ledger O33). Stated, not reviewed | 2.3 states the largest intermediate as a formula for the exact step and for exp64, with lemmas W1 to W5. W1 to W4 are unproved; W5 is sampled and the arithmetic to the widths is checked in CI (D1 and D2 of 2.5) |

##### What the reference reaches (Ran)

The reference's key generation, and our exporter's signing (`scripts/c/export_s5_vectors.c`, the only implementation of our signing path, 1.2), were run with every `ibz_*` function that writes an integer recording the bit length of what it wrote and the address it was called from.

- **The instrumentation** is `scripts/c/ibz-trace.patch`, applied to a copy of the pinned tree by `scripts/build_traced_reference.sh`; the submodule is not changed. It renames 24 functions of `intbig.c` and `ibz_xgcd`, and adds a wrapper of each original name that calls the original and records each output. Calls between the functions of `intbig.c` are not recorded, so the temporaries inside the modular square root are not seen; they are below the square of its modulus. The copy also carries `cornacchia-positive.patch`, as the exporter's build does.
- **A call site is resolved to a function** with `addr2line -i`: the innermost inlined function where the build kept the inlining record, and otherwise the function the compiler emitted, which then stands for what was inlined into it. Two cases the tables below rely on were read in the built binary: it has no symbol for `quat_lattice_gram`, `quat_lideal_class_gram`, `quat_lideal_norm`, `quat_lideal_mul` or `quat_lideal_shortest_equivalent`, so each is inlined where it is called, and the Gram matrix's products are in the row of `quat_lideal_reduce_basis`; and the call that wrote the largest value of `quat_qlapoti`'s row is the multiplication between a call of `quat_alg_norm` and a call of `ibz_div`, which is the body of `quat_lideal_mul`.
- **The runs**, at `p248`, `p376` and `p500`: 256 key generations, and 8 signatures under each key, 2,048 a set. Every seed is derived from a fixed label. Every challenge scalar `s` is odd, of at most `e − 3` bits, with `q` prime (probable prime to 36 bases), as the protocol's is; the first under each key is the smallest such `s`, so the largest `q`. Every run returned 0: none failed, none was stopped by the time limit.
- **What it cost**: 43 minutes on two cores of a shared build VM.

The largest integer the reference wrote, in bits:

| | `p248` | `p376` | `p500` |
| --- | ---: | ---: | ---: |
| Key generation | 12,746 | 19,188 | 25,531 |
| Signing | 12,328 | 18,767 | 24,953 |
| The same, in units of `L` | 50.8, 49.1 | 50.1, 49.0 | 50.6, 49.4 |

These are not our budget. They are the reference's method, in three habits (**Read**, each at the place named):

- **A.** It brings a lattice to Hermite normal form modulo the determinant of a generating matrix (`quat_lattice_hnf`, `quat_lattice_add`, `quat_lattice_mul` in `lattice.c`), and the determinant of a `4×4` matrix of entries near `N` is near `N⁴`. It intersects two lattices through three duals, each an adjugate matrix (`quat_lattice_intersect`), and it finds an ideal's norm as the square root of a lattice index, a quotient of two determinants (`quat_lideal_norm` in `ideal.c`).
- **B.** It forms a generator as the product of two elements with coordinates below `N` and takes that product's norm, before anything is reduced modulo `N` (`quat_sampling_random_ideal_O0_given_norm` in `normeq.c`, `quat_lideal_create_principal`).
- **C.** Everything else: values that belong to the mathematical object and that any method holds.

Each function of the table below is put in one class by what its largest value is. A function that does both kinds of work is put in A or B, which can only lower the figure for C.

| Function | Class | Key generation: `p248` | `p376` | `p500` | Signing: `p248` | `p376` | `p500` |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ibz_vec_4_linear_combination` | A | 12,746 | 19,188 | 25,531 | 12,328 | 18,767 | 24,953 |
| `ibz_mat_4xn_hnf_mod_core` | A | 10,197 | 15,350 | 20,425 | 9,863 | 15,013 | 19,962 |
| `ibz_xgcd_with_u_not_0` | A | 8,924 | 13,433 | 17,876 | 8,630 | 13,138 | 17,469 |
| `ibz_vec_4_linear_combination_mod` | A | 8,415 | 12,661 | 16,858 | 8,124 | 12,364 | 16,452 |
| `ibz_vec_4_scalar_mul_mod` | A | 7,647 | 11,509 | 15,317 | 7,394 | 11,257 | 14,972 |
| `ibz_mat_4x4_inv_with_det_as_denom` | A | 5,105 | 7,681 | 10,220 | 6,326 | 9,543 | 12,619 |
| `ibz_centered_mod` | A | 5,103 | 7,678 | 10,216 | 6,326 | 9,543 | 12,619 |
| `ibz_mod_not_zero` | A | 5,103 | 7,678 | 10,216 | 6,326 | 9,543 | 12,619 |
| `ibz_vec_4_copy_mod` | A | 5,103 | 7,678 | 10,216 | 6,326 | 9,543 | 12,619 |
| `quat_lattice_hnf` | A | 5,103 | 7,678 | 10,216 | 6,326 | 9,543 | 12,619 |
| `quat_lattice_add` | A | 2,552 | 3,840 | 5,109 | 3,810 | 5,741 | 7,586 |
| `ibz_mat_4x4_scalar_mul` | A | 2,552 | 3,840 | 5,109 | 2,468 | 3,756 | 4,993 |
| `ibz_mat_4x4_gcd` | A | 2,551 | 3,839 | 5,108 | 2,467 | 3,755 | 4,992 |
| `ibz_mat_4x4_scalar_div` | A | 2,551 | 3,839 | 5,108 | 2,467 | 3,755 | 4,992 |
| `quat_alg_coord_mul` | B | 2,551 | 3,838 | 5,107 | 2,466 | 3,754 | 4,991 |
| `quat_alg_norm` | B | 2,551 | 3,838 | 5,107 | 2,466 | 3,754 | 4,991 |
| `quat_lideal_create_principal` | B | 2,551 | 3,838 | 5,107 | 2,466 | 3,754 | 4,991 |
| `quat_lattice_mat_alg_coord_mul_without_hnf` | B | 1,277 | 1,920 | 2,555 | 1,234 | 1,878 | 2,497 |
| `quat_alg_conj` | B | 1,276 | 1,919 | 2,554 | 1,233 | 1,877 | 2,496 |
| `quat_sampling_random_ideal_O0_given_norm` | B | 1,276 | 1,919 | 2,554 | 1,234 | 1,877 | 2,496 |
| `quat_lattice_index` | A | 1,031 | 1,543 | 2,055 | 1,270 | 1,914 | 2,529 |
| `quat_lideal_reduce_basis` | C | 1,028 | 1,540 | 2,052 | 1,268 | 1,911 | 2,527 |
| `quat_alg_mul` | B | 1,027 | 1,539 | 2,051 | 1,266 | 1,910 | 2,525 |
| `ibz_mat_4x4_copy` | A | — | — | — | 1,266 | 1,910 | 2,525 |
| `ibz_mat_4x4_transpose` | A | — | — | — | 1,266 | 1,910 | 2,525 |
| `quat_lattice_dual_without_hnf` | A | — | — | — | 1,266 | 1,910 | 2,525 |
| `quat_lattice_reduce_denom` | A | 514 | 770 | 1,026 | 1,265 | 1,909 | 2,524 |
| `dim2id2iso_ideal_to_isogeny_clapotis` | C | 508 | 768 | 1,015 | 1,003 | 1,518 | 2,011 |
| `endomorphism_application_even_basis` | C | 741 | 1,125 | 1,497 | 933 | 1,415 | 1,879 |
| `quat_qlapoti` | C | 371 | 565 | 750 | 757 | 1,144 | 1,513 |
| `quat_lattice_contains` | C | 496 | 752 | 1,000 | 689 | 1,042 | 1,382 |
| `ibz_mat_4x4_eval` | C | 495 | 751 | 999 | 688 | 1,041 | 1,381 |
| `ibz_vec_4_copy` | C | 495 | 751 | 999 | 688 | 1,041 | 1,381 |
| `quat_lideal_mul` | C | 653 | 975 | 1,291 | — | — | — |
| `ibz_vec_4_copy_ibz` | C | 514 | 770 | 1,026 | 633 | 955 | 1,263 |
| `quat_lll_core` | C | 514 | 770 | 1,026 | 634 | 955 | 1,263 |
| `quat_lideal_norm` | C | 513 | 769 | 1,025 | 632 | 954 | 1,262 |
| `quat_lattice_alg_elem_mul` | C | 515 | 771 | 1,027 | 2 | 2 | 2 |
| `quat_lideal_prime_norm_reduced_equivalent` | C | 514 | 770 | 1,026 | — | — | — |
| `ibz_rounded_div` | C | 498 | 762 | 1,007 | 499 | 762 | 1,007 |
| `ibz_2x2_mul_mod` | C | — | — | — | 496 | 752 | 1,000 |
| `sign` | C | — | — | — | 496 | 752 | 1,000 |
| `ibz_vec_4_scalar_div` | C | 246 | 374 | 498 | 439 | 664 | 881 |
| `ibz_vec_4_scalar_mul` | C | 246 | 374 | 498 | 439 | 664 | 881 |
| `quat_alg_elem_copy` | C | 193 | 290 | 383 | 439 | 664 | 881 |
| `ibz_cornacchia_prime` | C | 254 | 378 | 502 | 255 | 378 | 506 |
| `matrix_application_even_basis` | C | 249 | 377 | 501 | 249 | 377 | 501 |
| `_change_of_basis_matrix_tate` | C | 248 | 376 | 500 | 248 | 376 | 500 |
| `ibz_from_bytes` | C | — | — | — | 248 | 376 | 500 |
| `set_decimal` | C | — | — | — | 245 | 373 | 497 |
| `ibz_mat_2x2_eval` | C | 191 | 290 | 381 | 192 | 290 | 383 |
| `ibz_vec_4_add` | C | 187 | 284 | 377 | 187 | 284 | 377 |
| `quat_alg_equal_denom` | C | 187 | 284 | 376 | 187 | 284 | 376 |
| `quat_qf_eval` | C | 145 | 209 | 270 | — | — | — |
| `ibz_to_bytes` | C | 142 | 208 | 267 | — | — | — |
| `quat_lideal_generator` | C | 141 | 207 | 267 | — | — | — |
| `ibz_vec_4_content` | C | 143 | 202 | 263 | 139 | 204 | 265 |
| `quat_alg_normalize` | C | 128 | 194 | 255 | 128 | 194 | 255 |
| `ibz_complex_mul` | C | 64 | 95 | 126 | 65 | 96 | 127 |

59 functions; 6 more wrote nothing above 64 bits and are left out. The file has every row, by operation.

| Largest value, bits | Key generation: `p248` | `p376` | `p500` | Signing: `p248` | `p376` | `p500` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Class A | 12,746 | 19,188 | 25,531 | 12,328 | 18,767 | 24,953 |
| Class B | 2,551 | 3,838 | 5,107 | 2,466 | 3,754 | 4,991 |
| Class C | 1,028 | 1,540 | 2,052 | 1,268 | 1,911 | 2,527 |

The largest value of class C is the Gram matrix of the ideal about to be reduced (`quat_lideal_reduce_basis`): 1,268, 1,911 and 2,527 bits, in signing. It is `2·b(N) + 4` at most for the ideal's norm `N`, at each set (the norm is the row `quat_lideal_norm`).

##### What section 2.1 commits the later stages to

The budget below is for these methods. Each is an obligation on the stage named, and that stage's review checks it. A stage that cannot meet one says so in its own section, and the width is derived again there.

- **Q1 (2b; superseded 2026-11-28, see above).** A left ideal of `O0` of norm `N` is held by a basis in Hermite normal form with numerators over the denominator 2 (the denominator of `O0`'s basis, 1.4.5). The lattice of numerators contains `2N·Z⁴`: `N·O0` lies in the ideal, and `2N·Z⁴` lies in `N·O0`. So the normal form is computed with the four vectors `2N·eᵢ` among the generators and every entry reduced modulo `2N` as it is made, which changes no lattice. The modulus is **fixed**: it is never divided by a pivot. No determinant is computed. This is not the reference's routine, nor the textbook modular algorithm: both work modulo a multiple of the lattice's determinant, here `4N²`, and divide it by each pivot as they go (`ibz_mat_4xn_hnf_mod_core`); given `2N` they give a wrong form (**Derived**, by hand through the reference's routine: the lattice `2Z ⊕ 2Z` with modulus 2 comes out as `diag(1, 2)`), and given `4N²` their intermediates are near `4b` bits, above the width.
- **Q2 (2b, 2d).** An ideal's norm is carried with it and never recovered from an index. An element that generates an ideal together with `N` is reduced modulo `N·O0` before it is used.
- **Q3 (2d; kept as the test oracle, superseded on the signing path 2026-11-28, see above).** The intersection of two left ideals of `O0` of coprime norms `N₁` and `N₂` is `N₂·I₁ + N₁·I₂`, one normal form of eight generators by the method of Q1 with the fixed modulus `2·N₁·N₂`, and no dual. (**Derived**: both terms lie in the intersection, and at each prime dividing `N₁` the sum is `I₁` and at each prime dividing `N₂` it is `I₂`.) The specialized signing path in 2.4 also accepts admitted secret ideals of composite odd norm. For a prime challenge degree `q`, Q4 gives coprimality because `s` has at most `e − 3` bits and `q > 2^(2e−6) > N`.
- **Q4 (stage 5; tested by admission since stage 2b, see above).** Key generation accepts a secret ideal only if its norm is below `2^B`, `B = ⌈L/2⌉ + 32`, and otherwise goes on searching. The same bound is tested wherever a secret key enters, so also when one is decoded: a replay of signing runs on keys imported from the reference (1.6). See "the secret norm" below.
- **Q5 (2c).** The reduction of a basis states, in its own section, the largest intermediate it holds, as a formula. Section 2.3 states it ("Widths of the reduction").

##### The budget, by consumer (Derived)

For an ideal `I` of norm `N`, with `b = b(N)`, under Q1 and Q2. An element of `O0` is `(x₀ + x₁i + x₂j + x₃k)/2` with integer numerators, and its norm is `(x₀² + x₁² + p·(x₂² + x₃²))/4`.

| # | Quantity | Consumer | Bound on its bits | Proven? |
| --- | --- | --- | --- | --- |
| 1 | An entry of the basis | 2b, 2d | `b + 1`: every entry of the normal form is in `[0, 2N]` | Proven; restated in 2.2.2 |
| 2 | An intermediate of the normal form with the fixed modulus `2N` (Q1) | 2b | `2b + 3`: a combination `u·x + v·y` of two entries below `2N` with cofactors of a greatest common divisor, at most `2·(2N)²`, before it is reduced | Proven for that method, and for no method that works modulo the determinant; 2b states its own |
| 3 | An entry of the Gram matrix of the basis, in the reference's scaling (`2·Σ wₖ·xₖ·yₖ`, weights 1, 1, `p`, `p`) | 2c | `2b + L + 4`: at most `16·(1 + p)·N²` | Proven. Not what 2c holds (2026-11-28): the reducer carries the form divided by `2T`, of about `b + 4` bits (2.3) |
| 4 | The same, when the normal form has its generic shape (two pivots near `N` in the coordinates of 1 and `i`, two pivots of 1 or 2) | 2c | `2b + 4` | Typical: the other shapes are a fraction near `1/N` of the ideals of a prime norm |
| 5 | An intermediate of the reduction | 2c | `9·M₀` in the normalized form (2.3, since 2026-11-28) | Stated in 2.3; **Open** until reviewed (Q5, O33) |
| 6 | The norm of a sampled trace-zero element with numerators below `N`; a coordinate of the product of two elements with numerators below `2N` | stage 3 | `2b + L + 4` | Proven |
| 7 | A product in the square root modulo `N` | stage 3 | `2b` | Proven |
| 8 | The step to an equivalent ideal `I·β̄/N`, for `β` in `I` of norm `N·n'`: a coordinate of `x·β̄` for `x` in the basis, and the product `N·n'` | 2d, stage 3 | `1.5·b + 0.5·b(n') + 0.5·L + 5` | Proven; below row 3 |
| 9 | The norm equation: a coefficient of the generator, the target, the lattice of dimension 2, the values given to Cornacchia | stage 3 | `2.5·L + 80`, with the bounds of R2 (17 bits, 20,000 steps) and an ideal of norm below `2^(⌈L/2⌉ + 2)` | Proven, given a reduced basis in 2c's sense |
| 10 | The translation: a coordinate of an endomorphism of norm `d₁·d₂ < 2^(2e)`, its product with a matrix entry below `2^e`, a degree times a norm | stage 4 | `e + b + ⌈L/2⌉ + 4` | Proven, as row 9 |

Row 3 is the largest of this budget. Ours does not hold it (see row 3). A reducer that carried the reference's Gram matrix would reach it twice: by key generation, which reduces the ideal of norm `D`, and by signing, which reduces the intersection of the ideal of norm `q` with the secret ideal. So with `B` the bound on the secret norm's bits (Q4):

    need = max( 2·(2W + 1), 2·(2e − 5 + B) ) + L + 4,    B = ⌈L/2⌉ + 32

| Set | `L` | `W` | Key generation: `2·(2W + 1) + L + 4` | Signing: `2·(2e − 5 + B) + L + 4` | `need` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `p248` | 251 | 256 | 1,281 | 1,553 | 1,553 |
| `p324` | 326 | 384 | 1,868 | 2,006 | 2,006 |
| `p376` | 383 | 384 | 1,925 | 2,329 | 2,329 |
| `p500` | 505 | 512 | 2,559 | 3,069 | 3,069 |
| `p664` | 669 | 768 | 3,747 | 4,053 | 4,053 |

Signing binds at all five. Key generation comes nearest at `p324` and `p664`, where `W` is large beside `L`.

What was measured, beside the bound (**Ran**; bits):

| Quantity | Bound | `p248` | `p376` | `p500` |
| --- | --- | --- | --- | --- |
| `D`, key generation's first norm (`quat_lideal_norm`) | `2W + 1` | 513 of 513 | 769 of 769 | 1,025 of 1,025 |
| `q` (the exporter's `sign`, the subtraction) | `2e − 5` | 491 of 491 | 747 of 747 | 995 of 995 |
| The largest candidate for the secret norm | `B = ⌈L/2⌉ + 32` | 143 of 158 | 207 of 224 | 268 of 285 |
| The norm of signing's intersection (`quat_lideal_norm`) | `2e − 5 + B` | 632 of 649 | 954 of 971 | 1,262 of 1,280 |
| Gram matrix, key generation (`quat_lideal_reduce_basis`) | row 3: `2·(2W + 1) + L + 4` | 1,028 of 1,281 | 1,540 of 1,925 | 2,052 of 2,559 |
| Gram matrix, signing (`quat_lideal_reduce_basis`) | row 3: `2·(2e − 5 + B) + L + 4` | 1,268 of 1,553 | 1,911 of 2,329 | 2,527 of 3,069 |
| The reduction's integers (`quat_lll_core`), signing | row 5: none | 634 | 955 | 1,263 |
| The step to the shortest equivalent ideal and the norm equation (`quat_qlapoti`, whose row has `quat_lideal_shortest_equivalent` and a `quat_lideal_mul` inlined), signing | rows 8 and 9; row 8 is the larger | 757 of 1,168 | 1,144 of 1,750 | 1,513 of 2,305 |
| The same function in key generation, where the ideal's norm is small and the norm equation's own values are its largest | row 9: `2.5·L + 80` | 371 of 707 | 565 of 1,037 | 750 of 1,342 |
| The translation (`dim2id2iso_ideal_to_isogeny_clapotis`), signing | row 10: `e + b + ⌈L/2⌉ + 4` | 1,003 of 1,027 | 1,518 of 1,543 | 2,011 of 2,037 |

##### The secret norm

Key generation replaces the ideal of norm `D` by an equivalent one of small prime norm: an element `β` with coefficients in `[−64, 64]` (item 22) on a reduced basis, whose norm divided by `D` is prime. That prime is the secret ideal's norm, and signing's largest value grows with twice its length.

- **Typical.** The four reduced basis vectors have norm near `D·√p`, and a combination of them with coefficients up to 64 has up to `2^16` times that, so the secret norm is near `2^16·√p`: about `L/2 + 16` bits. Measured, the largest candidate tested for primality over 256 key generations a set has 143, 207 and 268 bits, which is `L/2` plus 17.5, 15.5 and 15.5.
- **Proven.** Only that the product of the four vectors' norms is at most `4·p²·D⁴` for an LLL-reduced basis (with the constant of the parameter 3/4; 2c fixes its own), and each is at least `D`, so one of them can be as long as `4·p²·D`, and the secret norm can have `2L + 18` bits. That happens when the ideal's class has very short elements, which is to say when the key's curve is joined to `E0` by an isogeny of very small degree. Its probability is not computed here.
- **The rule proposed (Q4).** Key generation refuses a candidate norm of more than `B = ⌈L/2⌉ + 32` bits and goes on to the next draw. `B` is 15 to 17 bits above the largest candidate seen. With it row 3 is a proven bound for signing; without it the proven figure would be `4e + 5L + 30` bits, about half as much again.
- **What it does to replay.** The reference has no such test. A replay of its key generation differs from it only at a seed where it accepts a norm above `2^B`, and none was seen. This is for stage 5's section to adopt or replace, and it is in the report of this part.

##### What `sqisign-rs` does (Read)

`sqisign-rs` at `7a4a01b` has one integer type, `Ibz<const N: usize>` (`crates/sqisign-rs/src/mp/mod.rs`), and **one `N` for each parameter set**, used by every layer: `IBZ_NLIMBS` is 30, 40 and 55 at `p324`, `p500` and `p664` (`crates/sqisign-rs/src/precomp/p324_3.rs`, `p500_27.rs`, `p664_17.rs`). A per-purpose length exists only as a bit bound carried inside each value, not as a type.

- **Its rule** (`tools/gen-precomp/src/emit.rs`, `ibz_nlimbs`): `5·⌈log₂ p / 64⌉` limbs, which its comment attributes to the SQIsign reference, "or more if a reduced ideal needs it. The constant-time reduction of an ideal of norm bound `nb` needs `2 (nb + 3) + log2 p + 3` bits". It takes the largest of three counts: the reference's, the intersection salt-PRISM reduces, and the ideal SQIsign's key generation reduces. The same comment says the rule of five falls short at the two round-2 primes it keeps for comparison, which are ours: "`p248_5`: 21, `p376_65`: 31", against 20 and 30.
- **The same dominant term.** Its `2·(nb + 3) + log₂ p + 3` is row 3 above with five bits more. So the two derivations agree on what binds: the Gram matrix of the ideal to be reduced. This section's row 3 was derived before that comment was read; the agreement is a check and the formula here is not taken from it.
- **Its figures are not ours.** Its norms are SQIsign's and salt-PRISM's: an ideal of norm about `p·2^(2λ)` in key generation, and an intersection with an ideal of norm below `2^(2λ + 128)`. Ours are `D`, above `p²`, and an intersection with an ideal of norm near `p²`. Its formula with our norms gives 25, 32, 37, 49, 64 limbs at the five sets, against 25, 32, 37, 48, 64 for `need`.
- **What its type does on overflow**: nothing reports it. `mul` drops the limbs above the container and caps the bound it carries, and `add` caps the bound likewise (`mp/arith.rs`); the container is sized "so no honest computation ever reaches the top of the container" (`mp/mod.rs`). Ours reports it (2.1.3).

Credited in `docs/lab/CONTRIBUTIONS.md`. An oracle for the choice, and not its source.

##### The rule proposed

**Default width for each parameter set**, public or secret. Since 2026-11-28 it is the width of stages 3 to 5 only: stages 2b to 2d use the narrower, statically selected widths of 2.2.4, 2.3 and 2.4.1, and no code uses this one yet ("where this budget stands", above).

    LIMBS = ⌈need / 64⌉ + 1

| Set | `need`, bits | `LIMBS` | Width, bits | Spare bits above `need` | Spare above the largest value of class C measured |
| --- | ---: | ---: | ---: | ---: | ---: |
| `p248` | 1,553 | 26 | 1,664 | 111 | 396 |
| `p324` | 2,006 | 33 | 2,112 | 106 | not measured |
| `p376` | 2,329 | 38 | 2,432 | 103 | 521 |
| `p500` | 3,069 | 49 | 3,136 | 67 | 609 |
| `p664` | 4,053 | 65 | 4,160 | 107 | not measured |

- **Why one default.** A second, narrower width for the values that are never multiplied together would make most operations cheaper and every signature of every function carry a choice. The first signer is to be correct (S6); the cost of one width is recorded here and is a question for the last stage, with the timings.
- **What one width costs.** A multiplication is `LIMBS²` limb products whatever the operands hold, so 676, 1,089, 1,444, 2,401, 4,225 limb products at the five sets, where most operands fill well under half of the width.
- **The spare limb** is the margin: between 67 and 111 bits above `need`. It is there for the constants of rows 2 and 8, which are stated to within a few bits, and it is all the reduction's intermediates (row 5) have until 2c states them.
- **At `p324` and `p664`** nothing is measured. The formula is the same derivation with their `e`, `L` and `W`, and the spare is 106 and 107 bits. What cannot be checked there until our own signer runs is the typical-case figures (row 4, the secret norm), which enter the formula only through `B`, a bound key generation enforces.
- **The width is the consumer's.** The integer crate is generic in the number of limbs and names no parameter set. A later stage that needs another width at a set changes one constant and says why in its section.
- **Exceeding the width is an error the caller sees.** It is never a wrap and never a truncation: 2.1.3 says how each type reports it.

##### Bounds not proven

1. **The reduction's intermediates** (row 5, Q5; stated in 2.3 since 2026-11-28 and not yet reviewed). The reference reduces with floating-point Gram–Schmidt coefficients (`lll/l2.c`) and exact integer updates of the basis and the Gram matrix. In 6,912 runs the largest integer it wrote was within two bits of the largest norm (`quat_lll_core` in signing: 634, 955, 1,263 bits, against norms of 632, 954, 1,262), so about the length of a basis entry. But no bound on a size-reduction coefficient is proven here, and ours is not written.
2. **The secret norm** (Q4): typical `L/2 + 16`, proven only `2L + 18`. The budget assumes the rule of Q4.
3. **The generic shape of a normal form** (row 4). Not used: the budget takes row 3, which is proven.
4. **Anything at `p324` and `p664`** that is typical and not proven, for want of a signer to measure. The same two items, 1 and 2.

Because of items 1 and 2 an overflow is, for now, a path the signer can take. That is temporary, and it is not the design. The aim: once stage 5 has Q4 and stage 2c has Q5, an overflow in signing is unreachable by proof. Abandoning the attempt and drawing again is then the defence if that proof is wrong, and nothing more. A retry caused by an overflow that depends on a secret is a channel: how often the signer retries would show something of the key. Until both obligations are met, the ledger holds this as open (O33).

#### 2.1.3 The two types

A public integer, `Int<N>`, and a secret integer, `SecretInt<N>`, of `N` limbs each. The crate proposed is `prism-int`.

**What they share.**

- **Sign and magnitude.** `N` limbs of 64 bits hold the magnitude, least significant first, and a sign is held beside them. The range is symmetric, `−(2^(64N) − 1)` to `2^(64N) − 1`, so negation and the absolute value cannot overflow, and zero has one representation, with the sign of a non-negative number. (Two's complement has one more negative value than positive, and negating it overflows.) In the secret type the sign is a secret bit. An addition does not look at the signs to choose its work: it computes the sum of the magnitudes and both orders of their difference, and selects among the three in fixed time. After every operation the sign of a zero magnitude is set to non-negative by a mask and without a branch; otherwise a negative zero would be unequal to zero.
- **Not `Copy`.** A value is 208 to 520 bytes, and a secret one must not be duplicated by an assignment. Both are `Clone`.
- **Wiped on drop, both.** See below.

**The public type** has the variable-time operations of 2.1.4, `PartialEq`, `Eq`, `Ord` and `Hash`. An operation whose result does not fit returns an error and no value.

**Neither type prints a value.** A declassified secret lives in `Int<N>`, and an `assert_eq!`, an `unwrap` or a `{:?}` on an error path would print it. So `Debug` of both types prints the type's name and no value, neither has `Display`, and no error of either type carries a value. A value the caller knows to be public (a constant, a test's operand) is formatted by a method with a name of its own, `Int::public_hex`, which the secret type does not have.

**The secret type.**

- A `Debug` that prints no value (above), no `Display`, no `PartialEq`, `Eq`, `Ord` or `Hash`, no `AsRef`, `Deref` or `From` into the public type, no serialization, and no method that formats its value.
- Its operations are those whose time depends on `N` alone: addition, subtraction, negation, schoolbook multiplication, shifts by a public amount, selection between two values by a secret bit, and comparison and equality that return a secret bit. Stage 2c adds secret bit length and shifts, fixed 128-by-64 division, signed word multiplication, explicitly modular low-magnitude operations, exact width conversions, and secret predicate composition. A secret bit is a type of this crate, `SecretBit`. It is not a `bool` and does not convert to one, because a caller who may branch on comparisons with public values recovers the integer one bit at a time.
- **Overflow, without a branch on the value.** A secret integer carries one more secret bit: *overflowed*. An operation whose true result does not fit sets it, and every operation passes it on from its operands. Multiplication forms all `N²` limb products and sets the bit if any of them lands above limb `N`. A `SecretBit` carries the mark too: a comparison or an equality of a marked integer gives a marked bit, and a selection or a swap by a marked bit marks what it returns. A selection passes on the mark of the value it selects and not of the other: the result is a copy of one operand, and it is as good as that operand. Bytes that do not fit `N` limbs set the mark as well: the secret type has no constructor that returns an error. The prototype also uses `mark_if` to fold a secret admission failure into the same mark. The mark is read at the exits below and nowhere else, and **each of the three** returns an error and no value when it is set. So a secret computation runs the same instructions whether it overflows or not, and a caller can obtain neither a wrapped value nor a clean bit computed from one. Step 2 has a test for each operation that the mark is passed on.
- **The error is itself a disclosure.** To learn that an overflow happened is to learn something about a secret. It has a treatment like any other exit: the one expected is **U**, unreachable by proof, once Q4 and Q5 hold (see "bounds not proven"). Until then each exit's row says so.
- **Three exits, each with one name, and no other.** `SecretInt::declassify` gives the public integer: every operation the secret type does not have (general division, a greatest common divisor, inversion, a square root, a valuation) is reached through it. `SecretBit::declassify` gives a `bool`: every branch on a secret comparison is reached through it. `SecretInt::export_le_bytes` writes the magnitude into a buffer the caller owns and the sign into a byte beside it: the secret key's encoding (stage 5) and a scalar handed to the curve layer (stage 4) are reached through it. It has a second refusal, which step 2 found it needs: a buffer shorter than the magnitude (`SecretError::DoesNotFit`). Cutting the value short would be a silent truncation, and requiring a buffer of the full width would make every caller cut it short themselves. That refusal shows something of the secret too, and it is treated as the overflow error is: the row's last column covers both. CI counts the call sites of the three names outside the crate and requires the count to equal the number of rows of the table below (`scripts/ci/check_secret_exits.py`; the count is by method name, and `declassify` is one name for two of the three). The brief asked for one conversion with one name; the other two are here because without them a secret would leave by a door the table does not count.

**The secret-treatment table.** One row for each call site of an exit: the file and function, which exit, what leaves, why the operation needs it, and the treatment it gets at the last stage (G4), one of four, and the treatment of its overflow error:

- **F**: a fixed-time routine replaces the variable-time one;
- **I**: an argument that the value, or what the routine's time shows of it, is independent of the secret key and of anything a signature does not already show;
- **B**: blinding, so that the declassified value is a masked one;
- **E**: export, for `export_le_bytes` only: the bytes go to a layer that holds them as secrets, and that layer's section says how.

And for the error an exit returns when the overflow mark is set, **U**: a proof that the mark cannot be set at that call site, and, for `export_le_bytes`, that the value fits the buffer it is given.

| # | Stage | Call site | Exit | What leaves | Operation | Treatment at the last stage | Its overflow error |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 2c fixture | `prism-ideal/tests/support/signer_fixtures.rs::fixture_bit` (through `check_bit` and `public_bit`) | SecretBit::declassify | Predicate on public oracle data | Compare a public fixture: the basis, the form, the half-tie control, and the norm-and-root HNF generators; and find the count at which a public corpus row first tests terminal | I, public fixture only | Fail the fixture |
| 2 | 2c fixture | `prism-ideal/tests/support/signer_fixtures.rs::check_invalid` | SecretInt::declassify | Refusal on an invalid public input | Check every returned coordinate and form entry | I, public fixture only | Expected on this negative control |
| 3 | 2b/2d ideal component | `GuardedIdeal::admit` | SecretBit::declassify | Aggregate validity of the generated or imported ideal component | Admit the candidate or decoded component | I, reject the candidate or refuse import | Refuse admission |
| 4 | 2d fixture | `prism-ideal/tests/support/lattice.rs::public_fixture` | SecretInt::declassify | Numerators and carried norm of a public test intersection | Compare the full integer lattice with Q3 | I, test binary and public vectors only | Fail the fixture |
| 5 | 2b unit test | `geometry::tests::left_action_on_order_basis_and_fractional_inputs` | SecretBit::declassify | Agreement on public basis vectors and fractional inputs | Check the order action and exact division | I, test binary only | Fail the fixture |
| 6 | 3c fixture | `prism-norm-equation/tests/support/fixture.rs::public_fixture` | SecretInt::declassify | A pair and form Stage 2 computed from the oracle's public ideals, which are made from a fixed stream and hold no key | Compare with the oracle; and tell a marked output from one that is not (O-3.2) | I, test binary and public vectors only | It is the control: a wrong root's outputs are marked |
| 7 | 3c, F9, and 3d, F10 (X2 of 3.9) | `prism-norm-equation/src/equivalent.rs::leave`, the one site, called by `shortest_equivalent` and by `norm_equation` on each of thirteen integers | SecretInt::declassify | The terminal pair and form of the input ideal and its norm `T`. In signing this is the intersection, a function of the key and of the response; in a test it is a public fixture | Exact divisions by `2T` and `4T`, and comparisons, which the secret type does not have (2.4.2) | **Not chosen.** F, I or B at the last stage (G4, G8); 3.9 lists the constructs that follow this exit. Until then the stage is labelled not constant time (3.10) | Returned to the caller as `Invariant`, with no retry: a marked value is Stage 2 saying its own checks failed. U once Q4 and Q5 hold |
| 8 | 3c, F8 (X1 of 3.9) | `prism-norm-equation/src/candidate.rs::enter`, called by `small_prime_equivalent` on each of twelve integers | SecretInt::declassify | The terminal pair and form of the input ideal, of prime norm `T`. In key generation `T = D` and the ideal is the one the sampler drew: the key's class. In a test it is a public fixture | The form's value on a candidate, exact divisions by `2T`, a primality test and comparisons, which the secret type does not have (3.5.2) | **Not chosen.** F, I or B at the last stage (G4, G8); 3.9 lists the constructs that follow this exit (H9). Until then the stage is labelled not constant time (3.10) | Returned to the caller as `Invariant`, with no retry: a marked value is Stage 2 saying its own checks failed. U once Q4 and Q5 hold |

Signing accumulates admission failures without a new exit. At the existing signature exits, an invalid invariant fails the operation. Only key generation may draw another candidate. Decoding must pass the admission of 2.2.3 before a key can supply an intersection. A Gram determinant alone certifies neither the source ideal nor its closure under the order.

**Both types are wiped, and why this is more than the brief asked.** The brief asks that the secret type be wiped on drop. But in the first signer a declassified value is still a secret: it is a copy of one, held in the public type so that a variable-time routine may take it. If the public type were not wiped, S6's "wipes its secrets" would fail at every row of the table. So the proposal is that `Int<N>` is wiped on drop too. The cost is one pass over the limbs at each drop. A wipe on drop clears the place a value was dropped from. It does not clear the bytes a move left behind on the stack, and without `unsafe` nothing here can; step 2 states what its tests can show of this and what they cannot. What then separates the types is what S6 and plan 2.4 ask of them: which operations exist, and what may be printed or compared.

**The barrier rule.** A 0 or 1 that is made from secret limbs by a zero test, a comparison or a carry passes the register barrier of `prism-ct-barrier` before it is combined with another bit, and every mask is made by `mask_from_bit`, which is behind the same barrier. A bit that is read from a limb by a shift and a mask, or that is a stored sign or mark, needs no barrier of its own: it is not the result of a test, and the compiler has no comparison to turn into a branch. The rule exists because of ledger O49. The sign of a result is `negative & (magnitude is not zero)`. The zero test was written without a branch and had no barrier, and at P248 on x86-64 the compiler joined the test and the `&` into a conditional jump on the magnitude. The rule is the defence that does not depend on the build: a compiled-code check sees the builds it is run on and no others (2.4.1, "The compiled code").

Every place in `prism-int` that makes such a bit or a mask from secret limbs, and what it does (**Checked on dev** for the three paths the Memcheck check of 2.4.1 runs: admission, signing intersection and guarded reduction; **Unproved** elsewhere: the table was made by reading `secret.rs`, `secret_steps.rs` and `limbs.rs` in full, and no script checks it):

| Where | The bit or mask | Barrier, or why none |
| --- | --- | --- |
| `is_zero` | Whether a limb, or the OR of several, is zero | Barrier, inside the function. Its callers are the sign of every result (`from_parts`, `resize`), equality, `low_bits_zero`, the bit length, and the overflow mark of a product, a left shift, a word product, a secret shift, a narrowing and an import of bytes |
| `opaque_bit` in `add_signed` | The carry out of the sum of two magnitudes, combined with "same sign" into the overflow mark | Barrier |
| `opaque_bit` in `div_word` | Whether the high word is at least the divisor, which is the quotient's overflow | Barrier |
| `select_limbs`, `select_flag` | The mask of every selection, swap, signed addition and comparison | `mask_from_bit` |
| `shift` | The masks of each stage of a shift by a secret count, and of a count past the width | `mask_from_bit` |
| `bit_length` | Whether a limb is not zero, as the mask that keeps its length | `is_zero`, then `mask_from_bit` |
| `div_word` | Each of the 64 steps computes `take` with one comparison of the 65-bit numerator (held in a `u128`) with the divisor. | `mask_from_bit` masks the subtraction. The bit shifted into the quotient is data. The source gives no guarantee that the comparison compiles without a branch. The taint check and assembly scan check the compiled code. At `8cab078` the reviewer found `cmp`, `sbb`, `setae` on x86-64, with only the loop counter branching. |
| `add_signed`, `ct_lt` | The borrows of the two differences | None of their own: each is used only as the selector or as an operand of `select_limbs` or `select_flag`, whose mask is behind the barrier |
| `is_odd`, `magnitude_bit`, `is_negative` | One bit of a limb, or the stored sign | None: read by a shift and a mask, with no test. `magnitude_bit` stays public in `prism-int` ([Rick’s ruling](lab/NOTEBOOK.md#2026-12-22--integer-step-contracts-and-signer-rulings)). |
| `SecretBit::and`, `or`, `not`; `mark_if`; the OR of marks in every operation | Bits already made | None: `&`, `\|` and `^` of stored bits. A bit that came from a test passed the barrier where it was made |
| `limbs::add`, `sub`, `mul`, `shl` | Carries and borrows between limbs, and the lost high part | None inside the loops: each is added or ORed into the next limb as data. The carry and the lost part that leave the function pass the barrier in the caller (rows 1 and 2) or are used only through a mask (row 8) |

The three exits branch on a secret by design and are the rows of the secret-treatment table above, not of this one.

**What is not claimed.** This part does not claim constant time. The secret type's operations are *shaped* for it: no branch and no index on a secret limb is written. Whether the compiled code keeps that shape is measured at the last stage (ledger O6), where the claim is made or not.

#### 2.1.4 Operations and conventions

An operation with no consumer is not built. The consumers are the later stages, named as the reference names the work: each row gives the reference function that needs the operation on our path (1.2), read at the pin.

"Replay" marks a convention that a value compared with the reference in stage 5's replay depends on. The others are ours to choose. *2026-12-24 (R8):* no byte replay of the reference is made in any stage. The column now marks the conventions a test-only comparison of values with the reference depends on; of stage 3's, that is the square root's choice of root and not the draws.

**On both types** (fixed time in the secret type; the public type's may be variable):

| Operation | Convention | Consumer |
| --- | --- | --- |
| From a `u64` or an `i64`; zero and one; the secret type from a public value | They always fit | constants; every stage |
| From little-endian bytes of the magnitude | Public type: a value that does not fit `N` limbs is an error. Secret type: it sets the overflow mark. The public type is also made from little-endian limbs and a sign | stage 3 (sampling), stage 5 (the secret key) |
| Addition, subtraction, negation | Exact, or overflow | every stage |
| Multiplication | Schoolbook, exact, or overflow | every stage |
| Shift left by a public count | Exact, or overflow if a set bit leaves | powers of two (`ibz_pow` is called only with base 2) |
| Shift right by a public count | Of the magnitude: rounds toward zero, as `ibz_div_2exp` | 2c (`quat_lideal_reduce_basis` halves a diagonal) |
| Selection, and swap, by a bit | Secret type only: by a secret bit, fixed time. The public type needs neither: a branch and `core::mem::swap` | 2c, stage 3 |
| Equality, and comparison | Secret type: return a secret bit. Public type: `Eq`, `Ord` | every stage |

**On the public type only** (variable time):

| Operation | Convention | Replay | Consumer |
| --- | --- | --- | --- |
| To little-endian bytes of a stated length | Of the magnitude; an error if it does not fit. How a sign is encoded is the caller's format. (The secret type's is its exit, `export_le_bytes`, 2.1.3) | — | stage 5 (the secret key), stage 4 (scalars for the curve) |
| Sign, is zero, is odd, the low `k ≤ 64` bits of the magnitude | The low bits are of the magnitude, with the sign given separately. The reference's `ibz_get` returns the low 31 bits with the sign, and its callers then take `& 1`, `& 3` or `& 7`, which for a negative value in C's two's complement is the residue modulo 2, 4 or 8. Ours offers that residue directly: "modulo `2^k`, non-negative" (`residue_pow2`), beside the low bits of the magnitude (`low_bits`). A count above 64 is an error | Yes: `quat_qlapoti_check_mod_condition`, `get_endtype`, `quat_elem_is_odd_norm` (`qlapoti.c`) branch on these residues | stage 3 |
| Bit length | Of the magnitude; 0 for zero | — | 2c (if the reduction scales by a length), stage 3 |
| Division with remainder, truncating | Quotient rounded toward zero, remainder with the sign of the dividend (`ibz_div`, GMP's `tdiv`). Division by zero is an error | Yes: `quat_change_to_O0_basis` and the Euclidean loop of `ibz_cornacchia_prime` divide possibly negative values this way | 2b, 2d, stage 3 |
| Division with remainder, floor | Quotient rounded down, remainder with the sign of the divisor (`ibz_div_floor`) | Yes: `quat_qlapoti` (the target `m`); not in the normal form, whose result is canonical | 2b, stage 3 |
| Remainder, non-negative | In `[0, |m|)` whatever the signs (`ibz_mod`, GMP's `mpz_mod`) | Yes | 2b, stages 3 to 5 |
| Remainder, centred | In `(−m/2, m/2]` for `m > 0` (`ibz_centered_mod`: zero is 0, and the half is positive) | No: it is internal to the normal form | 2b |
| Division, rounded to nearest | The quotient nearest `a/b`, and a tie goes **toward zero** (`ibz_rounded_div`, `qlapoti.c`: it corrects the truncated quotient only when twice the remainder is strictly greater than the divisor) | Yes: the closest-vector step and the dimension-2 reduction of `quat_qlapoti` | stage 3 |
| Exact division | An error if the remainder is not zero | — | 2c (the Gram matrix divided by the norm), 2d |
| Greatest common divisor | Non-negative; `gcd(0, 0) = 0` | — | 2b, 2d, stage 3 |
| Extended greatest common divisor | `g = u·a + v·b`, `g ≥ 0`, with the cofactors of the Euclidean algorithm on the magnitudes, each given its operand's sign, so `|u| ≤ |b|/g` and `|v| ≤ |a|/g` when neither operand is zero (when `b` is zero they are `(±1, 0)`, which the first draft's bound did not allow for). The reference adds a normalization of its own, `ibz_xgcd_with_u_not_0`, on top of GMP's | No (**Derived**): the cofactors are used only inside the normal form, and the Hermite normal form of a lattice of full rank is unique, so its entries do not depend on them | 2b |
| Inverse modulo `m > 1` | In `[1, m)`; **none**, as a value the caller must handle, when `gcd(a, m) ≠ 1` (`ibz_invmod` returns 0 then) | Yes | stage 3 (`quat_qlapoti`), stages 4 and 5 (the inverses of `d₁` and of `s` modulo `2^e`) |
| Square root, floor | `⌊√a⌋` for `a ≥ 0`; an error for `a < 0` (`ibz_sqrt_floor`) | — | stage 3: `⌊√p⌋` in `quat_qlapoti`, once a set, which may become a constant |
| Square root, exact | The root, or none when `a` is not a perfect square, a negative `a` included (`ibz_sqrt` returns 0 and writes nothing then) | Yes | stage 3 (`ibz_cornacchia_prime`) |
| Jacobi symbol `(a/n)` | For `n` odd and positive; an error otherwise. −1, 0 or 1, and 0 exactly when `gcd(a, n) ≠ 1`. The reference's `ibz_legendre` is GMP's Legendre symbol, called once, with a probable prime below; the two agree there | Yes: one call, `ibz_cornacchia_extended` | stage 3 |
| Modular multiplication and exponentiation, modulus odd | Results in `[0, m)`. The modulus has at most half the width's bits, so that a product of two residues fits; a wider modulus is an error. The largest modulus on our path is `D`, of `2W + 1` bits | — | stage 3: the modular square root, and the primality test |
| Two-adic valuation | The number of trailing zero bits; **none** for zero. (The reference's `ibz_two_adic` has no caller. For zero, GMP's `mpz_scan1` returns the largest `unsigned long`, which the reference returns as an `int`: −1) | — | stage 3 (the strong probable-prime test) and stage 4 (the content of an endomorphism, which the reference removes by repeated halving, `id2iso.c`) |

**Not in this crate, and why:**

- **The modular square root** (`ibz_sqrt_mod_p`) is stage 3's, built on modular exponentiation here. Replay depends on **which root** it returns. In the reference: for a modulus that is 3 modulo 4 it is `a^((m+1)/4)`; for 5 modulo 8 it is `a^((m+3)/8)` when `a^((m−1)/4)` is 1, and `2a·(4a)^((m−5)/8)` otherwise; for 1 modulo 8, Tonelli–Shanks with the least non-residue from 2 up. For `a` divisible by the modulus it writes 0 and reports **no root**, so the sampler that calls it draws again (`intbig.c`, `ibz_sqrt_mod_p`). Both moduli of ideal sampling are 3 modulo 4 at every set: `D` is, at all five (**Derived**: each is `2^(2W)` plus 75, 183, 183, 643 or 75, 1.7, and each of those is 3 modulo 4), and `q = 2^(2e−5) − s²` with `s` odd is 7 modulo 8 (**Derived**). The other two branches are reached from Cornacchia, whose primes are 1 modulo 4.
- **Random integers** (`ibz_rand_interval` and its three relatives) are stage 3's. Replay depended on how bytes become an integer, draw by draw; since R8 (2026-12-24) nothing is replayed and the draws are ours (3.3, F1). From this crate they need: an integer from little-endian bytes, the bit length, a mask to that length, comparison, addition.
- **Primality** (`ibz_probab_prime`, item 20) is stage 3's, where it is F3: the verifier's Baillie–PSW in `prism-prime`, which is deterministic and has no rounds (3.3; R11). From this crate F3 takes the operand as little-endian bytes.
- **`ibz_pow`** with a base other than 2, **`ibz_pow_mod`** as a public function, **`ibz_mod_ui`**, **`ibz_two_adic`**, the string conversions and `ibz_conditional_assign`: no caller on our path (**Read**: `grep` over `src`, tests and benchmarks excluded).
- **Rationals** (`ibq_t`, `rationals.c`) and the floating-point type of the reduction (`dpe.h`): 2c decides whether it has either.

#### 2.1.5 The existing integers

`prism-prime` has a private natural number, `Nat<W>`, for the Baillie–PSW test of the challenge degree: unsigned, of the width `ParameterSet::Degree` names, with Montgomery multiplication, a Jacobi symbol by a small integer, and loops that are all counted (**Read**). The verifier re-exports the crate as `prime`. The ideal layer calls it directly.

Could this layer serve it later? In part.

- The storage and the ring operations of `Nat` are a subset of the public type's.
- Its test is stage 3's primality test (F3, 3.3; R11): one implementation of one test. The reference's rounds (item 20) have no counterpart in it.
- Against merging into `prism-int`: `Nat` is generic over a width trait of `prism-field`, and the integer crate's wipe on drop is something the degree test does not need. The test is the crate `prism-prime`. The verifier re-exports it and the ideal layer calls it. Stage 3's integer primality is this test (R11).

Not merged into the integer crate. There is one primality test in the workspace (ledger O34, closed by R11).

#### 2.1.6 What the crate is (step 2 of this part)

**Ran** here means run on a build VM, x86_64, with Rust 1.97.1.

- **`prism-int`**: generic in the number of limbs, with one workspace dependency, `prism-ct-barrier`. `forbid(unsafe_code)`, `deny(missing_docs)`. Only the audited barrier precedes it in `scripts/ci/check_no_upward_edge.py`; it is in the research-boundary check; and the front crate re-exports it as `hazmat::int` behind a feature, `signer`, that is off by default (Rick's ruling, 2026-11-22). A default build of the front crate is the verifier alone: a node that only verifies compiles no signer code and none of its dependencies. `scripts/ci/check_consumer_build.py` holds that: the feature table is exactly `default = []` and `signer = ["dep:prism-int"]`, the default build graph holds none of `prism-int`, `zeroize` and `prism-ct-barrier`, and the graph with the feature holds all three. Signing and key generation will be behind the same feature. CI builds, lints, documents and tests the front crate in both configurations.
- **Dependencies.** `zeroize` 1.8.2 writes the zeros of the wipe so that the compiler may not remove them; it was already in the workspace's lock file. The register identity in `prism-ct-barrier` makes selection masks opaque on the two audited signing architectures. In the tests only: `num-bigint` 0.4.6 with `num-integer` and `num-traits`, the oracle. `cargo deny check` passes with all of them (**Ran**).
- **The limbs.** Carries are sums widened to `u128`. Every limb function (`limbs.rs`) does the same work whatever its operands hold, and the secret type is built on those functions alone: it calls no routine of the public type. A product is not held in `2N` limbs: every limb product that lands at or above limb `N` is gathered into one limb that is zero exactly when the product fits.
- **Division** is Knuth's algorithm D on limbs. Its correction of an estimated quotient limb is a loop counted to two, which is all the algorithm can need (each lowering adds the divisor's top limb, at least `2^63`, to the partial remainder, which then leaves its limb). A `while` would be the same on correct code and can spin for `2^64` rounds on a mutated one.
- **No loop ends on the word of the arithmetic alone** (the review of step 2). Four did: Euclid's algorithm in the greatest common divisor and in the extended one, Newton's iteration for the square root, and the reduction of the Jacobi symbol. Each is now counted to a bound from the width, and returns `IntError::StepBound` if the bound is reached first. Euclid and the Jacobi symbol: `2·BITS` steps, since from the second division on each remainder is below half of the one two before it, and the first divisor is below `2^BITS` (two neighbours of the Fibonacci sequence, the slowest operands, take about `1.44·BITS`). The square root: `BITS` steps, since the iteration starts within a factor of two above the root and at least halves its distance from it at each step, so `BITS/2 + 2` are enough (it takes about `log₂ BITS`). No operand reaches the refusal, so the public functions cannot test it. Each loop is in a private function that takes the count, and the crate's unit tests give it one too small: at one, two and three limbs and at the five widths they find the least count that answers, require the refusal at every count below it, and require that count to be the Fibonacci index less two for Euclid on the two largest neighbours the width holds, and within the bound for the others. A bound of `BITS + 2` in place of `2·BITS` fails that test at every width. Two signatures changed with it: the greatest common divisor returns a `Result`, and the exact square root a `Result` of an `Option`, so that a root that was not found is never reported as a number that has none. The error is a variant of its own and is not folded into another.
- **The surface** is `prism-int/surface.txt`, and `scripts/ci/check_int_surface.py` holds the sources to it and refuses any trait on the secret types that would let a value out.

**Tests** (**Ran**, debug with overflow checks, and release; CI runs both on x86_64 and aarch64).

- **Committed vectors**, `prism-int/tests/data/vectors.tsv`: 10,699 rows, written by `scripts/int_vectors.py` from Python's integers, with `--check` in CI. The file is 4.0 MB and is accepted on two conditions (Rick's ruling, 2026-11-22): it is left out of the crate's package, with the test that reads it (`exclude` in the manifest; `scripts/ci/check_consumer_build.py` reads `cargo package --list`), and it is written again only when an operation or a width is added, since each new copy is 4.0 MB more of history. Stage 2c appends 660 rows at the word, Gram and constructor widths. Every operation at one and two limbs, where the edges are taken in every combination, and at 26, 33, 38, 49 and 65 limbs. The test requires lines of every operation at every width, and a refused sum, difference, product, shift and byte string at every width. The division's lines include, at each of the five widths, operands that reach each of its corrections: the estimate of `2^64`, one lowering and two, the partial remainder leaving its limb, and the add-back. The script follows the crate's division step by step to find them, and takes nothing else from the Rust code. The secret type is run on the same lines.
- **Against an oracle**: both types against `num-bigint` on operands from a fixed stream, at one, two and three limbs and at the five widths.
- **Against the reference**: `scripts/c/int_conventions.c` reads the same vector file and gives each line's operands to the reference's `ibz_*` function for that operation, in the build the exporter uses: 26,299 comparisons over 18 functions, no difference (**Ran**; a step of CI's `c-vectors` job). That covers every convention marked "Replay" in 2.1.4, and `ibz_centered_mod`, `ibz_gcd`, `ibz_sqrt_floor` and the ring besides. The Jacobi symbol is compared with `ibz_legendre` at prime moduli only. So Python, the crate and the reference agree line by line, and the Rust tests link no C.
- **The overflow mark**: a test for each operation that it passes the mark on, from either operand and from both, and that each of the three exits refuses it (`tests/marks.rs`).
- **The secret type's promises** are `compile_fail` documentation tests, each beside a program that compiles and differs from it by the forbidden line alone: without that twin a `compile_fail` test passes on any error, a misspelt name included.
- **The wipe.** What safe code can show: that the wipe leaves zeros in the limbs, the sign and the mark, and that a drop of each of the three types runs the wipe (a counter that exists in test builds only). What it cannot show: the memory of a value after its drop, and what a move left behind on the stack. Scratch values of the division are wiped by their own wrappers.
- **The secret type's intermediates are wiped** (the review of step 2). An addition of secrets holds three magnitudes it selects from, and a product, a shift and a selection hold their results; none was wiped. Every value a secret operation names on its way to its result (limbs, a carry, a borrow, a flag) is now in a private wrapper that overwrites it with zeros when the operation returns, by any path; a selection writes into limbs its caller owns; and a swap copies into its operands in place and wipes the two values it selected. A unit test counts the wipes of each operation (ten for an addition, five for a comparison) and another shows the wrapper's wipe leaves zeros. **Not covered**, and stated in the type's documentation: what a limb function holds while it works and its result before the operation has hold of it (the limb functions are shared with the public type, return by value, and widen carries to 128 bits); the result of an operation in the place it was built before the move to its caller; a sign or a mark passed as an argument, and anything the compiler keeps in a register or spills; and the intermediates of the public operations run on a declassified value, but for the division's dividend. Safe code cannot clear these and the crate forbids the other kind; what the compiled code leaves is not measured.
- **Mutation** (**Ran**, cargo-mutants 27.1.0): 519 mutants in the first run, on two cores in 59 minutes: 432 caught, 17 missed, 17 timeouts, 53 unviable. Each miss and each timeout was removed by a test or by writing the code so that the mutant cannot exist (the notebook entry lists them), and one more miss of the second run likewise. On the final code: 497 mutants, 443 caught, 53 unviable, 1 missed, in 45 minutes (the second run, all six files), and that one removed and `division.rs` run again alone, 119 mutants, 113 caught, 6 unviable. So none is missed, none times out, and `docs/lab/MUTANTS.toml` has no entry for this crate. The nightly has the crate as a job of its own, `mutants-int`, dealt into four. The brief asked for it to join the layer job; there each of its mutants would run the tests of four packages that cannot reach it, and each verifier mutant would run its tests, so it is separate, and Rick ruled that it stays so (2026-11-22). The shard time is confirmed by the first nightly. After the review of step 2 (the counted loops and the wiped intermediates), the three files it changed were run again, `number.rs`, `secret.rs` and `error.rs`: 194 mutants, 144 caught, 50 unviable, none missed, none timed out, in 27 minutes on two cores. The crate's unit tests now run before the oracle's, which changes what catches a mutant of the other files first, so the whole crate was run again on the final code: 529 mutants, 455 caught, 74 unviable, none missed, none timed out, in 97 minutes with two at a time on a loaded VM.

**What the code showed of this section.** Four statements of 2.1.3 and 2.1.4 were incomplete, and are corrected above where they stand: the export needs a second refusal (a buffer shorter than the value); the cofactor bound of the extended greatest common divisor fails when an operand is zero; a selection passes on the mark of the value it selects, not of both; and the secret type has no constructor that can fail, so bytes that do not fit set the mark. No width and no convention changed.

The Stage 2c fixture exits are listed in 2.1.3 and counted by `scripts/ci/check_secret_exits.py`.

### 2.2 The ideal layer (stage 2b)

**Labels in sections 2.2 to 2.5.** Every normative statement carries one of four, and they replace the labels of 2.1 here:

- **Checked on dev**: proved or computed, with a test or script on `dev` that checks it, named in the sentence.
- **Checked on research**: proved or computed, with a checker that is on the `research` branch and not on `dev`. The sentence names the report and the checker; 2.5 lists each one for part D.
- **Measured**: observed on stated inputs, and no more general than they are.
- **Unproved**: no checker on `dev` or on `research`. Where an argument is written out it is given in full. An unproved statement the code depends on has a ledger row.

**Reviewed, 2026-11-28.** Two readers reviewed sections 2.2 to 2.4 at `327ccdf`. The first derived the statements independently and recomputed the tables with a script of its own; the second re-ran that script and checked five findings at source. Where a statement says *reviewed* it was derived by that review. Its label does not change, because the review's script is not in the repository: a label names a checker, and *reviewed* names a reading. The corrections that review found are made in place and dated.

#### 2.2.1 What the layer is for

It holds the one secret object the signer carries from key generation to every signature: the secret left ideal `I_s` of `O0`, of odd norm `N`. The layer says what such an ideal is as integers, and it decides whether integers it is offered are one. That decision is *admission*. Key generation offers a candidate and a key decoder offers what it decoded; both go through the same test and get the same verdict.

The layer computes no normal form and reduces no basis. It checks a normal form it is given. Reduction is 2.3, and the intersection with a challenge ideal is 2.4.

#### 2.2.2 The representation

**Numerators.** An element of `O0` is `(a + b·i + c·j + d·k)/2` with integers `(a, b, c, d)`, its *numerators*, in the order `(1, i, j, k)` (1.4.5). The numerators of `O0` are the lattice `Λ0 = {a ≡ d and b ≡ c modulo 2}`, of index 4 in `Z⁴`. The coordinates in the ordered basis `1, i, H, (1+k)/2`, with `H = (i+j)/2`, are `(A, B, C, D) = ((a−d)/2, (b−c)/2, c, d)`.

**Gaussian coordinates.** Write `z₁ = a + b·i` and `z₂ = c + d·i`. Then the element is `(z₁ + z₂·j)/2`, and left multiplication by a Gaussian integer multiplies both `z₁` and `z₂` by it. On numerators, left multiplication by `i` is `J(a, b, c, d) = (−b, a, −d, c)`. So `O0` is a module over `Z[i]`, and it is free of rank 2: `O0 = Z[i]·1 ⊕ Z[i]·H`, with numerators `(2, 0, 0, 0)` and `(0, 1, 1, 0)` (**Unproved**: their Gaussian determinant is 2, of squared magnitude 4, the index of `Λ0`).

For two numerator vectors `u = (u₁, u₂)` and `v = (v₁, v₂)` in Gaussian coordinates, `det(u, v) = u₁·v₂ − v₁·u₂`. The lattice `Z[i]·u + Z[i]·v` is the integer span of the four columns `u, Ju, v, Jv`, and its index in `Z⁴` is `|det(u, v)|²` (the index of a `Z[i]`-submodule of `Z[i]²` is the norm of its determinant).

**The action of `H`.** On numerators with `a ≡ d` and `b ≡ c`, left multiplication by `H` gives the numerators `(−B − m·C, A + m·D, A, −B)`, where `m = (p+1)/2` (**Unproved** from `i² = −1`, `j² = −p`, `ji = −ij`: `H·(z₁ + z₂j)/2 = ((i·z₁ − p·z̄₂) + (z̄₁ + i·z₂)·j)/4`. **Checked on dev**: `geometry::tests::left_action_on_order_basis_and_fractional_inputs` at `p = 11`). The halvings are exact only on `Λ0`. The remaining generator of `O0` needs no formula: `(1+k)/2 = 1 + i·H`.

**What a key's ideal consists of.** Three things, all secret:

1. **The norm** `N`, a positive odd integer. It is carried with the ideal and never recovered from an index (Q2).
2. **A Gaussian pair** `(u, v)`: two numerator vectors with `I = Z[i]·u ⊕ Z[i]·v`. This is what the arithmetic uses. For a key made by key generation it is the output of the reduction (2.3). For an imported key it is whatever pair the key holds that passes A10 and A11, which is a weaker condition (below).
3. **The column Hermite normal form** of the numerator lattice: four columns of `Z⁴`, upper triangular, with positive pivots and every entry above a pivot in `[0, pivot of its row)`. A lattice of full rank has exactly one. It is the ideal's canonical name: two keys hold the same ideal exactly when their normal forms are equal.

**Why a pair with three properties is an ideal (Unproved: argued here, no checker).** Let `N > 0` and let `L = Z[i]·u + Z[i]·v`. Consider:

- **P1.** `u` and `v` are in `Λ0`.
- **P2.** `|det(u, v)|² = 4N²`.
- **P3.** `H·u` and `H·v` are in `L`.

*If `I` is a left ideal of `O0` of reduced norm `N` and `(u, v)` is a `Z[i]`-basis of its numerators, then P1 to P3 hold.* P1 is `I ⊆ O0`. P3 is `H ∈ O0`. For P2: `I` is locally principal because `O0` is maximal, and a principal ideal `O0·α` has index `nrd(α)²`, so `[O0 : I] = N²` and the numerators have index `4N²` in `Z⁴`. Such a basis exists: `i ∈ O0`, so `I` is a `Z[i]`-module, torsion-free of rank 2 over a principal ideal domain, hence free.

*Conversely, if P1 to P3 hold then `L` is the numerator lattice of a left ideal of `O0` of reduced norm `N`.* By P1, `L ⊆ Λ0`, since `Λ0` is closed under `J`. By P2, `L` has full rank and index `N²` in `Λ0`. `L` is closed under `i` by construction. It is closed under `H`: for `α = x + y·i` and `w` in `{u, v}`, `H·i = −(1 + i·H)` gives `H·(α·w) = x·H·w − y·w − y·i·(H·w)`, which is in `L` by P3. Since `O0 = Z[i] + Z[i]·H`, `O0·L ⊆ L`. So `L` is a left ideal contained in `O0`, of index `N²`, and its reduced norm is `N` by the index formula above.

P3 is tested on `u` and `v` alone. The identity above shows that the images of `i·u` and `i·v` are then in `L` without a test.

**The normal form of an ideal (Unproved).** `N·O0 ⊆ I` (locally `N = ᾱ·α`), and the numerators of `N·O0` contain `2N·Z⁴`. So every pivot `d` divides `2N`, with `1 ≤ d ≤ 2N`; every entry above a pivot is in `[0, pivot of its row)`; and the product of the pivots is `4N²`. (Corrected 2026-11-28: this said every entry is below `2N`. A pivot can equal `2N`, as the first two of the generic shape do.) Reviewed.

**The generic shape.** When the normal form has pivots `(2N, 2N, 1, 1)` its columns are

    (2N, 0, 0, 0),  (0, 2N, 0, 0),  (x, y, 1, 0),  (2N − y, x, 0, 1)

for one pair `(x, y)` with `x` even, `y` odd, both in `[0, 2N)`, and `x² + y² + p ≡ 0` modulo `4N`. The ideal is `O0·N + O0·(x + y·i + j)/2`, the pair `(x, y)` is its *root*, and the first and third columns are a Gaussian pair for it (their determinant is `2N`). `hazmat::ideal::GenericHnf::from_norm_and_root` writes these columns from the norm and the root, and `GenericHnf::generators` returns that pair. It checks nothing, and its output is not an ideal's normal form until one of two functions has said so: `Basis::from_intersection` in the generic class tests the root's parity, its range and the congruence (2.3), and `GuardedIdeal::admit` tests the whole form. An ideal of another shape has no such pair in its first and third columns, and this layer offers no conversion for it: its pair is the caller's to supply.

How many ideals are generic (**Unproved**; reviewed, with an exhaustive count at `p = 3, 7, 11` and norms 3, 5, 7): for a prime `N` other than `p`, there are `N + 1` left ideals of norm `N`; all are generic when `N ≡ 3` modulo 4, and all but two when `N ≡ 1` modulo 4. At the ramified prime `N = p` there is one ideal of norm `p`, and it is generic. (Corrected 2026-11-28: the exception at `N = p` was missing. A2 excludes `N = p` at the five sets.)

#### 2.2.3 Admission

`hazmat::ideal::GuardedIdeal::admit` takes the norm `N`, four columns offered as the normal form, and a pair `(u, v)`. It returns the admitted ideal or nothing. Every check below is a secret bit. The function computes the eleven in the order of the table, each under its own name; the verdict is their conjunction, and that one bit is the only thing that leaves, through one declassification and one refusal (2.1.3, row 3). The eleven are readable one at a time only by the crate's own tests. An arithmetic overflow anywhere sets the overflow mark of 2.1.3, and a marked verdict is a refusal.

Each check is justified by what it must rule out. The last column gives an input that would be admitted if the check were removed and the others kept. The examples are at `p = 3`. Those with `N = 5` use the valid key with normal form `(10,0,0,0), (0,10,0,0), (4,9,1,0), (1,4,0,1)` and reduced pair `u = (4,−1,1,0)`, `v = (1,−2,−2,−1)`; each can be verified by hand (**Unproved**: no script on `dev` checks them; D17 of 2.5). A2 and A11 have no toy example, because their bounds exceed anything at toy size: their entries describe the input at real size.

**What the exit shows (ledger O50, ruled 2026-12-22).** "One bit leaves" describes the value the caller is given: admitted or refused. The compiled exit has three paths, not two: admitted, refused with every check computed and one false, and refused because the verdict is marked. `SecretBit::declassify` tests the mark before it reads the bit, so the two refusals return the same value by different instructions. An observer of the instructions executed can tell an overflow from an ordinary refusal (**Measured** on research: three trace classes at the exit, [structural probe report](https://github.com/Shekyl-Foundation/shekyl-prism/blob/b63cc49/research/structural-ct/REPORT.md)). Rick ruled on 2026-12-22 that this distinction is intended for now. An overflow in admission is reachable only if a width bound of 2.2.4 is false (O39), and stage 5 decides what admission of a generated or imported key may show.

| # | Check | What it rules out | What would pass without it |
| --- | --- | --- | --- |
| A1 | `N` is positive and odd | A norm that is not a norm; an even norm, which the key's definition excludes (the secret norm is an odd prime, 2.1.2) and for which the division of A5 is not defined | The valid key with `−N` in place of `N` |
| A2 | `N < 2^B`, `B = ⌈L/2⌉ + 32` (Q4) | A norm too long for the widths of 2.2.4 and for the inequality `nrd(v) < q` that 2.4 rests on | A valid ideal of longer norm. The proofs of 2.2.4 and 2.4.1 then no longer cover it; a later failure is possible and is not shown to be inevitable |
| A3 | `u` and `v` are in `Λ0` (P1) | A lattice not inside `O0`. Without it the halvings in the action of `H` are not exact and A4 does not test the action | `N = 1`, `u = (1,1,0,0)`, `v = (0,0,1,1)` with normal form `(2,0,0,0), (1,1,0,0), (0,0,2,0), (0,0,1,1)`: the lattice `a ≡ b`, `c ≡ d`, which holds `(1+i)/2` and is not closed under `H`, yet passes A4 computed with truncated halvings |
| A4 | `H·u` and `H·v` are in `L` (P3) | A `Z[i]`-lattice of the right index that is not closed under `O0` | `N = 5`, `u = (2,1,1,0)`, `v = (10,0,0,0)` with the columns of that lattice: index 100, and `2² + 1² + 3 = 8` is not a multiple of 20 |
| A5 | `\|det(u, v)\|² = 4N²` (P2) | A pair spanning a lattice of another index. The membership test of A8 divides by `4N²`, so it is a membership test only when this holds | The pair `(3u, 3v)` with the valid normal form: it spans `3·I` and would be admitted as a basis of `I` |
| A6 | Each pivot is positive, and every entry below a pivot is zero | A matrix that is not triangular, whose diagonal product is then not its index | A second encoding of the same lattice: the third column replaced by `(6,7,1,2)`, itself plus twice the fourth, reduced modulo 10 |
| A7 | Every entry above a pivot is in `[0, pivot of its row)` | A second encoding of the same key | The third column replaced by itself plus the first: `(14,9,1,0)` |
| A8 | Each of the four columns is in `L` | A normal form of some other lattice | The normal form of the other ideal of norm 5 with `x = 4`: `(10,0,0,0), (0,10,0,0), (4,1,1,0), (9,4,0,1)` |
| A9 | The product of the pivots is `4N²` | The normal form of a proper sublattice of `L` | The valid normal form with every column tripled |
| A10 | `N4(u) ≤ N4(v)` | A pair whose first vector is the long one, so that A11 bounds neither | A valid pair with a multiple of `v` added to `u` |
| A11 | `N4(v)² ≤ p·(1024·N)²`, that is `nrd(v/2) ≤ 256·√p·N` (the factor-256 guard) | A basis too long for the guarded schedule of 2.3 and for `nrd(v) < q` in 2.4 | The generators of the generic shape in the order A10 requires, shorter first and without reduction, for a norm above `256·√p` (at toy size the bound is not reached) |

`N4(x) = x₀² + x₁² + p·(x₂² + x₃²)` is four times the reduced norm of `x/2`.

**What A4 does not test, and why (Unproved: argued here; the identity is Checked on dev).** The prototype tested closure under `H` on `Ju` and `Jv` as well as on `u` and `v`, and tested `0 < N4(u)`. Neither is a check of the table, and part C2 removes both.

- *`Ju` and `Jv`.* `H·i = −(1 + i·H)`, so on numerators `H·(Jw) = −w − J(H·w)`. `L` is closed under `J` and contains `w`, so `H·(Jw)` is in `L` exactly when `H·w` is. The halvings of the action are exact on `Jw` exactly when they are on `w`: `Jw = (−b, a, −d, c)`, and `−b − c ≡ b − c`, `a + d ≡ a − d` modulo 2, so `Jw` is in `Λ0` exactly when `w` is. **Checked on dev**: `admission::tests::the_action_on_a_rotation_is_the_rotated_action` asserts the identity and the parity equivalence on the columns of the corpus keys and on vectors outside `Λ0`.
- *`0 < N4(u)`.* By A1 `N > 0`, so by A5 `det(u, v) ≠ 0`, so `u ≠ 0`, and `N4` is positive on a non-zero vector because `p > 0`.

A differential run of the verdict with and without the three tests, on the ideal corpus and on `admission-boundaries.txt`, is recorded in the notebook entry of this part (**Measured**).

**The membership test (A4, A8).** It is defined for odd `N`: when A1 fails on parity the inverse below does not exist, and the test answers no, so A4 and A8 fail with A1. `w` is in `L` exactly when `det(w, v)/det(u, v)` and `det(u, w)/det(u, v)` are Gaussian integers (Cramer's rule over `Z[i]`). With `d = det(u, v)`, each numerator is multiplied by `conj(d)` and both components of the product must be divisible by `|d|² = 4N²`. The division is exact division by 4 and then by the odd `N²`: multiply by the inverse of `N²` modulo `2^(64·2W)` and multiply back.

**The checks are sufficient (Unproved: argued here, no checker).** A3, A4 and A5 are P1, P3 and P2, so `L` is the numerator lattice of a left ideal `I` of `O0` of reduced norm `N`, and `(u, v)` is a basis of it. By A6 the offered matrix is triangular with positive pivots, so its columns span a lattice `M` whose index is the product of its pivots. By A8, `M ⊆ L`. By A9 and A5 the two have the same index `4N²`, so `M = L`. By A6 and A7 the matrix is in normal form, and the normal form of `L` is unique. So the offered columns are the normal form of `I`. A1, A2, A10 and A11 are not about being an ideal: they are the contracts the later sections rest on.

**What admission does not establish.**

- **That `N` is prime, or that the ideal is primitive.** An admissible ideal times an odd integer is admitted when its norm is still below `2^B`: at `p = 3`, the ideal `3·I` above is admitted with norm 45. Composite odd norms are admitted by design (the corpus of 2.4 has them). Whether a decoder must test that `N` is prime, and what a non-primitive ideal would do in stage 4, is undecided (ledger O38). Key generation's own candidates have a prime norm by construction (2.1.2).
- **Where the key came from**, how its norm was sampled, and the rest of a key's encoding. Those are their producers' (stage 5).
- **Anything about the Gaussian pair beyond A10 and A11.** Three conditions of different strength are in use, and they are not interchangeable (stated apart since 2026-11-28). *Terminal*: the fixed point of the exact step of 2.3, which key generation's pair satisfies. *Guarded*: A10 and A11, which is all that import requires and which admits any ordered basis within the factor. *Shortest first*: only that the first vector has the least norm, which is what 2.4.2 needs.
- **That a key has one encoding.** The normal form names the ideal uniquely. The pair does not: multiplying both vectors by a unit of `Z[i]` keeps the lattice, both lengths and every check, and A10 and A11 admit bases that are not terminal. The admitted object keeps the norm and the pair and drops the normal form once it is verified. A decoder that promises unique key bytes must fix a canonical pair, or derive the pair from the normal form, and fix the integers' encoding. Undecided, for stage 5 (ledger O44).
- **That every valid ideal of admissible norm is admitted.** A pair of full rank has a non-zero `j` or `k` coordinate in one vector, so its longer vector has `N4 ≥ p`, and A11 then needs `1024·N ≥ √p`. An ideal of smaller norm is refused whatever its basis: `N = 3` at every set. So admission has an implied lower bound on the norm, `N ≥ √p/1024`. For the candidates of key generation the guard is a property of the ideal's class, not of the candidate (3.5.2, "The guard and the class"): part 3c estimates the mass of the refused classes there. Ruled 2026-12-25 (R16): F8 tests the class before it draws and returns `RefusedClass`, and key generation answers that by drawing another ideal of norm `D` (Stage 5; ledger O45).

**Who may draw again.** A refused candidate of key generation may be replaced by another draw. A refused import is an error. Signing never admits: it uses a key admitted once.

**How key generation reaches admission.** It writes the generic normal form from its norm and root, reduces the two generators for the fixed count of the "secret ideal" row of 2.3, and offers that normal form with the reduced pair. It receives the reduced basis only together with the admitted ideal (`Basis::secret_candidate` in the prototype). A key decoder offers its decoded columns and pair to the same function.

**Tests (Ran).** At each set, on the first ideal of the corpus, `guarded_intersections_match_the_coprime_lattice_sum` (`prism-ideal/tests/ideal_lattice.rs`) requires a refusal for a non-zero entry below a pivot (A6) and for a residue outside its range (A7), an admission at the last shear of `v` inside the factor-256 guard and a refusal at the first one outside it (A11). The crate's test `replay::replays_all_five_sets` runs the 56 rows a set of the intersection corpus (2.4), whose refusals include inconsistent normal forms, dependent pairs, norms above the bound and lattices of the right index without closure. Since part C2 each check has a case of its own (**Checked on dev**): `admission::tests::each_check_fails_alone_at_every_set` builds, from the first key of each set's corpus, the offers of the table above at real size, and asserts the whole vector of eleven on each. A check counts as failed when its bit is clear or marked: a failed membership test multiplies a quotient that is not one back at full width, and that product usually does not fit. There are twelve offers besides the key itself. Ten fail exactly one check: `−N` (A1), the ideal times the least odd integer that takes its norm to `2^B` (A2), the sheared lattice of the table (A4), three times the pair (A5), the third column plus the fourth (A6), the third column plus the first (A7), the normal form of the conjugate root (A8), three times the normal form (A9), the pair exchanged (A10), and the second vector sheared past the guard (A11). Two cannot fail one check alone:

- *A1 on parity*, the ideal times two. Its norm is even, so the membership test is not defined, and A4 and A8 fail with A1 for the reason given under that test. Where four times the key's norm reaches `2^B`, A2 fails as well; the test computes which.
- *A3*, the pair under the coordinate shear `z₁ ← z₁ + z₂`, which keeps the determinant and takes a vector with an odd `j` or `k` coordinate out of `Λ0`. The image is not closed under `H` and has another normal form, so A4 and A8 fail with A3.

#### 2.2.4 Widths

The layer has two widths for each set, both public and fixed by the type `IdealSet<W, 2W>`: `W` limbs for a coordinate, a norm and a residue, and `2W` for a product formed inside a test. `W` is set by the intersection (2.4) and the reduction (2.3), which hold the largest values; admission alone would need less.

| | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `W`, limbs | 11 | 14 | 16 | 21 | 27 |
| `2W`, limbs | 22 | 28 | 32 | 42 | 54 |
| `N`: below `2^B`, bits | 158 | 195 | 224 | 285 | 367 |
| An entry of the normal form: at most `2N`, bits | 159 | 196 | 225 | 286 | 368 |
| A coordinate of an admitted pair: at most `c = ⌈√(1024·⌈√p⌉·2^B)⌉` by A10 and A11, bits | 147 | 184 | 213 | 274 | 356 |
| The guard's comparison `p·(1024·N)²`, bits | 587 | 736 | 851 | 1,095 | 1,423 |
| A loose bound on a dividend of the membership test, never attained (see below), bits | 706 | 893 | 1,036 | 1,342 | 1,751 |
| Width of `2W` limbs, bits | 1,408 | 1,792 | 2,048 | 2,688 | 3,456 |

**What the coordinate width must hold beyond admission (the bounds were reviewed under O39; D16 checks the table arithmetic, including the margins also tested by `geometry::tests::the_widths_hold_the_carried_norm_and_the_intersection`).** Two values of 2.4.1 are products with the challenge degree `q`, which has exactly `2e − 5` bits, and are held in `W` limbs:

- the carried norm `T = N·q`, below `2^(B + 2e − 5)`;
- a coordinate of the intersection, at most `c·q` in magnitude (`first = q·v`; `second = u + γ·v`, with each component of `γ` at most `(q − 1)/2` in magnitude since `q` is odd and two products added to a coordinate of `u`), so below `2^(bl(c) + 2e − 5)`, with `c` the coordinate bound of the table above.

| | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `q`: exactly `2e − 5` bits | 491 | 643 | 747 | 995 | 1,323 |
| The carried norm: `B + 2e − 5`, bits | 649 | 838 | 971 | 1,280 | 1,690 |
| Margin to `64·W`, bits | 55 | 58 | 53 | 64 | 38 |
| A coordinate of the intersection: `bl(c) + 2e − 5`, bits | 638 | 827 | 960 | 1,269 | 1,679 |
| Margin to `64·W`, bits | 66 | 69 | 64 | 75 | 49 |

The test computes both sums from the code's constants at each set and asserts these margins. It does not show that a coordinate is below `c` or that the two values are below their bounds: the first is the table's row above, under ledger O39, and the second is the sentence above. It bounds the inputs of the reduction; the reduction's own intermediates are 2.3's (W1 to W4). The modular arithmetic of 2.4.1 needs `q < 2^(64·W − 2)`, that is `2e − 5 ≤ 64·W − 2`; the same test asserts it, and the margin is at least 211 bits.

**Which product is largest (reviewed and corrected 2026-11-28; arithmetic checked by D16).** The first version of this paragraph said the largest ordinary product is in A4. It is not: it is A11's own comparison, `p·(1024·N)²`, the guard row of the table.

- *A4.* For numerator vectors `X` and `Y`, `|det(X, Y)| ≤ √(N4(X)·N4(Y)/p)`. `N4(H·u) = (p+1)·N4(u)/4`, and a rotation keeps `N4`. With `N4 ≤ 1024·√p·N` for both vectors and `|d| = 2N`, a dividend of A4's membership test is at most `1024·√(p+1)·N²`: 452, 563, 650, 833 and 1,079 bits at the five sets.
- *A8.* Here one vector is a column of the normal form, which the guard does not bound: its `N4` can reach `8N² + p`. The same inequality gives a dividend of at most `2N·√((8N² + p)·1024·N/√p)`: 340, 414, 472, 594 and 758 bits. That is below A4's bound.
- Both are below the guard's product at every set.
- *The table's membership row* (706 to 1,751 bits) is a looser bound on the same dividends, from coordinate bounds and triangle inequalities: a coordinate of `H·u` at most `(m + 1)·c` with `m = (p+1)/2`, four products in a determinant, two in the multiplication by `conj(d)`, and a factor of two. It is kept because each step of it can be read off the code. It is not attained.
- *Modular products are another category.* The inverse of `N²` modulo `2^(128·W)` and the products with it are reduced by design and fill the whole of `2W` limbs on ordinary keys. No bound of this table applies to them and none is needed: their results are multiplied back and compared at full width.

So capacity is settled by an upper bound: every ordinary product on an admitted input is below the guard's product, which is below `2W` limbs. The largest value actually reached is not established, and nothing rests on it.

**What the bound is for.** The bound covers an input that passes. An input that does not pass needs none: a product that does not fit sets the overflow mark, and a marked verdict is a refusal. The only reduction modulo a power of two in admission is the multiplication by the inverse of `N²`, and its result is multiplied back and compared at full width. So no overflow can turn a refusal into an admission, and by the table none can turn an admission into a refusal.

The row "largest product" was 2.3's sentence "these bounds fit the double width at every set" until 2026-11-28. That sentence had no source: the research report it was linked to states that it proves no bound inside `admit` or `intersection`. Two reviewers derived the capacity bound on 2026-11-28 (O39). D16 recomputes its arithmetic on all five sets. Actual maxima on keys remain unknown.

#### 2.2.5 What is secret

Secret: `N`, every coordinate of `u` and `v`, every entry of the normal form, the root of a generic ideal, each of the eleven checks, and every intermediate. The prime `p` is public, and is held in the secret type so that the arithmetic has one type.

Public: the parameter set, the two widths, and which function was called. The verdict becomes public when it leaves.

#### 2.2.6 The layer's rows of the secret-treatment table

The table is in 2.1.3, and there is one table. This layer's rows are:

- **Row 3**, `GuardedIdeal::admit`: the verdict, through `SecretBit::declassify`. Treatment **I**: in key generation the verdict concerns a candidate that is discarded when refused, and in import it concerns a key the caller supplied. The count of refused candidates in key generation is a function of discarded draws; stage 5's section must say so again when it fixes the sampler. Its overflow error is folded into the refusal. For an admitted input it is unreachable by the bound of 2.2.4 (**Unproved**, not yet reviewed).
- **Row 5**, the unit test of the action of `H`: public vectors in a test binary.

Row 4 (the lattice fixture) is 2.4's.

#### 2.2.7 Conventions a replay depends on

The pinned reference holds an ideal as a lattice basis with a denominator and a norm, and has no Gaussian pair. So a comparison with it is a comparison of lattices, and it goes through the normal form. What must agree:

- The coordinates are numerators over 2 in the order `(1, i, j, k)`. The reference's basis of `O0` is `1, i, (i+j)/2, (1+k)/2` (1.4.5); the map between the two is the formula for `(A, B, C, D)` in 2.2.2.
- The normal form is by columns, upper triangular, with residues in `[0, pivot)`.
- A generic root is the pair `(x, y)` in `[0, 2N)²` with `x` even and `y` odd.

The Gaussian pair is not a value the reference has. It depends on the reduction's conventions (2.3) and on the starting basis.

**What a replay must fix** (the review of 2026-11-28), by what is compared:

- *Lattices*: the denominator; multiplication on the left; `j` written to the right of its Gaussian coefficient; `k = ij`; the map of primes and parameters; and which pivot reduces each entry.
- *Columns or forms*: also the ordered starting pair; the orientation of `J` and of the determinant; the strict initial ordering and the strict swaps; signed half ties; the final size reduction; the byte order of the challenge scalar; the root modulo `q`; the centring of `γ`; the order of the intersection's two columns; and the units and triangle of the form in 2.4.3.
- *A whole key*: also a sampler, canonical bytes, and a convention for the pair. None exists.

A comparison of normal forms cannot see a sign error made on both sides: replacing `J` by `−J` in both bases keeps both spans. Q3's oracle shares the fixtures, roots and Gaussian interpretation of what it checks, so it does not settle the sign of the cross term `h₁`. A differential against the pinned reference on common coordinates, with a non-zero imaginary cross term, is owed.

How stage 5 maps the reference's stored ideal to these coordinates, and whether a signature can be replayed byte for byte through a reduction that is not the reference's, are stage 5's questions and are undecided. *2026-12-24 (R8):* the second is decided: no signature is replayed byte for byte, and Stage 5 checks signatures with the verifier.

#### 2.2.8 The crate, and what is not built

The layer is the crate `prism-ideal` since 2026-11-28 (ruling G1), re-exported by the front crate as `hazmat::ideal` behind the `signer` feature, with the reducer as its module `reduce` and the modular arithmetic of 2.4 as a private module. It has a mutation job. Since part C2 its public surface is a committed list, `prism-ideal/surface.txt`, and `scripts/ci/check_ideal_surface.py` fails when the crate's public items differ from it, or when a public function names a secret bit (ruling G2). The constructors of public data (`Bounds::new`, the modulus of 2.4.1, `geometry::degree_bits`) return nothing when an assumption on a public parameter fails, and the crate denies `unwrap` and `expect` outside its tests. That removes the panics that were written down. It is not a proof that no arithmetic on a public parameter can overflow, and no check on `dev` claims one.

Not built:


- **A key decoder and encoder.** `admit` takes integers already decoded. No format for the ideal's fields exists.
- **A test of primality or primitivity at import** (above; ledger O38).
- **A general normal-form computation.** Q1's fixed-modulus method is not built and nothing on the signing path calls for it: admission checks a form, the generic constructor writes one, and 2.4 intersects without one. What research established for it is recorded here so that it is not lost, and it is not normative. **Checked on research** (`research/fixed-modulus-hnf`, Theorem A; checkers `test_lemmas.py`, `test_counts.py`, `test_adversarial.py` against Sage and PARI): with `m = 2N`, elimination with the fixed modulus returns the normal form of `span(G) + m·Z⁴`, in `12·k·K − 2k + 4` Barrett reductions for `k` generators of `K = B + 1` bits. **Checked on research** (`research/fixed-modulus-hnf-followup`, Proposition 3; checker `exp_rank_enlarge.py`): the result is the normal form of `span(G)` itself exactly when the absolute determinant of the generators equals the product of the output pivots. A pivot equal to `m` alone does not show it: the generators of `diag(28, 14, 1, 1)` with `m = 14` give `diag(14, 14, 1, 1)`, of pivot product `196 = 4·7²`, and a different span (**Unproved**: hand arithmetic; the example is in neither report and in no test; ledger O41).
- **A conversion from a normal form of another shape to a Gaussian pair.**

Provenance: [Fixed-modulus normal form](https://github.com/Shekyl-Foundation/shekyl-prism/blob/8293edcb9a501747a5a47f49ec1941011ebeece5/research/fixed-modulus-hnf/REPORT.md) · [Containment criterion](https://github.com/Shekyl-Foundation/shekyl-prism/blob/8293edcb9a501747a5a47f49ec1941011ebeece5/research/fixed-modulus-hnf-followup/REPORT.md) · [Admission lemmas](https://github.com/Shekyl-Foundation/shekyl-prism/blob/35c59c6cca8c9d97701395802a308c9df6e06d01/research/stage2c-design-notes/NOTES.md)

### 2.3 Gaussian-integer basis reduction (stage 2c)

**Status (2026-11-28).** *Settled:* the exact step, its ties and its terminal state. They define the oracle, `scripts/stage2c_oracle.py`. *Proposal, implemented as a prototype* (`prism-ideal/src/reduce.rs`): the exp64 quotient, the step table and the widths. **The step table is a proposal.** Its counts are the constant-time schedule. Their certificate is checked on `research` only, by two routes that are stated below, and no part of it is on `dev` or has been reviewed under G3. The prototype names this schedule `Schedule::StepTable`, for the table below; until part C2 it was `Reviewed`, which said more than that. *Reviewed as mathematics, 2026-11-28:* the exact step, shortestness, the `3M` bound, the class ratios, the starting bounds, and W1 to W5 as bounds (the largest values reached are not established). *Checked by the reducer since part C2:* its own terminal state, by the test under "The terminal test" below, folded into the mark (ledger O47). *Open:* O33, which closes when the widths below have a checker on `dev`; and G7's compiled-code evidence (section 0). The table at the head of section 2 gives each part's state.

**Labels of the paragraphs kept from the first draft of this section.** They were written before the four labels, and are labelled here.

| Statement | Label | Checker |
| --- | --- | --- |
| The exact step: half-up ties, the strict swap, the terminal state, the strict descent of the first norm | Checked on dev | `scripts/stage2c_oracle.py`: `test_ties_and_order`, `test_final_size_reduction_after_last_swap`, `test_strict_descent_allows_slow_swaps`, `test_exhaustive_minima` |
| The exact step's `3M` width | Unproved | None. Reviewed 2026-11-28: derived independently for the stated order of evaluation |
| **Lemma W.** In the window (`eₕ ≤ 60`) an estimate from the top 64 bits of the divisor is within one of the exact half-up quotient, and the correction `X` returns that quotient exactly | Checked on research; part checked on dev | `clamped-quotient-progress/progress_check.py` (781,000 cases); `test_exp64_window_is_half_up` |
| **Lemma U.** Beyond the window, with `s = eₕ − 60`, the multiple subtracted leaves `2^(s−1) < \|q − m\| < 2^(s+1)·(1 + 2⁻⁶³)` in the larger component. So the sub-step does not swap, does not lengthen the second vector, and lowers the exponent by at least 58 | Checked on research; part checked on dev | `progress_check.py` (600,000 cases); `test_exp64_large_quotient_progress` |
| **Lemmas B1, B2.** The logarithms of the quotients of a run sum to at most `Λ = ½·log₂(C₀/λ₁)`, so at most `E` big sub-steps occur, where `E` is the largest `n ≥ 0` with `58n + 2 < Λ`, and zero if there is none. The sum is over the quotients of magnitude above one | Checked on research | `progress_check.py` |
| **Theorem.** `T + E` exp64 steps end on exactly the basis that `T` exact steps give, because rounding commutes with subtracting a Gaussian integer | Checked on research | `progress_check.py`; `certificate-review/test_contract.py` on an independent reducer |
| The head enumeration: every positive `k` with `4^(58k+3) < R_C` | Checked on research; checked on dev | `tighter-progress-certificate/test_head_ratios.py`; `test_big_first_step_can_go_straight_to_the_tail` |
| `Δ = 4pT²` in numerators, `pT²/4` in reduced-norm units, `p` normalized | Checked on research; checked on dev | `certificate-review/lemmas.sage`, `clamped-quotient-progress/verify_finding.sage`; `test_native_hermitian_determinant` |
| The class ratios `R₀` and `R_C` | Checked on dev as arithmetic; their derivation is unproved | `test_class_bounds_are_the_reduced_norm_inputs` |
| The prototype's cost against the first prototype (1.17 times at P500), its stack residue, its timing contrasts | Measured | `research/clamped-quotient-progress/results/rust_bench.csv`; `docs/benchmarks/stage2c/` |
| The P500 saturation fixture and its two minima | Checked on dev | `test_p500_saturation_regression`; the minima are from PARI/GP, by the commands in "executable acceptance cases" |

The reduction takes a Gaussian pair of a left ideal and returns a pair of the same ideal whose first vector has the smallest non-zero norm, with a quadratic form for evaluating a combination of its columns. Key generation samples combinations of those columns. The shortest-equivalent step of 2.4 needs the first column to be shortest. The mathematical oracle below uses variable-time integers on public fixtures, and the exact rule defines it. The production candidate is exp64 with the native schedules below.

#### Native prototype boundary

The example `stage2c` of the crate `prism-ideal` takes public fixtures at the output of the intersection layer. At each set the example and its compiled-code probe call the library `prism-ideal` and `prism-int`. The probe links `prism-ideal` and compiles none of its sources again, so it measures the code a signer would link. The experimental end-to-end `prism-signer` uses a separate pinned C reference process. Generic HNF inputs have a shape-specific constructor. The guarded intersection uses all four entries of the Hermitian form. Both constructors verify exact division and the normalized determinant. In this normalization the raw numerator Gram is divided by `2T`, so its determinant changes from `4pT²` to `p`. The corresponding determinant in reduced-norm units before normalization is `pT²/4`.

The public class selects both the bounds and the schedule. Guarded pre-reduced signing is the native target, with 533 steps at P500. Generic HNF signing uses 546. The crate's corpus tests and the fixture driver also run the PR #45 baselines of 594 and 609, for differential tests and paired measurements. The Gram and coordinates use 11 / 14 / 16 / 21 / 27 limbs across the sets, with double those widths in the constructor (derived under "Widths of the reduction" below). The example instantiates each parameter set at its own widths and checks its step-table schedule against the exact count oracle in CI. The original `stage2c_p500` entry still runs the P500 slice. Its narrowings verify representability except for explicitly modular operations in the Hensel inverse and quotient. Signing keeps a failed admission bit secret, propagates it to every returned value, and fails closed at the exit. No per-key inverse is cached.

The five-set prototype has x86-64 and AArch64 hardware timing records and a linked-code stack inspection of the release reducer. Timing contrasts each later fixture with the first row of its class on the step-table schedule (the committed records carry its earlier token, `reviewed`), and the statistic is the paired t of that contrast's own repeats. The strongest ARM contrast of that record is at P248 in the guarded class (paired t = −6.77). **Measured** (`research/p248-arm-timing`): it did not reproduce in 55 further process runs on the same board, where the largest guarded |t| was 4.53. **Measured** (`research/g7-rtlf/REPORT-v2.md`): the procedure of section 0, run on the generic class at P248, returned no candidate. The guarded class has not been run under that procedure, and no other set has. G7 stays open. Both stack scans find residual input words after return on every fixture, so production spill erasure remains open. See the [measurement report](benchmarks/stage2c/README.md). The end-to-end key producer and decoder remain outstanding. Both architecture jobs exercise secret shifts, bit length and fixed word division under QEMU. The x86-64 job also taints every input coordinate and the norm across the complete constructor and step-table schedule on the public corpus. Hardware latency, coverage of other builds, and integration remain separate G7 obligations. [Width and admission derivations](https://github.com/Shekyl-Foundation/shekyl-prism/blob/35c59c6cca8c9d97701395802a308c9df6e06d01/research/stage2c-design-notes/NOTES.md)

#### Input contract with the lattice and ideal layers

Use the numerator coordinates of 2.1.2 throughout. Write `J(a,b,c,d) = (−b,a,−d,c)` for left multiplication by `i`. An ordered pair `U,V` represents the four columns `U, JU, V, JV`, each with denominator two. The caller supplies the parameter set and the positive ideal norm `T` it already carries under Q2. It must establish that these columns form a full basis of its ideal over the integers. Membership of the two columns alone permits a proper sublattice. Numerators in O0 satisfy `a ≡ d` and `b ≡ c` modulo two.

For a generic odd-norm ideal, the interface includes the basis `U=(2T,0,0,0)`, `V=(x,y,1,0)` from the HNF, with `x` even and `y` odd and both in `[0,2T)`. An HNF of another shape requires a spanning Gaussian pair and a bound for its starting norms. Its first and third columns cannot be assumed to be that pair. `hazmat::ideal::GenericHnf` owns this conversion: only a value it built from the norm and the root exposes those generators. With a pre-reduced key representation, the analogous obligation belongs to its constructor and decoder. For signing, Q4 gives `N < 2^B` and `T=Nq` with `q < 2^(2e−5)`. Key generation's starting norm is the separate item 33. The reducer takes typed internal inputs. Raw key validation belongs at import. The set and operation (e.g. signing or key generation) may select the public schedule. Ideal shape, norm, basis and quotients derived from a secret are secret.

#### Exact step and terminal state

Define `D(X,Y) = X₀Y₀ + X₁Y₁ + p(X₂Y₂ + X₃Y₃)` and `N4(X)=D(X,X)`. Its unit is four times the quaternion's reduced norm. Initially swap the pair precisely when `N4(V) < N4(U)`. Each logical exact step has these semantics:

1. Set `A=N4(U)`, `h₀=D(V,U)` and `h₁=D(V,JU)`. Full rank implies `A>0`.
2. For both components take `mⱼ=floor(hⱼ/A + 1/2)`. Ties go toward positive infinity. In particular `+1/2 ↦ 1` and `−1/2 ↦ 0`.
3. Replace `V` with `V − m₀U − m₁JU`. Swap precisely when the new `N4(V) < A`. Equal norms keep their order.

The subtraction and swap are invertible changes of Gaussian basis. At the fixed point `N4(U) ≤ N4(V)` and `−A ≤ 2hⱼ < A` for both updated inner products. Another exact step then leaves both columns unchanged. Within a deterministic run these conventions fix the output for its input basis. Different starting bases of one ideal can choose different shortest vectors of equal norm.

**Arithmetic width of the exact step (Unproved: argued here, no checker; reviewed 2026-11-28).** Let `M` be the larger initial numerator norm. The exact Gaussian quotient minimizes the norm over all Gaussian multiples of the first vector, including zero. After the Gaussian multiple has been subtracted, both norms remain at most `M`, regardless of how many swaps occur. Cauchy–Schwarz bounds the sum of the absolute weighted products in either inner product by `M`. With `A=N4(U)`, each rounded component has magnitude at most `√(M/A)+1/2`. A product of that component and a coordinate of `U` or `JU` is therefore at most `3√M/2` in magnitude. Compute the new coordinate by subtracting one product and then the other. The first partial difference is at most `5√M/2`, and the final coordinate is at most `√M`. The norm-form numerator is at most `2M`, and the denominator `4T` is at most `M` for an integral ideal, since every nonzero element norm is a positive multiple of `T`. Thus `3M` bounds these mathematical intermediates, including when `M=1`. Applying that formula to a concrete fixed-width implementation requires the constructor's bound on `M` and a check of the limb operations in their actual evaluation order.

#### The terminal test

The reducer runs a public number of steps. Whether that number is enough is what the step table's certificate says, and the certificate is a proposal. So the reducer tests the state it stops in, and does not rest on the count.

**The test.** After the last scheduled step, before the diagonal is halved and before the outputs are marked, the stored normalized form must satisfy the exact-step fixed-point inequalities on `A`, `C`, `h₀`, `h₁` of "Widths of the reduction":

    A ≤ C,   and   0 ≤ 2·hⱼ + A < 2·A   for j = 0 and 1.

`2·hⱼ + A` is the quantity `X` of the quotient's correction with an estimate of zero, so the test and the correction read the same value.

The reducer also recomputes the numerator Hermitian entries from the returned vectors at constructor width. It checks that the real parts for `(U,U)` and `(V,V)` and both components for `(V,U)` equal `2T·(A,C,h₀,h₁)` entrywise. Each diagonal must be even before it is halved for the consumer form. Multiplication by the same positive `2T` preserves the inequalities. This catches a coordinate update that disagrees with the carried form even when the form itself passes the fixed-point test. **Unproved**, argued here: for a valid output each numerator norm is `2T·A` or `2T·C`, at most `2T·M₀` by W1 and the invariant that the form is the vectors' form; every term of a norm is a square or `p` times a square, so each term and each partial sum is at most the norm; and by Cauchy–Schwarz each term and partial sum of the product of `V` with `U` is at most `2T·M₀` in magnitude. **Checked on dev** (`reduce::half_tie::the_wide_width_holds_the_products_of_the_terminal_test`): `2T·M₀` fits the wide width of `2W` limbs at each set, with `T` at its largest and `M₀` of each class, and the margin in bits is

| | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Guarded | 131 | 137 | 127 | 149 | 97 |
| Generic | 105 | 111 | 101 | 123 | 71 |

The test shows the capacity and not the bound: W1 is unproved (O33). An output that is not valid and overflows the recomputation is marked, which is the refusal it should get.

**It is the terminal state of the exact step (Unproved: argued here; its consequences are Checked on dev).** The stored values are the numerator values divided by `2T` in both classes: `A = N4(U)/(2T)`, `C = N4(V)/(2T)`, `hⱼ` the two inner products over `2T`, each division exact and checked by the constructor, and `T > 0`. So `A ≤ C` is `N4(U) ≤ N4(V)`, and `0 ≤ 2·hⱼ + A < 2·A` is `−A ≤ 2·hⱼ < A`, in either unit. That is the fixed point of "Exact step and terminal state": a state passes exactly when one more exact step would change nothing. The halved form the reducer returns satisfies the same inequalities in its own unit. `A` and `C` are even throughout: the constructor stores twice an exact quotient in the guarded class and `2T` and twice an exact quotient in the generic class, a step changes `C` by `2·m·h − m²·A`, which is even when `A` is, and a swap exchanges the two. So the halves are exact, `A/2 ≤ C/2`, and `−A/2 ≤ hⱼ < A/2` is the same statement as `−A ≤ 2·hⱼ < A`.

**What a failure does.** The result is folded into the validity bit the constructor began, so a state that is not terminal marks every output: both vectors and the four entries of the form. The recomputation, multiply-back, parity checks and fixed-point comparisons run once after the public schedule for every input. An overflow inside it sets the mark as any overflow does, which is the right outcome. No bit of the test leaves on its own.

Mark propagation depends on the full terminal variant. It reads all eight vector coordinates and all four form entries, so a mark on any one of the twelve reaches the terminal verdict and marks every output. This replaces the self-comparison loop removed from `Basis::finish` in PR #78. The regression test `reduce::half_tie::a_clean_terminal_state_carries_each_input_mark_and_prior_refusal` marks each input in turn on an otherwise clean terminal state and checks every output. It also checks a prior constructor refusal.

**What the test is for.** It is the defence if the certificate is wrong, or if an input is outside the class its count was derived for. It is not the design: for an input of its class the count is meant to suffice, and then the test passes. If it ever fails on a real key, that key's signing is refused, and whether it is refused depends on the key. That is a secret-dependent refusal with the same standing as an overflow in ledger O33: reachable only if a stated bound is false, fail-closed, and a channel if it is reached. In key generation the same mark refuses a candidate whose pre-reduction did not finish in the "secret ideal" row's count, and the candidate is drawn again (2.2.3).

**Full variant (ruled 2026-11-28).** Every build and caller checks both the fixed point and agreement with the returned vectors.

**Tests (Checked on dev).** In `prism-ideal`:

- `reduce::half_tie::each_terminal_check_fails_alone_at_every_set`: the test has seven checks: the fixed point, `A` even, `C` even, `2T·A = N4(U)`, `2T·C = N4(V)`, and the real and the imaginary part of the product of `V` with `U`. At each set, seven states set directly at `p = 3` and norm 5 each pass six and fail one, and each marks every output. The two parity cases use vectors that are not numerators of the order, which is how a diagonal can be odd while the norm checks hold; for vectors of the order the norm checks imply the parity, and the parity checks are kept because the test does not check that the vectors are of the order.
- `reduce::half_tie::a_unit_multiple_of_one_vector_fails_the_cross_checks_alone`: the second vector times `−1` keeps both norms and fails the two cross checks and nothing else.
- `reduce::half_tie::terminal_bookkeeping_cannot_hide_a_changed_output_vector`: change either vector of a terminal pair while preserving the carried Gram. The fixed-point check still passes and the full check marks every output.
- `reduce::half_tie::both_half_ties_at_every_set`: the tie fixture of "Executable acceptance cases" after one step is not terminal and every output is marked; after two and three steps it is clean, with the values the oracle gives. The intermediate state after one step is read through the reducer's internal step, which does not go through the test.
- `corpus::every_row_reduces_to_the_oracles_basis_on_both_schedules`: every row of the reduction corpus, both classes, both schedules, at the full count: clean, with the reduced coordinates and form the oracle recorded.
- `corpus::a_count_one_short_of_terminal_is_marked`: at each set, each row of the corpus is run for one step fewer than the first count at which its state is terminal: marked. At that count it is the oracle's basis.
- `corpus::key_generation_refuses_a_candidate_reduced_too_little`: each corpus key's candidate, pre-reduced for one step fewer than it needs, is not admitted, and at the count it needs it is.

**Measured** (the same test): on the six keys a set of the ideal corpus, every candidate is terminal within the "secret ideal" row's count. Nothing more general is known of that row; its certificate has the standing of the rest of the table.

#### Why the quotient is not clamped

A fixed schedule needs a quotient that fits a machine word. The first prototype clamped it: each component of the rounded quotient was saturated to 64 bits. That fails on a valid input, and the failure is why the candidate is exp64.

**The counterexample (Checked on research: `research/q5-width-proof`, checker `crafted_saturation.py`, seed 77; the trace is `research/clamped-quotient-progress`, checker `trace_counterexample.py`).** Take a prime `T` of signing size and a multiplier `k` near `2^(L/2 + 20)` with `k·T − p` a prime that is 1 modulo 4, so that `k·T − p = a² + b²`. The element `a + b·i + j` has norm `k·T`, and the ideal of norm `T` it generates has a vector far shorter than a typical ideal's. Its generic starting basis is therefore very unbalanced: the first exact quotient has about `L` bits (251.8, 326.9, 379.5, 503.9 and 667.8 at the five sets).

- A clamped step subtracts at most `2^63` times the first vector. It lowers the quotient by about `2^60` and changes neither the first vector nor the order of the pair. Every step of the schedule clamps (301 of 301, 387 of 387, 446 of 446, 587 of 587, 773 of 773 on the schedule of that report) and none swaps.
- The report puts the number of such steps needed to clear a quotient of `2^503.9` above `2^441`. The two figures printed here do not by themselves prove that bound; it needs the clamp's exact digit range and the exact quotient, which are in the report. The review of 2026-11-28 read this counterexample and did not reproduce it.
- After the schedule and one exact clean-up step the first vector is not the shortest: 791 bits against a minimum of 774 at `p248`, and 1,547 against 1,532 at `p500`.
- A 128-bit clamp fails in the same way.
- Turning saturation into an abort does not repair it. The abort is then reachable, and whether it is reached depends on the key: certainly on a crafted key, and on an honest one with a probability the report could only extrapolate.

The P500 instance is `scripts/fixtures/stage2c_p500.json`, and `test_p500_saturation_regression` requires the exact and the exp64 schedules to reach its minimum on both lattices (**Checked on dev**). Nothing on `dev` shows the clamp failing: the clamp model is on part D's list.

**What exp64 does instead.** When the quotient is too long for the window it does not saturate. It takes the top bits of the quotient at the quotient's own scale and subtracts that multiple, which undershoots. One such step leaves the first vector in place, never lengthens the second, and shortens the quotient by at least 58 bits. The number of these extra steps is bounded by the class's starting bounds, so a fixed schedule still completes. The statements are Lemmas W, U, B1 and B2 and the theorem in the table at the head of this section; the rule is the next subsection.

#### Production candidate and public schedule

Choose **exp64**. For `k=max(0,bl(A)−64)`, set `n=A >> k` and `eₕ=max(bl(|h₀|),bl(|h₁|))−bl(A)`, with `bl(0)=0`. Use the same exponent for both components.

- For `eₕ ≤ 60`, form an estimate `m` within one of the exact half-up quotient, per component. The oracle's is `floor((2 floor(h/2ᵏ)+n)/(2n))`; the prototype's is `sign(h)·floor((|h| >> k)/n)`, on magnitudes. Compute `X=2h+A−2mA`. Decrement the estimate for `X<0` or increment it for `X≥2A`. The result equals the exact half-up quotient, including for negative ties.
- For `eₕ > 60`, set `s=eₕ−60`. For each component set `qtop=floor((|h| >> (k+s))/n)` and use the signed multiple `sign(h)·max(qtop−1,0)·2ˢ`. This undershoots, leaves the first vector in place, and decreases the exponent by at least 58. Rounding commutes with subtracting these Gaussian integers. The next window step completes the same logical step as the exact oracle.

Execute both paths and select by a secret mask. Keep lengths and shift amounts inside secret arithmetic. The additions to `prism-int` are a secret magnitude bit length, masked left and right shifts by a secret count, fixed-iteration 128-by-64 division, and multiplication of an N-limb value by a secret scalar. The oracle's window calculation uses a floor shift on signed values; the prototype shifts magnitudes on both paths, which the sign-and-magnitude integers of 2.1.3 make the natural form. Bound the values used on both paths, including discarded correction products and shifts, and propagate the existing arithmetic marks correctly. Compute the exact same rounding with the 64-bit divisor `n`, for example as `floor((floor(h/2ᵏ)+floor(n/2))/n)`; `2n` itself can require 65 bits. G7 review includes release assembly, trace comparison, secret-dependent memory and branch checks, and timing on the supported targets. The research bench measured about 1.17 times the prototype cycles at P500 under the research schedule. That timing and its static assembly scan leave G7 open. Why the quotient is not clamped is the subsection above. [Progress proof and measurements, at the corrected text](https://github.com/Shekyl-Foundation/shekyl-prism/blob/1cc5d2650cb017ddf2bab7587b404b58db05f8c8/research/clamped-quotient-progress/REPORT.md)

**Native input normalization.** In numerator units the Hermitian determinant is `Δ=A·C−h₀²−h₁²`, where `C=N4(V)`. Substitution of the generic O0 columns gives `Δ=4pT²`. More generally, the O0 numerator lattice has index four in the integer coordinate lattice, and a norm-T ideal has index `T²` in O0. Thus `|det B|=4T²` for a full basis. The real Gram determinant is both `p²(det B)²` and `Δ²`, giving the same identity for a pre-reduced ideal basis. Dividing all Gram entries by four gives **`Δ=pT²/4` in reduced-norm units**.[^o0-gram-units] The research count generator uses `pT²` in these units for its model-order lattice. The native input requires a factor of four in the upper bound for `Φ₁²/Δ`. The exact-rational contractions, strict swap, and half-up tie rule carry over. [Model count generator](https://github.com/Shekyl-Foundation/shekyl-prism/blob/1cc5d2650cb017ddf2bab7587b404b58db05f8c8/research/clamped-quotient-progress/progress_check.py) · [O0 starting basis and width bounds](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/q5-width-proof/REPORT.md)

[^o0-gram-units]: On the same O0 basis, the numerator Gram has determinant `4pT²`. Dividing each entry by four for the reduced norm divides the two-by-two determinant by sixteen, giving `pT²/4`. In either convention the certificate ratio `A₀/√Δ` is invariant under this rescaling. Its generic O0 upper bound is `2T/√p` in both conventions, one bit above the model-order bound `T/√p`.

Each cell gives **exact / exp64 steps** after the initial strict ordering, including the final size reduction after the last swap. The signer uses the exp64 count for the admitted class. These scale-free counts apply in O0 numerators, reduced-norm units and the normalized Gram.

| Native input class | P248 | P324 | P376 | P500 | P664 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Signing, generic HNF | 280 / 280 | 360 / 360 | 415 / 415 | 546 / 546 | 719 / 719 |
| Signing, pre-reduced, guard 256 | 267 / 267 | 347 / 347 | 402 / 402 | 533 / 533 | 706 / 706 |
| Key generation, norm D | 208 / 208 | 323 / 323 | 308 / 308 | 411 / 411 | 638 / 638 |
| Secret ideal pre-reduction, Q4 | 22 / 22 | 21 / 22 | 22 / 23 | 21 / 22 | 22 / 24 |
| Challenge alone | 197 / 197 | 257 / 257 | 297 / 297 | 396 / 396 | 526 / 526 |

The table uses the split at `λ=Δ/A²=2⁻⁹`. The 8,758 cells have maximum quadtree depth 14. Their potential bounds the main phase. The tail has at most four further swaps and the schedule includes the final size reduction. Exp64 charges large substeps to preceding progress. At the head, enumerate every positive `k` with `4^(58k+3) < R_C`, including cases that go straight to the tail. Here `R_C` bounds `C₀²/Δ` and `R₀` bounds `A₀²/Δ`. The standard-HNF-only refinement of the secret-ideal row requires a matching admission contract and a count derivation under this tail split.

**What certifies the table, and what does not.** Each line names its checker; none of the checkers is on `dev` (D4 to D8 of 2.5).

- **Checked on research** (`certificate-review/cellcheck.py` on `cert_2685.txt`): the potential is constant on 8,758 cells of depth at most 14, is at least 1, and is at most `7998092957/2³²`; the main ratio is at most `537/2000`; the seven band ratios down to `λ = 2⁻⁹`. The command that produced the three lowest bands is not recorded.
- **Checked on research** (`certificate-review/tailcert.c`): fewer than five further swaps from every state with `λ ≥ 2⁻⁹`. This is the split the table uses.
- **Checked on research** (`certificate-review/exp64_charge.py`): the exp64 charge `G·2^−(116n+4) ≤ ρ^(1+n)` and the boundary inequality `2^(116n+4) ≥ 2¹¹·ρ^−(2(1+n))`, for `n` from 1 to 64, with `ρ = 537/2000`. The script writes the boundary with `2¹¹`, the threshold of a split at `2⁻¹¹`, and not with the `2⁹` of the table's split. The `2⁹` form has the smaller right-hand side, so it follows; that step is **Unproved** in the sense of this section, a one-line argument with no checker (D18 of 2.5).
- **Checked on research**, a second route at one threshold throughout (`tail-proof-and-search/cellmap.c`, counts in `results/mycounts_full.txt`): fewer than five further swaps from every state with `λ ≥ 2⁻¹¹`. With the tail from `2⁻¹¹`, the band ratios down to `2⁻¹¹` and the inequalities above as written, every count is at most the table's: 280/360/415/545/718 for generic signing, 267/347/402/532/705 for the guarded class, 208/323/308/410/637 for key generation, 21/22/22/22/23 for the secret ideal under exp64, and 196/257/297/395/525 for the challenge. So each entry of the table is an upper bound certified at a single split, and it is not the least one.
- **Checked on dev** (`test_native_schedule_table`): the table equals what `scripts/stage2c_oracle.py` computes from the class bounds and five literals, `BANDS`, `MAIN_RATIO`, `MAX_POTENTIAL`, `TAIL_THRESHOLD` and `TAIL_SLOTS`. That test reproduces arithmetic. It does not justify the literals, which are the outputs of the checkers above.
- **Measured** (`tail-proof-and-search/hunt.py`): no input was found that needs more steps than the table. The search was short: 1,800 seconds a cell. [Independent certificate review, §§1–4](https://github.com/Shekyl-Foundation/shekyl-prism/blob/c9a92cded9a0ce713570acdca3fa0b90d213e1fb/research/certificate-review/REPORT.md) · [Corrected head enumeration](https://github.com/Shekyl-Foundation/shekyl-prism/commit/df92507)

The native prototype retains this table as its five-set benchmark baseline. The subsequent independent tail proof extends the four-swap bound to λ ≥ 2⁻¹¹ and supports shorter schedules. At P500 the extra reduction would save one of 546 generic steps or one of 533 guarded steps. The general secret-ideal exp64 row still needs a class-specific count. The P664 search found an input requiring 22 steps. [Tail proof, counts and search witnesses](https://github.com/Shekyl-Foundation/shekyl-prism/blob/1d6e0cf/research/tail-proof-and-search/REPORT.md)

For the generic HNF, `R₀=4Tmax²/p`. The bound on `C₀²/Δ` at norm T is `(8T²+p)²/(4pT²)`. Its maximum on the admitted norm interval occurs at an endpoint. For key generation of fixed norm D, use T=D at both endpoints. For guard F=256 and challenge bound Q, the guarded ratios are at most `4F²Q²` and `4F²(1+Q)⁴/Q²` respectively. They follow from the starting columns, carried norm and guard below. The oracle uses an integer upper bound on √p in the guarded C₀ bound.

Key generation and decode both establish Q4 and check the same factor-256 guard for a stored pre-reduced basis, `0<nrd(uₛ)≤nrd(vₛ)≤256√p·N`. In numerator units the upper check is `N4(vₛ)²≤p·(1024N)²`; compare in a width justified for the accepted input encoding. Verify the ideal, its span and the basis invariants at construction or import. A decoder rejects a basis that fails these conditions before selecting the schedule. The operation and key format selecting a row must be public. **Measured** (`q5-width-proof/run_empirical.py`): factor 256 refused none of 10,000 sampled ideals a set. Those were random ideals of a model order, exactly reduced, half of them at the bound `B`. None came from our key generation, which does not exist yet, so this says nothing yet about the keys the signer will make. A valid input can fail the guard. The rate bears on Q4, which is ruled at stage 5 against real key generation.

#### Widths of the reduction (Q5)

This is the statement Q5 of 2.1.2 asks for. The reducer does not carry the Gram matrix of 2.1.2's row 3. It carries the *normalized* form, divided by `2T`:

    A = N4(U)/(2T),   C = N4(V)/(2T),   h = (h₀, h₁) = (D(V,U), D(V,JU))/(2T),   A·C − h₀² − h₁² = p.

The divisions are exact for a basis of an ideal of norm `T` (the constructor checks each, and the determinant). `A` is twice the form's first diagonal entry.

**The starting bound `M₀`** is a public bound on the larger of `A` and `C` before the first step, for each input class. The two bounds are **Unproved**, argued here; the arithmetic from them to the widths is **Checked on research** (`widths.py`):

- *Generic.* `A = 2T` and `C = (x² + y² + p)/(2T) < 4T + p/(2T)`, so `M₀ = 4·Tmax + ⌊p/2⌋ + 1`, with `Tmax = 2^(B + 2e − 5)` for signing.
- *Guarded* (the intersection of 2.4 from an admitted key). `U = q·v` and `V = u + γ·v`, with `N4(u) ≤ N4(v) ≤ 1024·√p·N` (A10, A11) and `|γ|² ≤ q²/2`. So `A ≤ 512·√p·q` and `C ≤ 512·√p·(1 + q)²/q`, and `M₀ = 512·⌈√p⌉·(qmax + 3)`, with `qmax = 2^(2e−5)`. The secret norm cancels.

The constructor refuses, by the mark, a start whose `A` or `C` exceeds its class's `M₀`.

**The lemmas.** W1 to W4 are **Unproved**: they are argued below, and the research report that names them (`research/normalized-gram` REPORT section 4) gives each one line. What research has for them is **Measured**: `bounds_ng.py` compared every observed intermediate of its replay with these factors of `M₀` and found none above. W5 is **Checked on research** (`research/stage2c-design-notes` NOTES 2.4 has the proof; `check_exp64_words.py` asserts it on 200,440 operand pairs). Write `q_j = h_j/A` for the exact quotient and `m_j` for the multiple a step subtracts.

- **W1.** `A` and `C` never exceed `M₀`, and `|h_j| < M₀`. A half-up rounding has `|q_j − m_j| ≤ 1/2`, and it is zero when `|q_j| < 1/2`; an exp64 big step has `m_j` between 0 and `q_j`. Either way `|q_j − m_j| ≤ |q_j|`, so the new `C`, which is `C − A·Σ(q_j² − (q_j − m_j)²)`, is at most `C`. A swap exchanges `A` and `C`. And `h₀² + h₁² = A·C − p < M₀²`.
- **W2.** The quotient's intermediates are below `9·M₀`. The estimate `m̃` is within one of the half-up quotient in the window, and below `|q_j|·(1 + 2⁻⁶³)` at its scale on the big path. So `|m̃·A| ≤ 2.5·M₀` and the correction `X = 2·(h − m̃·A) + A` has magnitude at most `5.1·M₀`. Both paths are computed on every step, so the bound covers the discarded one.
- **W3.** The update's intermediates are below `2.25·M₀`: `|m_j·A| ≤ |h_j| + A/2 ≤ 1.5·M₀`; the new `h_j` is `A·(q_j − m_j)`, at most `M₀`; and `|m_j·(2h_j − m_j·A)| ≤ A·(|q_j| + 1/2)² ≤ C + |h_j| + A/4 ≤ 2.25·M₀`. After the first component's product is subtracted, `C` lies between its old and its new value.
- **W4.** A coordinate of `U` or `V` is at most `√(2·Tmax·M₀)`, since its square is at most `N4 = 2T·A`. A step's partial results are at most four times that: `|q| ≤ √(C/A)`, so a product of a coordinate with a quotient component is at most `1.5·√(2·Tmax·M₀)`, two of them are subtracted, and the result is again a coordinate.
- **W5** (word level). With `k = max(0, bl(A) − 64)` and `n = A >> k`: `n` is in `[2^63, 2^64)` when `bl(A) ≥ 64`; the dividend `|h| >> (k + s)` is below `2^124` and fits two limbs (the research checker asserts the looser `2^125`); the quotient word is below `2^62`; every shift count is in `[0, 64·W)`.

**The widths.** Signing's generic class has the largest `M₀`, so it sets the width for the set. `W` limbs hold the Gram form, a coordinate and the carried norm; `2W` limbs hold the constructor's numerators before the division by `T`, and the product that checks that division.

| | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `M₀`, generic signing, bits | 652 | 841 | 974 | 1,283 | 1,693 |
| `M₀`, guarded, bits | 626 | 815 | 948 | 1,257 | 1,667 |
| `9·M₀` (W2), bits | 655 | 844 | 977 | 1,286 | 1,696 |
| `4·√(2·Tmax·M₀)` (W4), bits | 653 | 842 | 975 | 1,284 | 1,694 |
| The carried norm `T < Tmax`, bits | 649 | 838 | 971 | 1,280 | 1,690 |
| **`W`, limbs**; its width in bits | **11**; 704 | **14**; 896 | **16**; 1,024 | **21**; 1,344 | **27**; 1,728 |
| A numerator of the constructor: the largest of `8·Tmax² + p`, `2·Tmax·M₀` and `M₀²`, bits | 1,303 | 1,681 | 1,947 | 2,565 | 3,385 |
| The product that checks a division by `T`: below `2^(64W)·Tmax`, bits | 1,354 | 1,735 | 1,996 | 2,625 | 3,419 |
| **`2W`, limbs**; its width in bits | **22**; 1,408 | **28**; 1,792 | **32**; 2,048 | **42**; 2,688 | **54**; 3,456 |

The magnitudes are signed, and the sign is held beside the limbs (2.1.3), so a magnitude needs no bit for it. The narrowest margin is 32 bits, the Gram form at `p664`.

The figures of this table were recomputed for this section from `prism-vectors/data/signer/<set>.txt` and agree with `research/stage2c-design-notes/results/widths.txt` (checker `widths.py`, which also asserts that `2W` limbs are fewer than the general `LIMBS` of 2.1.2). D1 checks these table entries and the Rust widths. At P500 the exclusive multiply-back limit itself needs 2,625 bits. A product strictly below it needs at most 2,624. The table uses the former convention at every set.

**What this does to an overflow.** For a start the constructor accepts, W1 to W5 say no mark is set by the reduction. W1 to W4 are unproved and not reviewed, so O33 stays open and the exits keep their present treatment (2.1.3). The older paragraph on the exact step's `3M` bound, above, concerns the oracle's unbounded integers and is not what the widths rest on.

Provenance for the widths: [Lemmas W1 to W4](https://github.com/Shekyl-Foundation/shekyl-prism/blob/35c59c6cca8c9d97701395802a308c9df6e06d01/research/normalized-gram/REPORT.md) · [W5 and the width script](https://github.com/Shekyl-Foundation/shekyl-prism/blob/35c59c6cca8c9d97701395802a308c9df6e06d01/research/stage2c-design-notes/NOTES.md) · [Counterexample to the clamp](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/q5-width-proof/REPORT.md)

#### Executable acceptance cases

At toy prime `p=3` with ideal norm `T=5`, start with `U=(10,0,0,0)` and `V=(4,9,1,0)`. The first step subtracts `iU` and swaps. The new first vector `(4,−1,1,0)` already has the minimum numerator norm 20. The second vector still has projections `2` and `+1/2` on the first vector and its rotation (inner products divided by 20). The second step subtracts the multiple `2+i`, producing `(1,−2,−2,−1)`, also of norm 20. Equal norms preserve the order. A count of one swap therefore requires two active steps on this input.

Run `python3 -B -S scripts/stage2c_oracle.py`. It recomputes each schedule from the class bounds `A₀`, `Δ` and `C₀`. Exact reduction and exp64 are one Gaussian step: the quotients differ, and the driver takes a step count. For the variable-time exact oracle, let A₀ be the first numerator norm after initial ordering. Every swap strictly lowers this positive integer, so at most A₀−1 swaps and one final size reduction are possible. The oracle checks that the norm decreases at each reported swap and rejects a zero first norm. The P500 fixture also runs each published column as that count. The oracle checks both exp64 quotient paths, and it requires every in-window quotient on a six-bit box and on divisors wider than 64 bits to equal the exact half-up rounding. The window correction is the section's `X`. It also checks signed half ties, strict swaps, lattice span and the norm form on explicit combinations. Tiny lattices admit an exhaustive shortest-vector check. All five field weights are exercised. The P500 input in `scripts/fixtures/stage2c_p500.json` comes from the pinned width study's `crafted_saturation.py` (seed 77). It includes the model-order lattice where the bounded quotient stalls and the associated O0 numerator lattice. The two minimum values were computed independently with PARI/GP 2.17.2. For the input columns B, form `G=Bᵀ diag(1,1,p,p) B`, compute `L=qflllgram(G,1)`, then run `qfminim(LᵀGL,,1,2)` at 1000 decimal digits and evaluate the returned minimizing vector in the exact integer form. The model-order minimum is in integer coordinates; the O0 minimum is in numerator units.

The Rust implementation must agree with these conventions, preserve each lattice, obey the certified schedule, and provide release-build timing, control-flow and secret-address evidence on the targets it supports.

### 2.4 Intersection and the equivalent ideal (stage 2d)

**Status (2026-11-28).** *Implemented as a prototype:* the guarded intersection (`hazmat::ideal::GuardedIdeal::intersection`) and the norm form handed to a consumer (the reducer's `Reduced::form`). *Proposal, with no code and no checker on `dev`:* the shortest-equivalent ideal. Nothing here is reviewed.

Signing needs the ideal `I_s ∩ I_q`, where `I_s` is the admitted secret ideal of norm `N` and `I_q` is a left ideal of `O0` whose norm is the challenge degree `q`. It reduces that intersection (2.3) and passes on an equivalent ideal of small norm. Q3 of 2.1.2 described the intersection as a sum of eight generators brought to normal form. The signing path does not do that; this section says what it does and why the two agree.

#### 2.4.1 The guarded intersection

**Inputs.** An admitted ideal with its pair `(u, v)` and norm `N`; the public challenge scalar `s`, in the verifier's bytes; and a Gaussian integer `r`, the root of the challenge ideal, which is secret.

**The challenge ideal.** `q = 2^(2e−5) − s²` (VERIFIER_SPEC). For a Gaussian integer `r` with `r·r̄ + p ≡ 0` modulo `q`, define on numerators, in the Gaussian coordinates of 2.2.2,

    ρ(z₁, z₂) = z₁ − z₂·r   modulo q,   a map from `O0` to `Z[i]/q`.

`I_q` is the kernel of `ρ`, and it is a left ideal of `O0` of norm `q` (**Unproved**). `ρ` is `Z[i]`-linear and onto, since `ρ(2,0,0,0) = 2` is a unit, so the kernel is closed under `i` and has index `q²`. It is closed under `H`: by the formula of 2.2.2, `2·ρ(H·x) = i·(z₁ − r·z₂) − (p·z̄₂ + r·z̄₁)`, and for `x` in the kernel, where `z₁ ≡ r·z₂`, this is `−(p + r·r̄)·z̄₂ ≡ 0`. Without the congruence on `r` the kernel is not an ideal.

**The construction.** In `Z[i]/q` let `γ = −ρ(u)/ρ(v)`, with both of its integer components taken in `[−(q−1)/2, (q−1)/2]`. The result is

    first = q·v,    second = u + γ·v,    carried norm T = N·q.

**Theorem (Checked on research: `research/signing-intersection-oracle` REPORT section 3 as corrected at `0a696a4`, checkers `toy.py`, `medium.py`, `check.py`).** If `(u, v)` is a `Z[i]`-basis of `I_s` and `ρ(v)` is a unit of `Z[i]/q`, then `Z[i]·first ⊕ Z[i]·second = I_s ∩ I_q`, this ideal has norm `N·q`, and `I_s + I_q = O0`.

*Proof.* An element `w = α·u + β·v` of `I_s`, with `α` and `β` Gaussian integers, is in `I_q` exactly when `α·ρ(u) + β·ρ(v) = 0`, that is when `β ≡ γ·α` modulo `q`. The pairs `(α, β)` with that property are the `Z[i]`-lattice spanned by `(1, γ)` and `(0, q)`, of index `q²`. Those two pairs are `second` and `first`. So the two vectors span the intersection, its index in `I_s` is `q²`, its index in `O0` is `N²·q²`, and its norm is `N·q`. `ρ` restricted to `I_s` is onto because `ρ(v)` is a unit, which is `I_s + I_q = O0`. ∎

The Gaussian determinant of the result is `−q·det(u, v)`, of squared magnitude `4T²`, as P2 requires of a basis of an ideal of norm `T`.

**Why `ρ(v)` is a unit on an admitted key.** A non-zero element of `I_q` has reduced norm at least `q`. By A11 and A2, `nrd(v/2) ≤ 256·√p·N < 256·√p·2^B`, and `(256·2^B)²·p < 2^(4e−12)` at all five sets, with 397, 552, 645, 897 and 1,225 bits to spare (**Checked on dev**: `scripts/stage2d_fixtures.py` asserts the inequality). The function requires `q` to have exactly `2e − 5` bits, so `q ≥ 2^(2e−6)`, and `v` is not in `I_q`: `ρ(v) ≠ 0`. `s` is odd, so `q ≡ 7` modulo 8, and for a prime `q ≡ 3` modulo 4 the ring `Z[i]/q` is a field. So `ρ(v)` is a unit.

**Comaximal is not coprime.** The unit condition gives `I_s + I_q = O0`. It does not give `gcd(N, q) = 1`: two different ideals of the same norm can be comaximal (**Checked on dev**: `comaximal_ideals_can_have_equal_norms`, at `p = 3` and norm 7). The theorem does not need coprime norms. Q3's formula does, and there it holds because `q` is prime and `0 < N < 2^B ≤ 2^(2e−6) ≤ q`.

**What the function checks, and what it does on failure.**

| Condition | Depends on | Behaviour |
| --- | --- | --- |
| The scalar's length is the set's; `q` passes the verifier's primality predicate; `q` has exactly `2e − 5` bits | Public values only | Returns nothing, at once |
| `r·r̄ + p ≡ 0` modulo `q` | The secret root | Every output is marked |
| The inverse of `ρ(v)·conj(ρ(v))`, computed as a power, multiplied back gives 1 | The key and the root | Every output is marked |
| An arithmetic overflow | Secret values | The mark, on what it reaches |

"Every output" is the nine values: the carried norm and the eight coordinates. A marked value refuses at the existing exits (2.1.3); the intersection adds no exit and no branch. Signing has no retry here: a marked intersection fails the signature.

The primality predicate is the verifier's, a probable-prime test. The multiply-back certifies that the value used is an inverse of `ρ(v)·conj(ρ(v))`; it is not a test of primality, and a composite `q` can pass it (the residue 1 does, in any modulus). (Corrected 2026-11-28: this said a composite `q` would fail it.) What it gives is soundness of the construction for whatever `q` was accepted: the theorem needs a unit, and a verified inverse is one. What is proved unreachable is narrower, and its two hypotheses are carried forward to the signing boundary: **for a prime `q` and a root that is a root**, neither secret failure can happen on an admitted key. For a probable prime that is not prime, or a wrong root, a marked result and a refused signature are possible, and the refusal is observable. Stage 5 states which of the two it assumes of `q`.

**Arithmetic and widths (reviewed; arithmetic checked by D16).** The residues are computed in Montgomery form modulo the public `q`, with `R = 2^(64W)`. All values are of the secret type and the modulus is public.

| | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `q`: exactly `2e − 5` bits | 491 | 643 | 747 | 995 | 1,323 |
| The carried norm `T = N·q`: below `2^(B + 2e − 5)`, bits | 649 | 838 | 971 | 1,280 | 1,690 |
| A coordinate of `first` or `second`, and each partial sum: at most `q·c`, with `c` of 2.2.4, bits (corrected 2026-11-28; each was one too high) | 638 | 827 | 960 | 1,269 | 1,679 |
| Width of `W` limbs, bits | 704 | 896 | 1,024 | 1,344 | 1,728 |
| A Montgomery product before reduction: below `q·R`, bits | 1,195 | 1,539 | 1,771 | 2,339 | 3,051 |
| Width of `2W` limbs, bits | 1,408 | 1,792 | 2,048 | 2,688 | 3,456 |

`q < R/4` at every set, which the one conditional correction after a Montgomery reduction needs. A coordinate of the key is folded into a residue bit by bit, so it may have either sign and any length up to `W` limbs. The loop reads each magnitude bit by public index (`SecretInt::magnitude_bit`) and applies the sign once, after the fold, so the loop makes no zero test. The research report states that it proved no bound inside the function. O39 records the subsequent review. D16 checks these rows from the parameter files.

**The compiled code (ledger O49).** `scripts/ci/check_ct_taint.py` runs admission, the signing intersection and the guarded reduction under Memcheck, in the example `prism-ideal/examples/ct_taint.rs`.

- *Which binary.* Cargo builds the example with the release profile, with line tables added so that a report names its source line. Generic code is compiled in the crate that uses it, so this is the code a signer that links the library gets from the same compiler and profile. It is not every build: another crate, profile, compiler or target can compile the same source differently, and the check says nothing of those. The barrier rule of 2.1.3 is the defence there.
- *What is secret in it.* Before the example reads them, the runner marks undefined the key's norm, its root, the pair `(u, v)` and the challenge root `r`. The challenge scalar is public and is not marked. So the normal form built from the norm and root, all of admission, the intersection and the reduction run on undefined values. The reducer takes the intersection as a guarded basis and runs `Schedule::StepTable` with the public bounds for the set.
- *What may be reported.* One place must be: the admission exit, which is the statement of `GuardedIdeal::admit` that declassifies the verdict (2.1.3, row 3) and what that statement calls. The runner finds it by its source line. A run with no report there fails, because then nothing was secret. Memcheck keeps the verdict undefined after the exit, so the example's own test of the returned value is allowed as well. A report anywhere else fails the check.
- *Controls, in every run.* The runner copies the tree and plants one branch at a time: on a coordinate of the key at the top of `Modulus::encode`, which must be reported from inside `Modulus::residue`, on the challenge root at the top of `GuardedIdeal::intersection`, and on a basis coordinate in `Basis::step`. Each must be reported at its planted line at every set, and nothing else may be.
- *Where it runs.* Both test jobs of the pull-request CI, x86-64 and AArch64, on every committed key of every set: six keys a set.

**Measured** (NOTEBOOK 2026-12-04): on the tree before the fix the check reports `Modulus<11, 22>::encode` at P248, at the sign of the shifted magnitude, for the challenge root and for the key's coordinates, at all six keys, and nothing at the other four sets. With the fix it reports the exit alone at all five. The bare-`rustc` probe of `check_ct_shift.py` compiled the same source without the branch and never reported it, which is why this check does not use that probe.

**Unproved:** that the compiled code is free of other secret-dependent timing. Memcheck reports branches and addresses that depend on an undefined value. It does not report an instruction whose time depends on its operands, and it sees only the inputs it is run on.

**Tests.**

- **Checked on dev**: `guarded_intersections_match_the_coprime_lattice_sum` crosses the six public keys with the six public challenges at each set. For each pair it computes, in unbounded integers in the test binary, the column normal form of Q3's eight generators and compares it with the normal form of the four returned columns, and it checks the carried norm. This is Q3 kept as the independent oracle.
- **Checked on dev**: `replays_all_five_sets` runs the pinned corpus of 56 public rows a set (`prism-vectors/data/signer/intersection/`): admission refusals, public challenge refusals, marked outputs and successful intersections, with all nine returned values, the four normalized Gram entries after the initial ordering, and both reduced diagonals. The expected values of this corpus were recorded from the Rust prototype and then confirmed against four independent constructions (**Checked on research**: `oracle.py`, `check.py`; 280 of 280 rows).
- **Checked on dev**: `intersection_spans_match_oracle_hnfs_at_all_five_sets` runs a second corpus (`intersection/hnf/`, 26 rows a set) whose expected values were written by the independent oracle before the Rust code was run on them (**Checked on research**: `followup/gen_oracle_fixtures.py`): 19 normal forms, 4 admission refusals, 2 public refusals and 1 marked row a set. It includes admitted composite odd norms, prime powers and the guard's boundary.

Both corpora are on `dev`, identical to research's files. Their generators are not (2.5). The compiled code and what it leaves on the stack are not reviewed (section 0).

**Why not Q3's normal form.** A normal form at the modulus `2·N·q` would need Barrett products of 31, 40, 46, 61 and 80 limbs (**Checked on research**: `research/fixed-modulus-hnf`, `widths_table.py`), against 22 to 54 here.

Provenance: [Oracle report, as corrected](https://github.com/Shekyl-Foundation/shekyl-prism/blob/0a696a49b5d723eb7543f44be68842ad3461d18d/research/signing-intersection-oracle/REPORT.md) · [Oracle-only fixtures and the comaximal correction](https://github.com/Shekyl-Foundation/shekyl-prism/blob/0a696a49b5d723eb7543f44be68842ad3461d18d/research/signing-intersection-oracle/followup/FOLLOWUP.md)

#### 2.4.2 The shortest-equivalent ideal

**Built in part 3c** as F9, `prism_norm_equation::equivalent::shortest_equivalent` (3.5.3), which is its one consumer's entry. The statement below is checked on `dev` by `scripts/stage3c_oracle.py` (`check_shortest`, `check_controls`), for a general Gaussian pair.

Take an ideal `I` of norm `T` with a reduced Gaussian pair `(U, V)` (2.3), so that `β = U/2` is a shortest non-zero element of `I`. The ideal `I' = I·conj(β)/T` is equivalent to `I` and has norm `N' = nrd(β)/T`, the smallest norm in the class.

Write `A' = N4(U)/(2T)`, `g = (D(V,U) + D(V,JU)·i)/(2T)` and `ε = det(U, V)/(2T)`: the normalized Gram entries the reducer already carries, and one determinant.

**Statement (Checked on dev since part 3c, at toy primes, exhaustively: `scripts/stage3c_oracle.py`; and on research at the five sets: `research/shortest-equivalent-shortcut` REPORT, checkers `run_real.py`, `toy_exhaustive.py`, `negative_controls.py`).** `ε` is one of `1, −1, i, −i`. `I'` has norm `N' = A'/2` and the Gaussian pair `(A', 0, 0, 0)` and `(g, ε)` in numerators. No normal form is computed.

*Proof.* Right multiplication by `conj(β)/T` commutes with left multiplication by a Gaussian integer, so it takes the pair `(U, V)` of `I` to a pair of `I'`. In Gaussian coordinates `conj(u₁ + u₂·j) = ū₁ − u₂·j`, and

    V·conj(U) = (v₁·ū₁ + p·v₂·ū₂) + (u₁·v₂ − v₁·u₂)·j,

whose first component is the Hermitian product `D(V,U) + D(V,JU)·i` and whose second is `det(U, V)`. So the images have numerators `U·conj(U)/(2T) = (A', 0)` and `V·conj(U)/(2T) = (g, ε)`. For a left ideal of a maximal order, `I·conj(I) = T·O0`, so both images are in `O0` and `g` and `ε` are Gaussian integers. `|det(U, V)|² = 4T²` (P2), so `|ε| = 1`. The norm is `nrd(β)/T = N4(U)/(4T) = A'/2`. ∎

The report gives a second proof that `ε` is a unit which uses only the action of `j` and not `I·conj(I) = T·O0`; neither is machine-checked.

**The form passed on.** Multiplying the second vector by `conj(ε)` gives the generic generator `(r, 1)` with `r = conj(ε)·g`, and `(A', 0)` is the pivot `2N'`. So `I'` is in the generic shape of 2.2.2 with norm `N'` and root `r`.

- For a normal form, reduce both components of `r` modulo `A'` into `[0, A')`.
- A consumer that wants the reduced convention centres them into `[−A'/2, A'/2)` with the reducer's half-up rule. The rotation preserves both Gram diagonals but can move a negative half tie onto the excluded endpoint: at `p = 3`, `T = 5` it sends `g = −i` to `r = +i` with `A' = 2`. Both generate the same ideal, and only `−i` is the centred representative.

**`N'` can be even.** About two outputs in five are (**Measured**: 22 of 55 rows and 3,291 of 7,300). This output is not a key and A1 does not apply to it; a consumer must accept an even `N'`. A native implementation derives `g` and `ε` with exact divisions that are checked.


Provenance: [Shortcut proof and lattice comparison](https://github.com/Shekyl-Foundation/shekyl-prism/blob/08033e2c73ffbfa2ddfc384d14006eef0cda5bf7/research/shortest-equivalent-shortcut/REPORT.md)

#### 2.4.3 The basis and norm form passed to a consumer

Kept from the first draft. The form's orientation and its exact divisions are **Checked on dev** (`test_form_orientation_and_denominator`, and the reduced forms of the corpus in `replays_all_five_sets`). The account of the pinned C code's scaling is **Unproved**: it was read in the source at the links, and no differential test compares the two forms yet.

Let `B=(U,JU,V,JV)` in column order. Its numerator Gram matrix is `Wᵢⱼ=D(Bᵢ,Bⱼ)`. The upper-right two-by-two block has rows `(h₀,−h₁)` and `(h₁,h₀)`. The integral class norm form for the native consumer is lower triangular:

- `Fᵢᵢ = Wᵢᵢ/(4T)`.
- `Fᵢⱼ = 2Wᵢⱼ/(4T)` for `i>j`, and zero for `i<j`.

For every integer coefficient column `c`, `cᵀFc = N4(Bc)/(4T) = nrd(Bc/2)/T`. For an integral ideal of norm `T`, element norms are multiples of `T`; evaluating on one column and on each pairwise sum gives the exact divisions above. A remainder is an invariant failure. In the pinned C code, `quat_lideal_class_gram` divides the doubled numerator Gram by `denom²·T`. After reduction, `quat_lideal_reduce_basis` multiplies back by `denom²`, halves the diagonal and clears the upper triangle. Thus with the same basis over two, C's returned triangular form is `4F`. Differential tests using different bases must apply the corresponding change of coordinates before comparing values. [Pinned C class Gram](https://github.com/mariascrs/PRISM_v2/blob/87fad7da5f12f79112521677f4f5530672afe9ba/src/quaternion/ref/generic/ideal.c#L237) · [Pinned C reduced form](https://github.com/mariascrs/PRISM_v2/blob/87fad7da5f12f79112521677f4f5530672afe9ba/src/quaternion/ref/generic/lll/lll_applications.c#L6)

### 2.5 What part D brings to `dev`

Sections 0 and 2.2 to 2.4 rest on checkers that are on the `research` branch and not on `dev`. Each claim is stated where it is used, with its checker's name; the links are provenance. This is the list of what must move so that `dev` can check what it states. A row marked *normative* supports a statement the code on `dev` depends on today. The others support a statement kept for the record, and may stay on `research` until their subject is built.

Most of these scripts need a Sage environment (Sage, cypari2, gmpy2, sympy), and CI runs its oracle scripts with the standard library alone. Part D decides, checker by checker, between a port and a pinned environment.

**Arithmetic mutation tests (O36).** The nightly’s `mutants-arith` job tests the ideal layer’s arithmetic calls against its release library and integration tests. `scripts/ci/arith_mutants.py` tokenizes the five scoped Rust sources, skips test items and applies one substitution to a temporary tree per trial. The rules cover arithmetic, sign and bit predicates, conjuncts, strict comparisons, shifts, width conversion, overflow marking and selection. The nightly checks the inventory and both controls and reports the test verdicts by rule. The corpus and checks exercised by a mutant determine whether it is caught. A surviving mutant needs a distinguishing contract test, a structural removal or a checked equivalence.

**Normative.**

| # | Supports | Bring (path on `research`, commit) | Depends on | On `dev` today |
| --- | --- | --- | --- | --- |
| D1 | 2.3 widths: `W = 11, 14, 16, 21, 27` and `2W` from `M₀`, `9·M₀`, the coordinate bound, the constructor's numerators and the division check | `stage2c-design-notes/widths.py` @`35c59c6` | Standard library | `scripts/ideal_widths.py` compares the derived widths with the specification and Rust types in CI |
| D2 | 2.3 W5, the word-level bounds of the shared division, on 200,440 operand pairs | `stage2c-design-notes/check_exp64_words.py` @`35c59c6` | Standard library | `scripts/exp64_words.py` checks the shared-division word model in CI, alongside the Rust quotient tests |
| D3 | 2.3 W1 to W4: the statement, and the check of every observed category against its factor of `M₀` | `normalized-gram/REPORT.md` section 4, `bounds_ng.py`, `ngram.py` @`35c59c6` (a directory the specification did not cite before 2026-11-28) | gmpy2, `q5common.py`, `results/gen_p*.json` | No |
| D4 | 2.3 schedule: the 8,758 cells, depth 14, `g ≥ 1`, the largest potential, the main ratio and every band ratio down to `2⁻⁸` | `tighter-progress-certificate/results/cert_2685.txt` @`df92507` (data) and `certificate-review/cellcheck.py` @`c9a92cd` | gmpy2. The command for the `2⁻¹⁰`, `2⁻⁹` and `2⁻⁸` bands is not recorded and must be reconstructed | Its outputs, as the literals `BANDS`, `MAIN_RATIO`, `MAX_POTENTIAL` |
| D5 | 2.3 schedule: at most four further swaps from every state with `λ ≥ 2⁻⁹` | `certificate-review/tailcert.c`, `results/tail_s*.txt` @`c9a92cd` | A C compiler with `-frounding-math`. Three of the runs' command lines are recorded; the rest are named only by their result files | The literals `TAIL_THRESHOLD`, `TAIL_SLOTS` |
| D6 | 2.3 schedule: units (`Δ = 4pT²`, `pT²/4`, `p`), the recurrence, the endgame, Lemma C, the head inequality | `certificate-review/lemmas.sage` @`c9a92cd` | Sage | Part: `test_native_hermitian_determinant` |
| D7 | 2.3 schedule: the exp64 charge and boundary inequalities | `certificate-review/exp64_charge.py` @`c9a92cd`, restated for the `2⁻⁹` split | `cert_2685.txt` | No |
| D8 | 2.3 schedule: the counts for every split, of which the table is the row `review-split-2^-9` | `certificate-review/mycounts.py` @`c9a92cd` | `cert_2685.txt`, the parameter files | Yes for the counts (`test_native_schedule_table`); the script is the independent recount |
| D9 | 2.3 exp64: Lemma W, Lemma U and the bound on extra steps, by machine | `clamped-quotient-progress/progress_check.py`, `variants.py`, `certify.py` at the tip of `research` (`1cc5d26`), not at the commit cited before 2026-11-28 | gmpy2, copies of the Q5 scripts | Part: the oracle's exp64 tests |
| D10 | 2.3 "why the quotient is not clamped": the construction of the counterexample and the trace of the stall | `q5-width-proof/crafted_saturation.py`, `instrumented.py`, `gen_inputs.py`, `q5common.py` @`53e2eb4`; `clamped-quotient-progress/trace_counterexample.py` at the tip | gmpy2 | The P500 instance as a fixture. Nothing shows the clamp failing |
| D11 | 2.3 and 2.4: `Δ = 4pT²` for `O0` numerators, and the recount in those units | `clamped-quotient-progress/verify_finding.sage`, `verify_o0_counts.py` at the tip (absent at the commit cited before) | Sage | Part: `test_native_hermitian_determinant` |
| D12 | 2.4.1: the theorem checked exhaustively at toy primes and on a medium sweep, and the corpus regenerated | `signing-intersection-oracle/oracle.py`, `toy.py`, `medium.py`, `gen_corpus.py`, `make_fixtures.py`, `check.py`, `check_fixtures.py`, `rust_harness/sio_dump.rs` @`0a696a4` | Sage, PARI, the harness binary built on `dev` | The corpus itself, and the Rust replays. No independent generator |
| D13 | 2.4.1: the second corpus, generated by the oracle alone; composite norms; comaximal against coprime | `signing-intersection-oracle/followup/common.py`, `gen_oracle_fixtures.py`, `confirm_oracle_fixtures.py`, `composite_sweep.py`, `shared_factor_toy.py` @`0a696a4`. No command line is recorded | `../oracle.py`, Sage | The corpus itself; one hand case (`comaximal_ideals_can_have_equal_norms`) |
| D14 | 2.4.1: the corpora's checksums and the definition of their columns | `signing-intersection-oracle/fixtures/MANIFEST.txt`, `followup/fixtures_oracle/README.md` @`0a696a4` | — | No |
| D15 | Section 0, the timing procedure: the harness, the key pool and its generator, the verdict script, the pinned RTLF reference and the run that set the largest resolutions | `g7-rtlf/RULE-v2.md`, `v2/harness-v2.patch`, `v2/genpool.py`, `v2/keypool_p248.txt.xz`, `v2/extract_v2.py`, `v2/verdict_v2.py`, `rtlf_batch.R`, `pin.txt`, `v2/results/runV2/` at the tip | R with the pinned RTLF; research retains the original instrument and pool | `scripts/g7_verdict.py`, its CI self-test and `scripts/g7_replay_runv2.py` implement the verdict and replay. The `prism-ideal` example runs split, matched and v2. CI checks cell coverage, including admission. O46 tracks calibration. `docs/benchmarks/stage2c/` holds the earlier paired-t record |

**New, written or brought by part D** (D17 and D18 remain to be written; D24 exists outside the repository):

| # | Supports | What to write |
| --- | --- | --- |
| D16 | 2.2.4 and 2.4.1: the tables of admission's and the intersection's widths | `scripts/ideal_widths.py` recomputes the tables and checks ordinary product and Montgomery capacities in CI |
| D17 | 2.2.3: the "what would pass" column | A model of the eleven checks at toy primes that confirms each example fails its one check and no other |
| D18 | 2.3: the `2⁻⁹` form of the boundary inequality of D7 | The inequality restated and checked at the split the table uses |
| D24 | 2.2 to 2.4: the statements the review of 2026-11-28 derived | The review's own script, brought to `dev` as a separate review script and not merged with the generators it checks (Rick, 2026-11-28). A label moves to *checked on dev* only where the script reproduces the statement |

**For the record, not normative today.**

| # | Supports | On `research` |
| --- | --- | --- |
| D19 | 2.4.2, the shortest-equivalent ideal (built in part 3c, normative) | **Brought to `dev` in part 3c**, restated in the standard library in `scripts/stage3c_oracle.py`, since the research checkers need Sage: `check_shortest` (the lattice comparison of `check_lib.py` and the exhaustive run of `toy_exhaustive.py`, for a general Gaussian pair) and `check_controls` (`negative_controls.py`). Not brought: `run_real.py`, the same comparison at the five sets on research's fixtures, which stays on `research` @`08033e2`; on `dev` the five sets have the oracle's values against the Rust and, at three, the reference's least norm |
| D20 | 2.2.8, the fixed-modulus normal form (not built) | `fixed-modulus-hnf/` and `fixed-modulus-hnf-followup/` @`8293edc` |
| D21 | 2.3, the shorter schedule with the tail from `2⁻¹¹` (not adopted), and the search witnesses | `tail-proof-and-search/` @`1d6e0cf`: `cellmap.c`, `tail_lemmas.sage`, `hunt.py` |
| D22 | 2.3, the guard's rejection rate on sampled ideals | `q5-width-proof/run_empirical.py`, `analyze.py` @`53e2eb4` |
| D23 | Section 0: the barrier's build matrix and timing maxima; the stage 3 cost model | `ct-barrier-policy/` and `qlapoti-redesign/` @`53e2eb4` |

Several of these directories read files from research directories that no section cites: `lagrange-tour-bound` (`certify.py`), `rust-lagrange-ct` (vectors), `fixed-schedule-norm-equation` and `keygen-precompute`. Part D follows each import.

## 3. Stage 3: sampling, equivalent ideals and the norm equation — FUNCTIONAL SPECIFICATION, written and reviewed 2026-12-24

**Status (2027-01-01).** *Specification:* everything in 3.1 to 3.11. *Built, part 3b:* F1 to F6, as the module `number` of the crate `prism-norm-equation`, with the Python oracle, the reference's values at its three sets, a test that reaches each cap, the checker of its rows of 3.7 and its measurements (notebook, 2026-12-24, part 3b). *Built, part 3c:* F7, as the module `sample` (3.4), F8 (3.5.2) and F9 (3.5.3), as the module `equivalent`, F8's code in the private module `candidate`, with the oracle `scripts/stage3c_oracle.py`, the checkers of O-3.2, O-3.8 and O-3.9, the reference's least norm at its three sets, and their rows of 3.7 (notebook, 2026-12-25, part 3c and its entry for F8). *Built, part 3d:* F10, as the module `equation` (3.6), with the oracle `scripts/stage3d_oracle.py`, step 7's enumeration, the reference's witnesses at its three sets passed through E1 to E6, and its rows of 3.7 (notebook, 2026-12-31, part 3d); and its measurements, as ignored tests of the crate in the test-only module `measure`, with their output and tables committed (notebook, 2027-01-01, part 3d's second pull request). This is the section G3 requires before Stage 3 code, written under the ruling of 2026-12-24 (G8, "Rulings" at the head of this document): Stage 3 is built functionally, correct at all five sets and checked against oracles, and variable-time code is allowed until the hardening stage (G4). *Input to hardening, not a gate on Stage 3 code:* the fixed-work design of 3.12, kept from the design round of 2026-12-01. F7, F8 and F9 are measured, F9 on ideals of norm `D` and on the intersections of F8's keys (3.10); F10 is measured on those keys and intersections at `t = e` and `t = e − 2`, with the discard of a signing draw key by key and the paired run of R20 (3.10). The residue enumeration of 3.6 is committed, in the oracle and as a test of the crate, and 3.7 names the rows of its table that `scripts/ideal_widths.py` recomputes; what rests on an argument alone is labelled **Derived**. What part 3b executed is labelled **Ran** where it is stated: the reference's values (3.3, F2; 3.8) and the eight rows of 3.7 that `scripts/ideal_widths.py` recomputes.

**Labels.** Those of the head of this document. **Read**: read in the pinned reference (`external/PRISM_v2` at `87fad7d`) or in this repository at `27f8c2d`, at the place named. **Derived**: argued here, not machine-checked; the part that brings its checker is named. **Open**: not established, with what would close it. Section 3.11 lists every Open item.

**What "functional" allows, and what it does not (G8).** Allowed until hardening: a loop whose count depends on secret data, a retry, an early exit; arithmetic on secret values in the public integer type after a counted exit of 2.1.3; the reference's search strategy where it is the simplest correct one. Not allowed, now or later: a loop with no public cap, or an exhaustion with no defined error; a panic or an assertion reachable from data; a secret that is not wiped, or that reaches `Debug`, a log or an error's text; randomness from anywhere but the one injected source; unsafe code; a new dependency without a ruling; a silent wrap.

### 3.1 Scope, and the parts

Stage 3 is four groups of functions. Each names the reference function it corresponds to (**Read**, file under `src/quaternion/ref/generic/` unless another is given).

| # | Function | Corresponds to | Part |
| --- | --- | --- | --- |
| F1 | A uniform integer below a public bound, from the injected source | `ibz_rand_interval` and its relatives (`intbig.c`) | 3b |
| F2 | A square root modulo an odd prime | `ibz_sqrt_mod_p` (`intbig.c`) | 3b |
| F3 | A probable-prime test on a public integer | `ibz_probab_prime` (`intbig.c`, GMP's `mpz_probab_prime_p`) | 3b |
| F4 | Cornacchia for a prime: `x² + y² = c` | `ibz_cornacchia_prime` (`integers.c`) | 3b |
| F5 | The extended form: `x² + y² = M` for `M` a product of listed small primes and at most one large prime | `ibz_cornacchia_extended` (`integers.c`) | 3b |
| F6 | A reduced basis of a lattice of dimension 2 and determinant `n`, and a closest vector in it | `quat_dim2_lattice_short_basis` and the rounding step of `quat_qlapoti` (`qlapoti.c`) | 3b |
| F7 | A random left ideal of `O0` of a given prime norm | `quat_sampling_random_ideal_O0_given_norm`, prime branch (`normeq.c`) | 3c |
| F8 | An equivalent ideal of small prime norm, for key generation | `quat_lideal_prime_norm_reduced_equivalent` (`lll/lll_applications.c`) | 3c |
| F9 | The shortest equivalent ideal (2.4.2) | `quat_lideal_shortest_equivalent` (`qlapoti.c`) | 3c |
| F10 | The norm equation | `quat_qlapoti` and its helpers (`qlapoti.c`) | 3d |

`gcd`, `xgcd`, `inv_mod`, `sqrt_floor`, `sqrt_exact`, `jacobi`, `mul_mod` and `pow_mod` are already public in `prism-int` (`prism-int/surface.txt`, **Read**) with the conventions of 2.1.4. Stage 3 calls them and adds none of them again.

Not in Stage 3: `quat_represent_integer` (not on our path, 1.2); the action of an endomorphism on a basis, the chain, and anything else of Stage 4; the Montgomery model of a key (R3, ledger O28), which no function of this stage touches; it is looked at in Stage 4's section (ruled 2026-12-24, R9).

**The parts that follow, each after the one before is merged.** 3b: F1 to F6, the crate and its error type. 3c: F7, F8, F9. 3d: F10. This is the cut the brief of 2026-12-24 proposed. F6 is placed in 3b because it is arithmetic on public integers with no ideal in it.

### 3.2 Rules common to every function

**Types.** Every function of this stage computes in the public integer `Int<G>` at the general width `G` of 2.1.2 (26, 33, 38, 49, 65 limbs; 3.7 confirms it). A secret reaches the public type in one of two ways, and 3.9 lists every instance of both:

- *through a counted exit* of 2.1.3, when it comes from Stage 2 (a reduced pair, a norm form);
- *born public*: a value this stage creates from the random source (a root, a generator, a candidate) is secret and never was in the secret type. The count of `scripts/ci/check_secret_exits.py` does not see it. So that the hardening stage starts from a complete list (G8, guardrail 4), 3.9 has a row for each.

Both integer types wipe on drop (2.1.3). An error carries no value, and no function of this stage formats one.

**Errors.** One error type for the crate. Its variants: `Exhausted`, with the name of the cap that was reached (the names are the rows of the table below); `Source`, when the random source refuses; `Int`, an `IntError` from the integer layer, overflow included; `Invariant`, with a static name, when a stated identity fails (an exact division with a remainder, a failed multiply-back); `RefusedClass`, from F8 alone, when admission refuses the class of the ideal it was given (3.5.2, step 0), which is neither a cap nor a failed identity. An `Invariant` is unreachable if this section is right and is an error, never a panic, if it is not. Every place the reference asserts has a row in 3.3 to 3.6 saying which of these it is.

**Randomness.** One source, injected by the caller as a trait of this crate with one method, "fill this buffer or refuse". No function reads the clock, the operating system or a global. No dependency is added for it. Each function below states its draws so that a recorded stream replays.

**Caps.** Every loop has a public cap, and reaching it is `Exhausted`.

| Cap | Loop | Value at all five sets | From |
| --- | --- | ---: | --- |
| `uniform` | F1: draws until one is below the bound | 128 | Ours. Each draw is accepted with probability above 1/2, so exhaustion has probability below `2⁻¹²⁸` (**Derived**) |
| `root` | F7: attempts until a root is found | 256 | Ours. Each attempt succeeds with probability above 1/4, so below `(3/4)²⁵⁶ < 2⁻¹⁰⁶` (**Derived**, 3.4) |
| `box` | F8: candidates drawn from the box | 65,536 | Ours (**Derived** and **Measured**, below the table; kept by part 3c. A class admission refuses does not reach it: it is refused before a draw, R16). The reference walks its whole box, `(2·64 + 1)⁴ = 276,922,881` candidates with a primality test each (**Read**), and ends in `assert(found)`: that count is days of work and is not a cap |
| `passes` | F10: one pass is one multiplier of a generator, tried or skipped; a generator's draw belongs to the pass of its first multiplier (3.6, "Passes") | 400,000 | The reference's `20·20,000` (**Read**; item 26, R2). Unlike the reference's, it counts every generator draw and every skipped multiplier, which the reference's inner loops do not count. Kept; measured workable (2027-01-01, 3.10); exhaustion probability not established (R22) |
| `euclid` | F4, F6: division steps | `2·64·G` | The integer layer's own rule for Euclid's algorithm (2.1.6) |
| `nonresidue` | F2: candidates for a non-residue, from 2 up to 1,024 | 1,023 | Ours. The reference's search has no cap (**Read**). The density argument is below the table; no bound is proved at these sizes (**Open**, O-3.5) |
| `valuation` | F5: divisions by one listed prime, and the multiplications of the power in `Z[i]` for it | `64·G` | A value of `64·G` bits has no larger valuation |
| `gauss` | F8: steps of Euclid's algorithm in `Z[i]` on the coefficients | 32 | Ours. Each step at least halves the norm of the remainder and the operands have norm at most `2·64²`, so 14 steps suffice (**Derived**) |

**The cap `box` (Derived and Measured, part 3c).** The candidates are those of a class admission takes: step 0 of 3.5.2 has refused the others. A candidate is accepted when its `N'` is odd, prime, below `2^B` and coprime as step 3 asks; admission then takes it. What each test does, over 512 keys a set (3.10; notebook, 2026-12-25, F8):

- *Odd* (**Derived**, and **Measured**). On a reduced form `4·F00·F22 − F20² − F21² = p` (**Checked** on the 671 toy ideals) and `p ≡ 3` modulo 4, so exactly one of `F20`, `F21` is odd. For each parity of `F00` and `F22` the form is then odd on 6 of the 16 parity classes of the coefficients. The box has 65 even and 64 odd values of a coefficient, so between 0.6211 and 0.6289 of the candidates are even, by the class. Measured: 0.6234 to 0.6257. Three candidates in eight are odd, not one in two.
- *Prime* (**Measured**). An odd candidate is prime 0.80 to 0.87 times as often as an odd integer of its size (`2/ln N'`): 1.79%, 1.37%, 1.17%, 0.95% and 0.67% of the odd candidates at the five sets. The form's values are not as often prime as integers are; this is a measurement and no density is derived for the form.
- *Below `2^B`* (**Derived**). In a class inside the guard `F00 ≤ F22 ≤ 256·√p` and `|F20|, |F21| ≤ F00`, so `N' ≤ F22·(|a| + |b|)² ≤ 2²³·√p`, which is below `2^B`. The test of Q4 refuses no candidate of such a class: 0 of 639,426 measured.
- *Coprime* (**Derived**, 3.5.2). After a prime `N'` it refuses only when `I` is principal: 0 measured.
- *Admitted* (**Derived**, 3.5.2, "The guard and the class"). Admission refuses every candidate of a class or none, and step 0 has tested which: after it a refusal by admission is an `Invariant`. No class was refused among the 2,560 measured.

So in a class admission takes, an odd prime candidate is accepted: 512 of 512 at each set. A candidate is accepted with probability 0.00671, 0.00517, 0.00438, 0.00356 and 0.00252 (512 keys over the candidates drawn: 76,328, 98,962, 116,875, 143,801 and 203,460). `K` independent candidates at that rate all fail with probability `exp(−K·rate)`, which is below `2⁻⁶⁴` when `K` is at least 6,613, 8,574, 10,126, 12,459 and 17,628. The cap is 65,536, at least 3.7 times that, and **it is kept**: under the pooled rate it is exhausted with probability `2⁻⁶³⁴`, `2⁻⁴⁸⁹`, `2⁻⁴¹⁴`, `2⁻³³⁷` and `2⁻²³⁸`. The pooled rate is taken as each class's: the candidates of one call are 149, 193, 228, 281 and 397 in the mean and 832, 1,263, 1,702, 1,831 and 2,670 at the most, which is what a geometric count of that mean gives as the largest of 512 (about 6.8 times the mean). The reference's box of 64 (R2) is kept with it. At `p324` and `p664` these figures are the only evidence: the reference does not build there.

**A class admission refuses is refused before a draw (R16; the mass is Measured at a small prime and extrapolated at a set).** Such a class has `F22 > 256·√p`, which is a least norm `n = F00` below `√p/1024` to within one part in `2¹⁹`, since `F00·F22` is between `p/4` and `p/4 + F00²/2`. Every one of its candidates would be refused by admission, so no cap serves it: step 0 of 3.5.2 tests `F22² ≤ 2¹⁶·p` and returns `RefusedClass` with nothing drawn. The mass the sampler of 3.4 puts on such classes is not below `2⁻⁶⁴`. The least norm of the class of each of the 512 keys a set fits `P(n < X) ≈ c·X²/p` with `c` between 2.9 and 3.5 wherever 87 keys or more lie below `X`; at `X = √p/1024` that is about `3.3·2⁻²⁰`, one call of key generation in about 320,000, at every set. At a set that is an extrapolation five to seven bits below the least `n` observed, and 2,560 keys with no refusal cannot see it. Where the tail can be counted it is as the law says: at a prime of 61 bits, of 4,000,000 ideals drawn by the sampler's rule, 11 are in a class the guard refuses, against 12.5 by the law with `c = 3.28`, and `c` is between 3.27 and 3.48 at each of the nine powers of two from `√p/2` to `√p/512` (`scripts/class_tail.py`, **Ran**). Key generation answers `RefusedClass` by drawing another ideal of norm `D`, under a cap Stage 5's section sets (R16; ledger O45).

**The cap `nonresidue` (Derived, a density and not a bound).** F2 searches only when `ℓ ≡ 1` modulo 8, where 2 is a residue, and the least non-residue is then an odd prime. The primes `ℓ ≡ 1` modulo 8 modulo which every one of a given set of `k` odd primes is a residue have density `2⁻ᵏ` among the primes that are 1 modulo 8: they are the primes that split completely in the field those square roots generate. There are 171 odd primes up to 1,024, so the density of moduli that exhaust the cap is `2⁻¹⁷¹`. A cap of 64 would have covered 17 odd primes and density `2⁻¹⁷`: about one call in 131,000 would have failed, and F10 makes many such calls. The cost of the larger cap is Jacobi symbols, at most 1,023 of them. The moduli F2 is given are not drawn from all primes, so this is a density and not a probability of failure, and no bound for the least non-residue is proved at these sizes (O-3.5). `Exhausted(nonresidue)` is an error wherever it arises: F4 returns it and does not turn it into `None`, and F10 returns it and does not count it as a refused pass.

R2's four bounds: 20,000 and 17 are used as they stand (3.6); 64 is the box of F8 (3.5); the 32 primality rounds have no native counterpart, F3 being the deterministic test (3.3). Parts 3c and 3d report in 3.10: 64 is kept by 3c, and 20,000 and 17 by 3d, each on measurements that are the only evidence at `p324` and `p664`. The labels at all five sets are R22's. On 20,000, 17 and the cap `passes`: kept; measured workable (2027-01-01, 3.10); the probability that a call exhausts is not established (O-3.10, ledger O29). On 64: kept; measured workable at all five sets (2026-12-25, part 3c); exhaustion estimated under this section's assumption, that the pooled rate is each class's, and not proved. On the 32 rounds: not used by the native signer.

### 3.3 Number theory on public integers (part 3b)

**F1. A uniform integer in `[0, m)`.** Input: `m ≥ 1`, public. Draw `⌈b(m − 1)/8⌉` bytes, little endian, clear the bits above `b(m − 1)`, and accept if the value is below `m`. For `m = 1` nothing is drawn. Postcondition: the value is in `[0, m)`; over a uniform source it is exactly uniform (**Derived**: rejection from a uniform superset). A signed interval `[−c, c]` is `[0, 2c + 1)` less `c`. *Difference from the reference:* `ibz_rand_interval` masks limbs and its byte order follows the machine word; `ibz_rand_interval_bits(m)` returns a value of `[−2^m, 2^m]` **less `m`**, so its interval is `[−2^m − m, 2^m − m]` (**Read**, `intbig.c`, the `mpz_sub_ui` after the draw). Ours is the symmetric interval. No byte replay of a reference stream is claimed for any function that draws (3.8).

**F2. A square root modulo an odd prime `ℓ`.** Input: `a` and `ℓ`, public type. Output: `Some(r)` with `r² ≡ a` and `r` in `[0, ℓ)`, or `None` when `a` is a non-residue. For `a ≡ 0` the output is `Some(0)`. Method, by the residue of `ℓ`: 3 modulo 4, `a^((ℓ+1)/4)`; 5 modulo 8, the two-case form of 2.1.4; 1 modulo 8, Tonelli–Shanks with the least non-residue from 2, capped (`nonresidue`, 3.2). The Jacobi symbol decides `None` before any power is taken. The result is multiplied back and compared: a mismatch is `Invariant`. A composite `ℓ` is not assumed away, and gives one of: `Invariant` (the operand or a candidate shares a factor with it, an order in Tonelli–Shanks does not fall, or the result does not square to `a`); `Exhausted(nonresidue)` (no candidate is a non-residue, as modulo the square of a prime above 1,024); `None`; or a true root. It never gives a wrong root. A modulus that is even, below 3 or longer than half the width is the integer layer's modulus error, for every operand, zero included. Which of the two roots is returned is the reference's (2.1.4, "not in this crate"), so that exported values compare. **Ran (part 3b):** on every prime modulus of the oracle's file at the reference's three sets, and on the one- and two-limb moduli, `ibz_sqrt_mod_p` returns the same root or the same refusal: 5,452 comparisons, and 104 residues of zero where the conventions differ as stated next (`scripts/check_number_conventions.sh`). *Differences:* the reference reports **no root** for `a ≡ 0` (**Read**: it writes 0 and then fails the Legendre test), and its sampler draws again; ours returns the root 0 and each caller says what it does with it. The reference asserts primality in debug builds only; ours never assumes it.

**F3. A probable-prime test.** The Baillie–PSW test of `prism-prime`, the verifier's, at a width that crate already has (64, 128, 1,024 or 1,344 bits; a set's own is 1,024 or 1,344). It is deterministic, takes no randomness and has no rounds parameter, so item 20 (32 rounds) has no native counterpart. Every integer Stage 3 tests is below `2^(2e−5)`: a candidate secret norm is below `2^B` and a cofactor of the norm equation is below `2^(e+2)` (3.7). **O-3.1, answered in part 3b (Read):** the crate's interface as it stood could not take these operands. Its two public functions build and test a challenge degree `2^(2e−1) − s²` from a scalar; the test of a given integer, `is_baillie_psw`, was private to the crate (it had been public, and was made private when it had no user outside). Part 3b makes that one function public again and calls it (**ruled 2026-12-24, R11**): no second implementation, and ledger O34 closes with "one test". This adds one function to `prism-prime`'s public surface, which the verifier re-exports. F3 converts the operand to little-endian bytes; an operand longer than the width is the integer layer's overflow error, never a verdict, because the test itself answers "not prime" for bytes that do not fit. A negative operand, zero and one are not prime. *The reference* calls GMP's `mpz_probab_prime_p` with 32 repetitions (**Read**), which is itself a Baillie–PSW test followed by Miller–Rabin rounds on bases it derives without the caller's stream. So neither test draws from the injected source, and a difference in verdicts needs a Baillie–PSW pseudoprime, of which none is known.

**F4. Cornacchia for a prime.** Input: a prime `c`. Output: `Some((x, y))` with `x² + y² = c`, `x ≥ y ≥ 0`, or `None`. `c = 2` gives `(1, 1)`. `c ≡ 3` modulo 4 gives `None`. Otherwise take `r = √(−1)` modulo `c` by F2 and run Euclid's algorithm on `(c, r)` until the remainder squared is below `c`; that remainder is `x`, and `y = √(c − x²)` must be exact (`sqrt_exact`), else `None`. The postcondition `x² + y² = c` is checked before returning. *Differences:* the reference solves `x² + n·y² = c` for a general `n`; our order has `i² = −1` and its only caller has `n = 1` (**Read**: item 17 of 1.3, the list is of primes modulo which `−1` is a square), so ours is specialized and says so. The reference's loop divides by a zero remainder when `c ≤ 0` (**Read**: `scripts/c/cornacchia-positive.patch` exists for this); ours refuses `c ≤ 1` as `None` before the loop, and the loop is counted (`euclid`). A composite `c` that passed F3 gives `None` or fails the final check, never a wrong pair. `Exhausted(nonresidue)` from F2 is returned as it is, not as `None` (3.2).

**F5. The extended form.** Input: `M ≥ 1` and the public list of item 17 (2 and the first 100 primes that are 1 modulo 4; its length is item 23). Output: `Some((x, y))` with `x² + y² = M`, or `None`. Divide `M` by each listed prime as often as it divides (`valuation`). The cofactor must be 1 or pass F3 and F4. Then multiply, in `Z[i]`, the cofactor's `x + y·i` by `(1 + i)^a` and by `(x_ℓ + y_ℓ·i)^v` for each listed prime `ℓ` of valuation `v`, with `(x_ℓ, y_ℓ)` from F4. The postcondition is checked. Signs and order of the result are whatever the products give; the caller (3.6) fixes parity. *Differences:* the reference first rejects any `M` sharing a factor with a precomputed product of "bad" primes; ours has no such list, and such an `M` ends as `None` at the cofactor (**Derived**: after the listed primes are removed, a cofactor with a prime factor that is 3 modulo 4 is composite or is that prime, and F3 or F4 refuses it). The reference raises to a power with a fixed loop of 64 squarings; ours uses the valuation's own length. Like the reference, it always multiplies by the same one of the two conjugate factors, so it finds one representation of `M` and not all of them; that choice is part of ledger O4.

**F6. Dimension 2.** (a) *Reduction.* Input: `n ≥ 1` and `x` in `[0, n)`. The lattice is `Λ = {(A, B) : A + x·B ≡ 0 modulo n}`, of determinant `n`, with the basis `(n, 0)`, `(−x, 1)`. Output: a basis `(b₁, b₂)` of `Λ` with `|b₁| ≤ |b₂|` and `2·|⟨b₁, b₂⟩| ≤ |b₁|²` (Lagrange-reduced, Euclidean norm), by the exact step with nearest-integer quotients (`div_round`, 2.1.4), counted (`euclid`). The postconditions are checked: both vectors satisfy the congruence, the determinant is `±n`, and the two inequalities hold. (b) *Closest vector.* Input: the reduced basis and a target `(τ, 0)`. Output: the lattice vector `c₁·b₁ + c₂·b₂` with `(c₁, c₂)` the rounded coordinates of the target in that basis (Babai's rounding), by exact rational arithmetic on integers. Postcondition: the vector is in `Λ`, and the difference from the target has both basis coordinates at most 1/2 in magnitude. It is a close vector, not proved the closest, and nothing needs it to be. *Differences:* none of substance; the reference's reduction loop is uncapped and its second vector is "the shorter of two candidates" without the reduced inequality being checked (**Read**).

**Oracles for part 3b** are in 3.8.

### 3.4 A random left ideal of a given prime norm (F7, part 3c)

**What it returns.** For a prime `ℓ` that is 3 modulo 4, with `ℓ ≠ p`: a *root* `r = (r₀, r₁)` with `r₀, r₁` in `[0, ℓ)` and `r₀² + r₁² + p ≡ 0` modulo `ℓ`. It names the left ideal `I_r` of `O0` of norm `ℓ` whose numerators `(z₁, z₂)` satisfy `z₁ ≡ z₂·(r₀ + r₁·i)` modulo `ℓ` (2.4.1). The root is secret and is born public (3.9). Both moduli on our path are 3 modulo 4 at every set: the first norm `D` of key generation, and the challenge degree `q`, which is 7 modulo 8 (2.1.4, **Derived** there). A modulus that is not 3 modulo 4 is refused as an `Int` error of kind `Modulus`.

**The two consumers, and the form each takes.**

- *Signing* passes `(r₀, r₁)` as it is to `GuardedIdeal::intersection`, whose root is a Gaussian residue modulo `q` and which checks the congruence itself (2.4.1).
- *Key generation* needs the generic normal form of 2.2.2, whose root is the pair `(x, y)` in `[0, 2ℓ)²` with `x` even and `y` odd. It is the lift of `r`: `x = r₀` if `r₀` is even and `r₀ + ℓ` otherwise; `y = r₁` if `r₁` is odd and `r₁ + ℓ` otherwise. Then `x² + y² + p ≡ 0` modulo `4ℓ` (**Derived**: modulo `ℓ` it is the congruence on `r`; modulo 4 it is `0 + 1 + 3`, since `p ≡ 3` modulo 4). The lift is a bijection between the two root sets, and the element `(x + y·i + j)/2` of 2.2.2 has `z₂ = 1` and `z₁ ≡ r`, so both forms name the same ideal.

**The algorithm.** One attempt:

1. Draw `y` as in F1's single draw: `⌈b(ℓ − 1)/8⌉` bytes, masked. Draw one more byte and take its low bit `σ`. Both draws are made in every attempt, whatever follows.
2. If `y ≥ ℓ`, the attempt fails.
3. Let `a = −p − y²` modulo `ℓ`. If `a = 0`: succeed with `(0, y)` when `σ = 0`, and fail when `σ = 1`.
4. Otherwise take `x₀ = √a` by F2. If there is none, the attempt fails. Succeed with `(x₀, y)` when `σ = 0` and `(ℓ − x₀, y)` when `σ = 1`.

Attempts repeat up to the cap `root`. The draws of a call are `k·(⌈b(ℓ − 1)/8⌉ + 1)` bytes for `k` attempts, in that order. The postcondition, the congruence, is checked before returning.

**Distribution (item 7 of the brief). The sampled ideal is exactly uniform over the `ℓ + 1` left ideals of norm `ℓ` (Derived).** Three steps:

1. *Each root is equally likely.* Conditional on `y < ℓ`, `y` is uniform on `[0, ℓ)` and `σ` is an independent fair bit. A root `(x, y)` with `x ≠ 0` is produced by exactly one pair `(y, σ)`. A root `(0, y)` is produced by `(y, 0)` and not by `(y, 1)`: that is why step 3 fails on `σ = 1`, where it could have ignored the bit. So every root has probability `1/(2ℓ)` in an attempt that passed step 2, and the output, conditional on success, is uniform on the roots.
2. *There are `ℓ + 1` roots.* For `ℓ ≡ 3` modulo 4, `Z[i]/ℓ` is the field of `ℓ²` elements and `r ↦ r·r̄` is its norm to the field of `ℓ` elements, which is onto with a kernel of `ℓ + 1` elements. `−p` is not zero modulo `ℓ`.
3. *Roots and ideals correspond one to one.* Different roots give different normal forms, so different ideals. There are `ℓ + 1` left ideals of norm `ℓ` and all are of this shape when `ℓ ≡ 3` modulo 4 (2.2.2, "How many ideals are generic", **Unproved** there, with an exhaustive count at three toy primes).

The distance of **F7's output** from uniform is therefore zero when the source is uniform, which is what the response sampler of the rerandomizable-keys note asks of the sampler itself (`docs/DESIGN_NOTE_ROUND0.md`, its new Stage 3 requirement). **That is not a claim about the response of a signature.** A caller that draws again when F9 or F10 fails, or when the intersection is refused, publishes a response with probability proportional to the probability that the translation of that ideal succeeds. Let a draw be uniform and succeed with probability `p` in `[0, 1]`. The published ideal then has `p/E[p]` times its uniform probability, which is its density against uniform, and its total-variation distance from uniform is `E[(p − E[p])₊]/E[p]`. Since `0 ≤ p ≤ 1`, that distance is at most the probability that a draw is discarded, `1 − E[p]`, with equality when every success probability is 0 or 1. F10's success also depends on the stream, so the probability lies between: two ideals, each drawn with probability 1/2 and succeeding with probabilities 1/4 and 3/4, are discarded with probability 1/2 and published at distance 1/4. Part 3d measures the discard probability for each key, which upper-bounds the distance; the outside review reviews the measurement (R18, R20; 3.10), and it belongs to ledger O4 and to O-3.13. What the claim rests on that is not checked on `dev`: step 3's count of 2.2.2. *Test that closes it at toy size:* at toy primes `p` and each prime `ℓ ≡ 3` modulo 4 below a stated bound, run step 3 and 4 of the algorithm on **every** pair `(y, σ)`, and require that each of the `ℓ + 1` ideals of norm `ℓ`, enumerated independently as sublattices closed under `O0`, is produced exactly once and that the other `ℓ − 1` pairs fail. That is an enumeration, not a statistical test.

**Success per attempt, and the cap (Derived).** Step 2 passes with probability `ℓ/2^b(ℓ−1)`, above 1/2. Given that, `ℓ + 1` of the `2ℓ` pairs succeed. So an attempt succeeds with probability above 1/4, and 256 attempts all fail with probability below `(3/4)²⁵⁶ < 2⁻¹⁰⁶`. Failure depends on the random stream and on public values only (`ℓ`, `p`): it shows nothing of a key.

**Where we differ from the reference, and why.** The reference draws a trace-zero element with three coordinates in `[0, ℓ)`, takes a square root to complete it to an element of norm divisible by `ℓ`, multiplies it on the right by a second random element of norm prime to `ℓ`, and builds the ideal's lattice from the product (**Read**, `normeq.c`). Its two loops are uncapped. Ours samples the root directly, because Stage 2 takes an ideal as a norm and a root and has no constructor from a generator (2.2.8), and because the root form makes the distribution a three-line argument. The reference's distribution is also uniform (**Derived**, and **not relied on**: right multiplication by a uniform invertible element of `O0/ℓ` acts transitively on the `ℓ + 1` ideals), so the two samplers have the same output distribution and different streams. No statement of this section rests on that. The exporter's 64 sampling draws per translation attempt (`scripts/c/export_s5_vectors.c`, **Read**) wrap a call that cannot fail there; our cap is the one above.

**As built (part 3c).** `sample::sample_root` returns the type `Root`, which holds the modulus and the residues, has no `Debug`, `Display` or comparison, and is wiped on drop; `scripts/ci/check_norm_equation_surface.py` holds that for every type of the crate that says it holds a secret, and the type's compile-fail examples hold it from the other side. Its accessors give the residues and the lift, each also in Stage 2's secret type at the coordinate width, through a checked change of limb count. Two points the algorithm above leaves to the implementation: `a` is computed with `y²` reduced modulo `ℓ` before `p` is added, so nothing exceeds the width; and a modulus longer than half the width, which the modular product does not take (2.1.4), is refused as `Modulus` beside the other tests of the modulus, before any draw. **The uniformity claim's count is checked at toy size (O-3.9, Ran):** at `p` in {7, 11, 19, 23, 31} and every prime `ℓ ≡ 3` modulo 4 below 20, the oracle enumerates the left ideals of norm `ℓ` as lattices closed under `O0` with no use of the root form (every sublattice of the index at `ℓ` = 3 and 7, every plane modulo `ℓ` at the others), finds `ℓ + 1`, and names each by the one root whose generic element it contains; the Rust sampler, run on every pair `(y, σ)`, produces exactly those roots, each once, and `ℓ − 1` pairs fail (`prism-norm-equation/tests/sample.rs`). **Both forms name one ideal (Ran, all five sets):** the residues go to `GuardedIdeal::intersection` and the lift to `GenericHnf::from_norm_and_root`, and both generators of the intersection lie in the lattice of the generic form, and not in that of the conjugate root.

### 3.5 Equivalent ideals (F8 and F9, part 3c)

#### 3.5.1 What Stage 2's reducer supplies, site by site

The reference reduces a four-dimensional basis at three sites on our path (**Read**): the ideal of norm `D` in key generation (`quat_lideal_prime_norm_reduced_equivalent`); the input of the norm equation (`quat_lideal_shortest_equivalent`); and the shortest equivalent ideal itself, a second time, before generators are drawn on it (`qlapoti.c`, the call after `quat_lideal_shortest_equivalent`). Stage 2's reducer returns a Gaussian pair `(U, V)` in the terminal state of 2.3, with the form `F` of 2.4.3 on the columns `U, JU, V, JV`.

**Lemma (Derived). The four columns `U, JU, V, JV` of a terminal pair attain the four successive minima of the ideal's lattice under `N4`.** `N4(JX) = N4(X)`. Write a lattice vector as `a·U + b·V` with Gaussian integers `a`, `b`, and `μ = (h₀ + h₁·i)/A`, so that `N4(a·U + b·V) = |a + b·μ|²·A + |b|²·(C − |μ|²·A)`. In the terminal state both components of `μ` are in `[−1/2, 1/2)`, so `|μ|² ≤ 1/2` and `C − |μ|²·A ≥ C/2`. If `b = 0` the vector is a multiple of `U` and has norm at least `A`. If `|b|² = 1`, the vector is a unit times `V + a'·U`, and `|a' + μ| ≥ |μ|` for every Gaussian integer `a'`, so its norm is at least `C`. If `|b|² ≥ 2` its norm is at least `2·C/2 = C`. So no vector outside `Z[i]·U` is shorter than `V`. ∎ **Checked in part 3c (O-3.8, Ran):** `attains_minima` of `scripts/stage3c_oracle.py` enumerates every lattice vector shorter than `V`, in a box of coordinates whose bound comes from the Gram matrix by the Cauchy–Schwarz inequality and not from the lemma, on every left ideal of odd norm below 20 at `p` in {3, 7, 11, 19, 23, 31, 43} (671 ideals): none is shorter than `U`, and none outside `Z[i]·U` is shorter than `V`.

So the pair is at least as good a basis as an LLL-reduced one for both uses below. It is **not the reference's basis**: coefficients drawn on it name different elements than the same coefficients on the reference's. That removes byte replay for F8 and F10 (3.8) and it means R2's box of 64 and 17 generator bits were calibrated on another basis; 3c and 3d measure them on ours (3.10).

| Site | What is needed | Does Stage 2 supply it? |
| --- | --- | --- |
| Signing: the intersection `I_s ∩ I_q` | A terminal pair and its form | Yes: `Basis::from_intersection` in the guarded class, then `reduce` (2.3, 2.4.1). Built |
| Key generation: the ideal of norm `D` | A terminal pair and its form | **Yes (Ran in part 3c, O-3.2; Derived before it, as follows).** The generic class of `Basis::from_intersection` takes the generic pair `(2T, 0, 0, 0)`, `(x, y, 1, 0)` of an odd norm strictly below its public limit. `D` has 513, 769, 769, 1,025 and 1,537 bits against the carried-norm bound of 2.2.4, 649, 838, 971, 1,280 and 1,690, so `D` is inside the generic class's norm range at every set. **Read** (`reduce.rs`, `Limits::new` and the generic arm of the starting form): the norm limit is `2^(B + 2e − 5)`, strict; the starting diagonals are `2T` and `(x² + y² + p)/(2T)`, and their limit is four times the norm limit plus `⌊p/2⌋ + 1`. For `T = D` the second diagonal is below `4D + 1`, since `p < D`, so both pass. `D` is also above the least signing norm, `2^(2e−6)`, at every set, so it lies in the interval the generic schedule's starting ratio was taken over (2.3), and that schedule (280 to 719 steps) is at least the "key generation, norm D" row of the step table (208 to 638). The code has no class of its own for that row, and needs none for correctness. The test of 3c (`prism-norm-equation/tests/norm_d.rs`) accepts 48 sampled roots at each of the five sets and ends terminal on each, so no class is added |
| The shortest equivalent ideal, reduced again | A reduced basis of `J` on which to draw generators | **No second reduction is needed (Derived, 3.5.3).** This matters because the reducer accepts odd norms only (`reduce.rs`, the norm predicate, **Read**) and `J`'s norm is even about two times in five on the rows of 2.4.2 (**Measured** there) and one time in two on a key's signing intersections (**Measured** in part 3c: 0.494 to 0.504 of 4,096 a set) |
| The secret ideal after F8 | A terminal pair of the ideal of norm `N'`, for admission | Yes: `Basis::secret_candidate`, which reduces the generic pair for the "secret ideal" row's count and returns the pair only with the admitted ideal (2.2.3) |

#### 3.5.2 The equivalent ideal of small prime norm (F8)

**Contract.** Input: the terminal pair `(U, V)` and form of a left ideal `I` of odd prime norm `T` (in key generation `T = D`), declassified through a counted exit (3.9, X1); the random source. Output: an admitted ideal (`GuardedIdeal`) of norm `N'` with its terminal pair, and the element `β` that links them. Postconditions, each checkable with no oracle:

- P-a. `β = (a·U + b·V)/2` for Gaussian integers `a`, `b` with all four integer components in `[−64, 64]`, so `β` is in `I`.
- P-b. `nrd(β) = T·N'`, and `N'` passes F3.
- P-c. The output passed `GuardedIdeal::admit`: it is a left ideal of `O0` of norm `N'`, `N'` is odd and below `2^B`, and its pair is inside the guard (2.2.3).
- P-d. The output is `I·β̄/T`: its root is the one the identities of 2.4.2 give for the pair `(a·U + b·V, W)`, below. A test recomputes the normal form of `I·β̄/T` in unbounded integers and compares.

**The algorithm.** Before anything else, test the input, as F9 tests the same input (3.5.3): compute the form again from the pair, `F00 = N4(U)/(4T)`, `F22 = N4(V)/(4T)` and `F20 + F21·i` the Hermitian quotient, with the determinant's quotient a unit, and hold it equal to the form given; and test the terminal state, `F00 ≤ F22` with `F20` and `F21` in `[−F00, F00)`. Each failure is an `Invariant` with a name of F8's own, and no byte is drawn. F9's bound `n² ≤ ⌊p/2⌋` is not taken here. Step 0 reads `F22` as the class's, which it is only for a terminal pair with its own form: without this test a pair that is not reduced, or a form that is not the pair's, would be refused or taken on a number that is not the class's, as a normal outcome.

Then, still before any draw:

0. Test the class (R16): `F22² ≤ 2¹⁶·p`, with `F22` the second diagonal of the input's form. This is A11 on every candidate ("The guard and the class", below), and the 16 is twice the guard's 8 bits, read from Stage 2's constant. If it fails, return `RefusedClass`: no byte is drawn, and the caller draws another ideal.

Then one candidate:

1. Draw four coefficients in `[−64, 64]` by F1, in the order `(Re a, Im a, Re b, Im b)`: they are the coordinates on the columns `U, JU, V, JV`.
2. `N' = cᵀ·F·c`, the form of 2.4.3 evaluated on them, which is `nrd(β)/T`. Refuse the candidate if `N'` is even, if `N' ≥ 2^B` (Q4), or if `N'` fails F3.
3. Refuse it if `gcd(a, b)` in `Z[i]` is not a unit. Otherwise complete `(a, b)` to a matrix of determinant 1: Gaussian integers `(c, d)` with `a·d − b·c = 1`, by Euclid's algorithm in `Z[i]` on operands of at most 8 bits. Let `Û = a·U + b·V` and `W = c·U + d·V`. `(Û, W)` is a Gaussian pair of `I`.
4. Apply the statement of 2.4.2 to `(Û, W)`: `A' = N4(Û)/(2T) = 2N'`, `g = (D(W, Û) + D(W, JÛ)·i)/(2T)`, `ε = det(Û, W)/(2T)`, each division exact and checked (`Invariant` otherwise), `ε` a unit. The root is `conj(ε)·g` reduced into `[0, 2N')²`. (**Derived**: the proof of 2.4.2 uses that `(U, V)` is a pair of the ideal and nothing about its being reduced. **Checked in part 3c** for a general pair: 16 changes of unit determinant, among them coefficients at the edge of this box, applied to the terminal pair of each of 671 toy ideals, 10,736 pairs; on each the image computed as a product of lattices is the lattice of the stated pair, and where its norm is odd, 5,677 of them, the root `conj(ε)·g` names it in the generic form.)
5. Offer the norm `N'` and that root to `Basis::secret_candidate`. A refusal there is an `Invariant` with its own name, and the call ends: step 0 tested the guard, and steps 2 to 4 are the rest of what admission asks of a true ideal.

Candidates repeat up to the cap `box`. Draws: four calls of F1 with bound 129 for each candidate, so four bytes when none is rejected.

*Step 3's refusal loses nothing* (**Derived**): if `g₀ = gcd(a, b)` is not a unit then `β = g₀·β₀` and `N' = |g₀|²·nrd(β₀)/T` with `|g₀|² ≥ 2`, which is prime only if `nrd(β₀) = T`, that is only if `I` is principal.

**Where we differ from the reference, and why.** The reference draws the same box on its LLL basis, tests primality, and multiplies the ideal's lattice by `β̄/T` to a new lattice basis (**Read**). Ours works on Stage 2's pair and produces a norm and a root, because that is the form admission takes; it adds the tests of Q4 and of admission, which the reference does not have (2.1.2, "what it does to replay"); and its exhaustion is an error where the reference asserts. The reference's comment says the search "should always be called on an ideal of norm `2^x·N`"; ours is called on a prime norm only, and says so in its contract.

**The guard and the class (Derived; Checked at toy size).** Right multiplication by `β̄/T` multiplies `N4` by `N'/T` and commutes with the Gaussian integers, so it carries the terminal pair of `I` to a pair of the output that attains its successive minima (the lemma of 3.5.1), and the reduced form of the output has the diagonal of the input's: `F00` and `F22` belong to the class. Admission's guard A11 on the output is `N4(V)² ≤ p·(1024·N')²` with `N4(V) = 4·N'·F22`, that is `F22 ≤ 256·√p`: it does not depend on the candidate. So admission refuses every candidate of a class or none, which is why the test is made once, on the class, before the first draw (step 0). **Checked** by `check_candidates` of the oracle: the reduced form of each of 2,028 offered toy candidates has the input's `F00` and `F22`.

**As built (part 3c).** `equivalent::small_prime_equivalent` takes the prime, the norm `T`, what the reducer returned and the bounds of the set, and a source. The twelve integers of the pair and form leave Stage 2's type through one exit (X1 of 3.9; row 8 of 2.1.3) and are widened to `G`; a marked value or a norm that is not positive is `Invariant`. The input pair and form go through the two functions F9's test of its input is made of, the form computed again and the terminal state, with six invariant names of F8's own and without F9's bound. The statement of 2.4.2 is applied to the pair `(Û, W)` of each candidate by the function F9 uses, with invariant names of F8's own, and not through the terminal test: that pair is not reduced. Each candidate checks `N4(Û) = 4·T·N'` against the form's value, each division, and the unit. The completion is Euclid's algorithm in `Z[i]` with the nearest quotient, halves up; its entries have modulus at most 128 (3.7). The output type `Equivalent` holds the admitted ideal, its reduced pair and form, `N'`, the coefficients, `2β`, the candidates drawn and the four refusals by kind; it has no `Debug`, `Display` or comparison and its integers are wiped on drop, as the tally of a call that fails is. The test of the class reads `GUARD_BITS` of `prism_ideal::geometry`, where admission reads it. A refused class is `RefusedClass`, exhaustion is `Exhausted(box)`, and neither is retried here. **Ran:** at every set, F8 on the ideal of norm `D` of 8 sampled roots and on one ideal of a class just inside the guard gives the oracle's coefficients, `N'`, root, `2β`, pair, form and counts, and uses the recorded stream to its last byte; the oracle recomputes P-b and P-d on each as a product of lattices in unbounded integers. An ideal of a class just outside the guard is refused as `RefusedClass` from a source that holds bytes, and none is taken; the oracle walks 2,048 candidates of each such ideal and admission refuses every one that is offered. The test takes the largest `F22` within its bound and refuses the next at each set, and takes equality at two squares given in the prime's place (no prime gives equality). The test of the input: at toy size each identity and each comparison of the terminal state is refused alone by its name, the form entry by entry; at every set that refused ideal's pair with `V` moved by `U`, a true pair with its true form whose second diagonal is outside the guard, is refused as not terminal and not as the class, and its terminal pair with a second diagonal that is not its own and passes the guard is refused as the form, each with no byte taken. The invariant of step 5 is reached by name at every set by an input every test takes: the terminal pair and form of an ideal of norm `D` for another prime, the largest below the set's that is 3 modulo 4, given with that prime, where admission holds the set's; the call ends at the first candidate offered, with the oracle's count of bytes. The completion agrees with a search of every pair in a box of radius 4 (6,561 pairs). The four refusals of a candidate, and each invariant, are reached by a test.

**What is not settled here.** The distribution of the key over ideal classes is that of the sampler of 3.4 followed by the class map, and is uniform on ideals of norm `D` but for the classes admission refuses (3.2); which representative of the class F8 returns is part of ledger O4. A refused class is answered by key generation drawing another ideal (R16), and the cap on those draws is Stage 5's (ledger O45).

#### 3.5.3 The shortest equivalent ideal (F9)

The contract is 2.4.2, unchanged: from a terminal pair `(U, V)` of an ideal `I` of norm `T`, the ideal `J = I·conj(s)/T` with `s = U/2`, of norm `n = N4(U)/(4T)`, with the pair `(2n, 0, 0, 0)` and `(g, ε)` and no normal form. F9 builds it, with every exact division checked (`Invariant`), and brings its research checkers to `dev` (D19 of 2.5). Its input is declassified through a counted exit (3.9, X2).

**Lemma (Derived). The pair `(2n, 0, 0, 0)`, `(g, ε)` is terminal.** Right multiplication by `conj(s)/T` multiplies every reduced norm by the constant `nrd(s)/T²` and commutes with left multiplication by a Gaussian integer. So it carries the Hermitian form of `(U, V)` to a positive multiple of itself, and the terminal inequalities, which are homogeneous, hold for the image pair exactly when they hold for `(U, V)`. ∎ **Checked in part 3c (O-3.8, Ran):** on the same 671 toy ideals the image pair passes the terminal test of 2.3 and is a fixed point of the exact step, and it attains the successive minima of `J` by the same enumeration.

So the columns `(2n, 0, 0, 0)`, `(0, 2n, 0, 0)`, `(g, ε)`, `J·(g, ε)` attain the successive minima of `J` (the lemma of 3.5.1), and F10 draws its generators on them. `n ≤ ⌊√(p/2)⌋` (**Derived**: in the terminal state `A² ≤ A·C = 4pT² + |h|² ≤ 4pT² + A²/2`, so `A ≤ 2·√(2p)·T` and `n = A/(4T)`). `n` is the least norm in the ideal's class, so it does not depend on the basis: it is the one value of F9 that compares with the reference's `small` at the three reference sets (3.8). `n` can be even, and every consumer below accepts that.

**As built (part 3c).** `equivalent::shortest_equivalent` takes the prime, the norm `T` and what the reducer returned, in Stage 2's secret type. The thirteen integers leave it through one exit (X2 of 3.9; row 7 of 2.1.3) and are widened to `G`. A marked value is `Invariant`, with no retry. Beyond the divisions of 2.4.2 it holds the form to the pair, entry by entry (`F00 = n`, `F22 = N4(V)/(4T)`, `F20 + F21·i = g`, by 2.4.3), tests `n² ≤ ⌊p/2⌋` on every output, and tests the terminal state of 2.3 on the form (`n ≤ F22`, and `F20` and `F21` in `[−n, n)`); each failure is an `Invariant` with its own name. The bound is not an independent condition: once the determinant is a unit times `2T`, a terminal pair satisfies it by the derivation above. It is kept as a cross-check, and is tested before the terminal state so that its refusal is still reached by a test. The terminal test makes the lemma above a postcondition of every call that returns: `J`'s pair is terminal exactly when the input pair is, since right multiplication scales the form by a constant. Nothing in the input's type says the reducer made it, and before the review of pull request 85 F9 returned for pairs of an ideal that are not terminal. The test sits in F9 and not in the statement of 2.4.2, which F8 applies to a pair that is not reduced. None of this proves the pair spans an ideal, which is Stage 2's construction (the oracle's controls count pairs that pass the divisions and span no ideal). The output type `Shortest` holds a secret and has no `Debug`, `Display` or comparison. **Ran:** at every set, on 8 ideals of norm `D` and 8 of a norm `N'·q` of a signing intersection's size, F9 on the reducer's output gives the oracle's `n`, `g` and `ε`; and at the three sets the reference builds for, `quat_lideal_shortest_equivalent` of the same ideal has norm `n` on 16 of 16 (`scripts/check_shortest_conventions.sh`, in the `c-vectors` job).

### 3.6 The norm equation (F10, part 3d)

**Contract.** Input: the terminal pair of a left ideal `I` of norm `T` (X2 of 3.9), with the field prime and the norm, taken as F9 takes them (R17); the exponent `t`, a public argument with `4 ≤ t ≤ e`, `e` the set's exponent; the random source. A `t` outside `[4, e]` is refused before any draw with the integer layer's `Count` error: `t` is the count of bits of `2^t`, a caller's argument as F7's modulus is, and F7 refuses a modulus outside its range with the layer's `Modulus` error. It is not an `Invariant`, which names a failed identity. Output: integers `d₁`, `d₂`, a bit `b`, and elements `β₁`, `β₂`, `θ` as numerators. Postconditions, each an integer identity a test checks with no oracle:

- E1. `β₁` and `β₂` are in `I` (the membership test of 2.2.3 on the pair).
- E2. `nrd(β₁) = T·d₁` and `nrd(β₂) = T·d₂`, with `d₁, d₂ ≥ 1`.
- E3. `d₁ + d₂ = 2^(t − b)`.
- E4. `d₁` is odd. With E3, `d₂` is odd and `gcd(d₁, d₂) = 1`.
- E5. `θ = β₂·conj(β₁)/T`, the division exact; `θ` is in `O0` and `nrd(θ) = d₁·d₂`.
- E6. `θ` is not in `Z + Z·i + Z·j + Z·k`: one of its coordinates is a half-integer.

From E1 and E2, `I₁ = I·conj(β₁)/T` and `I₂ = I·conj(β₂)/T` are left ideals equivalent to `I`, of norms `d₁` and `d₂` (**Derived**: the standard fact used at 2.4.2). `θ` is in `I₁` and `conj(θ)` is in `I₂`.

**The relation Stage 4 will use (Derived; Stage 4's section confirms or replaces it, O-3.6).** Let `φ₁`, `φ₂` be the isogenies from `E0` of kernels `E0[I₁]`, `E0[I₂]`. Since `θ` is in `I₁`, `conj(θ)` is in `I₂`, and the degrees are coprime, `θ = φ̂₂∘ι∘φ₁` for an isomorphism `ι` of the codomains. So `{(d₁·P, θ(P)) : P in E0[2^(t−b)]}` is the kernel of an isogeny from `E0 × E0` of degree `2^(t−b)` in each factor, by Kani's lemma, with `φ₁` as a component. The reference evaluates `conj(θ)/d₁` modulo `2^e` on the starting basis (**Read**, `dim2id2iso.c`), which is why `d₁` must be odd. E6 says the first step of that chain is not the trivial one: on `E0[2]` an element of `O0` acts as an automorphism of `E0` exactly when it is 1 or `i` modulo `2·O0`, the elements of odd norm in `Z + Z·i + Z·j + Z·k` are exactly those two classes, and a kernel whose 2-torsion is the graph of an automorphism has a product of curves as its first quotient, which a chain of gluing steps cannot take.

**The exponent.** The decision recorded under O29 stands: the native signer uses `t = e`, and the reference's `t = e − 2` is kept for test-only comparison. In this stage `t` is an argument. 3d exercises `t = e` and `t = e − 2` at all five sets, and small `t` at toy primes.

**The algorithm, in our words.** Let `J`, `n`, `s` be as in 3.5.3. Work in `J`; at the end `β_k = γ_k·s/n`, an exact division, and `β₂·conj(β₁)/T = γ₂·conj(γ₁)/n`.

*The equation.* For an element `α` of `J` with numerators `(w₀, w₁, w₂, w₃)` and integers `a₁, b₁, a₂, b₂`, put `γ_k = α + n·(a_k + b_k·i)`. Both are in `J`. Expanding the norm,

    nrd(γ_k)/n = nrd(α)/n + w₀·a_k + w₁·b_k + n·(a_k² + b_k²).

With `A = a₁ + a₂`, `B = b₁ + b₂`, `u = a₁ − a₂`, `v = b₁ − b₂` and `m = 2^t − 2·nrd(α)/n`, the requirement `nrd(γ₁)/n + nrd(γ₂)/n = 2^t` becomes two conditions:

    w₀·A + w₁·B ≡ m  (modulo n),        u² + v² = M,   M = 2·(m − w₀·A − w₁·B)/n − A² − B²,

with `u ≡ A` and `v ≡ B` modulo 2. So: choose `(A, B)` small in a coset of a lattice of dimension 2, and write `M` as a sum of two squares.

*One pass.* The state is a generator `α₀`, with numerators `(x₀, x₁, x₂, x₃)`, and a multiplier `λ ≥ 1`. `α = λ·α₀`, so `w = λ·x`. When `n = 1` every congruence below is empty: `x = τ = 0` and `Λ = Z²`.

1. **A generator.** Draw Gaussian integers `a`, `b` with all four components uniform in `[−2¹⁷, 2¹⁷]` by F1 (bound `2¹⁸ + 1`), in the order `(Re a, Im a, Re b, Im b)`; `α₀` has numerators `a·(2n, 0, 0, 0) + b·(g, ε)`, and `λ` is set to 1. Refuse it, and count the pass, unless `gcd(x₀, n) = 1`.
2. **The target (R19).** First drop the generator when `p·λ²·|b|² ≥ 2·n·2^t`: every `γ_k` has the `z₂` of `α`, which is `λ·b·ε`, so `d₁ + d₂ ≥ p·λ²·|b|²/(2n)` whatever `(A, B)` is, and the left side only grows with `λ` (**Derived**). On a drop, increment the step-2 drop count and leave this pass. Only on a kept pass form `m = 2^t − 2·λ²·nrd(α₀)/n`, with exact division. Count that pass if `m ≤ 0`. Either way the pass is spent once. A negative `m` alone does not refuse the pass: the shift by `n·(a_k + b_k·i)` can shorten `z₁`, and step 5's test `M > 0` decides.
3. **The lattice.** `Λ = {(A, B) : A + x·B ≡ 0 modulo n}` with `x = x₁·x₀⁻¹` modulo `n`. It does not depend on `λ`, so it is reduced once for a generator (F6a).
4. **The coset.** `τ = m·(λ·x₀)⁻¹` modulo `n`, the residue in `[0, n)`. `(A, B) = (τ, 0) − w`, with `w` the lattice vector F6b returns for the target `(τ, 0)`. The residue is taken before F6b rounds: any representative of `τ` gives a point of the same coset, but F6b rounds a tie toward zero, so at a tie the representative decides `w` and with it the candidate. The oracle's toy line `rounding_tie` is a call where the unreduced product gives another outcome.
5. **The sum of two squares.** Compute `M` from the equation above, with `w = λ·x`, the division by `n` exact. Refuse the pass unless `M > 0` and `M` has the residue modulo 4 that the parities of `A` and `B` require: 0 when both are even, 2 when both are odd, 1 otherwise. Solve `u² + v² = M` by F5; `None` refuses the pass. Exchange `u` and `v` if needed so that `u ≡ A`.
6. **The candidate.** `a₁ = (A + u)/2`, `a₂ = (A − u)/2`, `b₁ = (B + v)/2`, `b₂ = (B − v)/2`, each exact; `γ₁`, `γ₂` as above; `d_k = nrd(γ_k)/n`; `θ = γ₂·conj(γ₁)/n`.
7. **The condition on `θ`.** If `d₁` is even, drop the generator. If `θ` has a half-integer coordinate, accept with `b = 0`. Otherwise `θ` is 1 or `i` modulo `2·O0`; in the second case replace `γ₂` by `i·γ₂`. Then put `γ₁' = (γ₁ − γ₂)/2`, `γ₂' = (γ₁ + γ₂)/2`, both in `J` (below), with `d₁' + d₂' = 2^(t−1)`. If `d₁'` is odd accept `(γ₁', γ₂')` with `b = 1`; otherwise drop the generator.
8. **The next pass.** A generator is kept for the next multiplier only if `gcd(x₀, x₁) = 1` and the longer vector of the reduced basis of step 3 has squared length below `⌊√p⌋`; then `λ` becomes the next integer with `gcd(λ, n) = 1`, each skipped value counting as a pass. After 20,000 passes on one generator, or when it is dropped or not kept, a new generator is drawn. The call ends with `Exhausted` at the cap `passes`.

**Passes.** A pass is one multiplier `λ` of a generator, tried or skipped. Drawing a generator is not a pass of its own: the draw and its first multiplier are one pass, the one whose step 1 refuses or keeps the generator, and a generator step 1 refuses has spent that pass. So a generator has at most 20,000 passes and its multipliers are `1 ≤ λ ≤ 20,000` (the bound 3.7 uses), and a call has at most 400,000 passes and at most 400,000 generators. No generator is drawn once the cap is reached.

Before returning, E1 to E6 are evaluated on the output, and a failure is `Invariant`.

**Step 2's drop at the five sets (Derived, with the law of 3.2 extrapolated).** At `t = e` the drop needs `n < p·λ²·|b|²/2^(e+1)`, below `f·λ²·2³⁴`. With `|b|² ≤ 2³⁵` and `λ ≤ 20,000` that is an `n` of at most 65, 65, 69, 68 and 67 bits in set order, and at `λ = 1` at most 37, 36, 41, 39 and 39 bits (two bits more at `t = e − 2`). The least norm of a class drawn by key generation or by a signature's intersection is below `X` with probability about `3.5·X²/p` (3.2, "A class admission refuses"), so the drop is reached on such an input with probability below `2⁻¹¹⁴` at `p248` and smaller at the other sets: it is not seen at real size on what F8 or the intersection gives. It is reached on a chosen input: the order itself, `T = 1` and `n = 1`, drops every generator whose `b` is not zero at its first multiplier, at every set and every `t`, since `p > 2^(e+1)`. That input is principal, which a drawn class is with probability about `14/p`. The oracle's file has the order at each set at `t = e`, run to a cap of 4,096 passes given through the crate's internal entry: every generator is dropped and the call ends at that cap. The cap of 400,000 is not run at a set, because that run takes tens of seconds a set in a test build and every mutant of the mutation job would pay it; its loop is the one the toy lines run to smaller caps. The other branches of steps 1 to 8 are at toy primes there.

**Step 2's drop at equality (Derived).** Step 2 drops at `p·λ²·|b|² ≥ 2·n·2^t`. Equality there needs `p` to divide `n·2^(t+1)`, so to divide `n`, since `p` is an odd prime. F9 returns `1 ≤ n ≤ ⌊√(p/2)⌋` (3.5.3), below `p`, and F10 holds its input to F9's tests before the search. So on every input F10 accepts the drop is the strict inequality: `>` in place of `≥` is the same function, and no call of F10 tells the two apart. The oracle's unit check of step 2 (`check_kept_target`) reaches the equality on the local decision alone, with `n = p`, which no call of F10 has.

**Step 5's refusal of `M ≤ 0`, and the cofactor (the identity is Derived; its reading is to first order; the shares are Measured, 3.10).** Put `γ̄ = (γ₁ + γ₂)/2 = α + n·(A + B·i)/2`. Since `γ₁ − γ₂ = n·(u + v·i)`, the parallelogram identity is `2^t = 2·nrd(γ̄)/n + n·M/2`. So `M > 0` exactly when `nrd(γ̄) < n·2^(t−1)`: step 5 refuses a pass whose midpoint is too long, whatever `u` and `v` would have been. *To first order* `nrd(γ̄)` is `n²·(A² + B²)/4`. `(A, B)` is the representative step 4 takes of a coset of `Λ`, whose determinant is `n`, so `A² + B²` is of the size of `n`; and when `n` is near `√p`, as 3.2's law makes it for all but a few classes, what `α` adds to the midpoint is shorter than `n·(A + B·i)/2` by a factor of about `2²⁸` at the least, which is `p248` at a generator's last multiplier (`α` is at most about `2¹⁸·λ·n` long in its first two coordinates, against `n·√n`; its `z₂` is step 2's bound, smaller again). Then `M > 0` reads `(A² + B²)/n < 2^(t+1)/n²`, and since `p + 1 = f·2^e` the right side is `(2/(f·2^(e−t)))·(p + 1)/n²`. The left side is the squared length of a coset's short representative in a lattice scaled to determinant 1. `p/n²` is at least 2, and its law is the same at every set (3.2: the least norm of a class is below `X` with probability about `c·X²/p`). So to first order the share of passes that step 5 refuses for `M ≤ 0` depends on the set and the exponent through `f·2^(e−t)` alone, and grows with it. **Measured**, at the ten pairs of a set and an exponent, as the share of the passes that reach step 5, in the order of `f·2^(e−t)` = 3, 5, 12, 17, 20, 27, 65, 68, 108, 260: 0.0006, 0.0012, 0.0039, 0.0160, 0.0400, 0.0982, 0.4545, 0.4670, 0.6435, 0.8453. The share grows along all ten. No two of them have the same `f·2^(e−t)`; the nearest, 65 at `p376` and 68 at `p664`, have 0.4545 and 0.4670. So "alone" is held to that one near pair and is not shown. The passes of a call follow the share: in all ten, the mean number of passes a call, times the share not refused this way, is between `2.44·e` and `2.67·e`. So at `t = e` a set's cofactor sets what F10 costs: `p376`, with `f = 65`, spends as many passes a call as `p664`. At `t = e − 2`, where the reference runs, the cofactor counts four times, and at `p376` step 5 refuses 85 in 100 of the passes that reach it. The reference has no such refusal: it prints a debug line and calls Cornacchia on the value (the table below).

**The order at a set, and `n = 1` (Derived; each figure computed by `check_order` of `scripts/stage3d_oracle.py`).** F10 returns no witness on the order at a set, at any `t`: it exhausts. With `n = 1` both `γ_k` have the `z₂` of `α`, which is `λ·b·ε`. A generator with `b ≠ 0` is dropped by step 2, as above. One with `b = 0` gives two Gaussian integers, whose odd norms are 1 modulo 4, so `d₁ + d₂` is 2 modulo 4 and never `2^t`. That is a statement about the search and not about the class. An element of `O0` that is not a Gaussian integer has norm at least `(p + 1)/4`. At `p248`, `p376`, `p500` and `p664` that is above `2^e`, so the order has no witness of E1 to E6 at all. At `p324`, where `f = 3`, it is below `2^e`, and at `t = e` the order has a witness in which `γ₁` is a Gaussian integer of norm 325 and `γ₂` is not one. The two do not share a `z₂`, so the witness is outside the family `γ_k = α + n·(a_k + b_k·i)` the search runs over; the oracle builds it and puts it through E1 to E6. So `Exhausted` does not say that the class has no solution. A drawn class is principal with probability about `14/p` (3.2's law at `X = 2`), below `2⁻²⁴⁶` at every set: `n = 1` is not seen at real size on what F8 or the intersection gives. The congruences of steps 3 and 4, which are empty when `n = 1`, are run with `n = 1` at each set's width by the oracle's `gaussian` lines, eight generators with `b = 0` a set, and to an accepted witness at a toy prime by its line `n1_accept`.

**Step 7, derived (Derived; the enumeration of its residue classes is committed, in `scripts/stage3d_oracle.py`, which CI runs, and as a test of the crate).** Suppose `d₁` is odd and `θ = c₀ + c₁·i + c₂·j + c₃·k` has integer coordinates. Then `nrd(θ) = d₁·(2^t − d₁) ≡ 7` modulo 8, and `θ` is 1 or `i` modulo `2·O0`, the only classes of odd norm among the four classes of `Z + Z·i + Z·j + Z·k` modulo `2·O0`. Take the case 1 (the other reduces to it: `i·θ ≡ 1`). From `θ ≡ 1` and `d₁` odd, `d₁·(γ₂ − γ₁)` is in `2·O0·γ₁`, which is inside `2J`, so `γ₂ − γ₁` is in `2J` and both halves are in `J`. The parallelogram identity gives `d₁' + d₂' = 2^(t−1)`, and `d₁' = 2^(t−2) − c₀/2`. The congruence modulo 8 forces `c₀` even, so `d₁'` is an integer, and it is odd exactly when `c₀ ≡ 2` modulo 4. The new `θ' = (d₁ − d₂)/4 + (θ − conj θ)/4` has a half-integer real part, so E6 holds for it without a further test.

**The sum modulo 8 (Derived; held on every candidate of `check_sum_modulo_eight` in `scripts/stage3d_oracle.py`, which CI runs).** `γ₁ − γ₂ = n·(u + v·i)`, so `θ = γ₂·conj(γ₁)/n = d₁ − (u + v·i)·conj(γ₁)`. *If `M ≡ 0` modulo 4,* which step 5 allows only when `A` and `B` are both even, `u` and `v` are even, `(u + v·i)/2` and `conj(γ₁)` are in `O0`, and `θ ≡ d₁` modulo `2·O0`: the pass ends at an even `d₁` or in the class of 1. In the class of 1, `γ₁' = (γ₁ − γ₂)/2 = n·(u + v·i)/2` and `d₁' = n·M/4`. So **a pass with `M ≡ 0` modulo 8 is never accepted, and neither is a pass with `M ≡ 0` modulo 4 when `n` is even.** *The other way, the class of 1 has `M ≡ 0` modulo 4.* When `d₁` is odd, `O0·γ₁` has odd index in `J`, so a left ideal of 2-power index that holds `γ₁` holds `J`; and `J` is in neither `2·O0` nor `O0·(1 + i)`, because `n` is the least norm of its class (`J/2` and `J·(1 + i)⁻¹` would be equivalent ideals of norm `n/4` and `n/2`). The class of 1 means `(u + v·i)·conj(γ₁)` is in `2·O0`. With `M` odd, multiplying by `u − v·i` puts `γ₁` in `2·O0`. With `M ≡ 2` modulo 4, `u + v·i = (1 + i)·w` with `nrd(w)` odd, and multiplying by `conj(w)` leaves `(1 + i)·conj(γ₁)` in `2·O0`, which is `γ₁` in `O0·(1 + i)`. Neither can be. So a pass in the class of 1 is accepted exactly when `n` is odd and `M ≡ 4` modulo 8; an odd `M` ends at an even `d₁` or with `b = 0`, and `M ≡ 2` modulo 4 at an even `d₁` or in the class of `i`. The oracle wraps step 7 for 500 streams on four toy ideals, whose `n` are 4, 3, 5 and 2, and a key's line at each set, and holds all of this on every candidate: 2,325 with `M ≡ 0` modulo 8 and 1,160 with `M ≡ 4` modulo 8 and `n` even, none accepted; 170 accepted in the class of 1. It fails unless it saw candidates of each of those kinds and `n` of each residue modulo 4; with the claim turned to "accepted exactly when `M ≡ 4` modulo 8" it fails, and with the refusal widened to every `M ≡ 0` modulo 4 it fails. **Neither statement is an exit of this section.** Steps 5 to 8 are as written above: such a pass calls F5, and when F5 finds a pair it reaches step 7, which drops its generator. A refusal before F5 would save that call and would leave the generator to step 8, so the generators kept, the passes of a call and the witness returned would all be others (ledger O4). **Measured (3.10, the paired run, over the five sets):** with `M ≡ 0` modulo 8 refused before F5, F5 is called 0.73 to 0.79 times as often and a call draws 0.76 to 0.84 times the generators, and 17 to 25 calls in 100 return another witness than 3.6's. With both refusals, F5 is called 0.62 to 0.70 times as often, and 27 to 36 calls in 100 return another witness; on the inputs with `n` even, where the second refusal acts, 35 to 49 in 100. No call gains or loses its witness under either. The passes of a call change by less than a sixth, up at some sets and down at others. Neither is a step of 3.6 (**ruled 2027-01-01, R21**). O-3.3 stays open for the independent isogeny review (R18), and the hardening stage revisits the question.

**Where we differ from the reference, and why.**

| Reference (**Read**, `qlapoti.c`) | Ours | Why |
| --- | --- | --- |
| Reduces the shortest equivalent ideal a second time | Draws on the image pair | 3.5.3: it is already terminal, and the reducer takes no even norm |
| `quat_lideal_generator_small_coprime` loops without a cap, and also requires `gcd(nrd(α₀), n²) = n` | Each draw is a pass; only `gcd(x₀, n) = 1` is required | No postcondition depends on the second condition (**Derived**: `γ_k` is in `J` for every `α` in `J`). **Measured** in part 3d (3.10): with it switched on, each of 25,600 calls still returns a witness; a call draws 1.72 to 2.38 times the generators for 0.91 to 1.16 times the passes, and 35 to 44 calls in 100 return another witness. Not taken; O-3.3 stays open until the outside review (R18) |
| Coefficients in `[−2¹⁷ − 17, 2¹⁷ − 17]` | `[−2¹⁷, 2¹⁷]` | The shift is an artefact of `ibz_rand_interval_bits` (3.3, F1) |
| `m < 0`: "should never happen", continue with the same generator; `m = 0` fails an assertion | No test on the sign of `m`. The generator is dropped exactly when its `z₂` alone makes the sum exceed `2^t`; otherwise `M > 0` decides the pass | `m ≤ 0` does not exclude a solution, and the `z₂` bound does. An error-free outcome for every sign of `m`, and no passes spent on a generator that cannot succeed. The bound is reached when `n` is small: `p·|b|²/(2n)` can reach about `2³⁴·p/n` |
| The inverse of `x₀` modulo `n` is used unchecked | `inv_mod` returns none only if step 1's test is wrong: `Invariant` | No unchecked inverse |
| The loop that advances `λ` past values sharing a factor with `n` is uncapped | Each skipped value is a pass | Every loop has a cap |
| `M` is refused when it is 0 modulo 8, before Cornacchia | Not refused for that | No postcondition depends on it; such an `M` has `u`, `v` both even, and its pass is never accepted (**Derived**, "The sum modulo 8"). So the reference's test saves the call of F5 and leaves the generator to step 8, where ours drops it at step 7. **Measured** in part 3d (3.10): 0.73 to 0.79 times the F5 calls, no witness gained or lost, and another witness in 17 to 25 calls of 100. Not taken (R21); O-3.3 |
| `M ≤ 0` is a debug print; Cornacchia is called on it | `M ≤ 0` refuses the pass | F5 takes `M ≥ 1`. **Ran:** at the pin, built with mini-gmp, `ibz_cornacchia_prime` divides by zero on a cofactor that is not positive, and the process ends (notebook, the first runs of the reference's signer). In part 3d `quat_qlapoti` reaches that on the ideals of `reference.tsv`, so the witnesses of 3.8 are exported from the archive with `scripts/c/cornacchia-positive.patch`, which answers such a cofactor with "no solution"; the S5 exporter links the same patched archive |
| Step 7 by a table of residues modulo 4 (`get_endtype`, `quat_elem_is_odd_norm`) | Step 7 by the conditions the table encodes | One statement at every set, and checkable. On integral `θ` of norm 7 modulo 8 the two agree on every residue class but one: `(c₀, c₁, c₂, c₃) ≡ (2, 2, 0, 3)` modulo 4, which the reference's own comment lists as transformable and its code refuses (the branch tests `(2, 2, 2, 3)`, a class no such `θ` can have). Ours accepts it. Reported to the PRISM authors on 2026-12-24 as [PRISM_v2 issue 1](https://github.com/mariascrs/PRISM_v2/issues/1); if they reply or fix it, this row records the outcome, and step 7 does not change either way. On non-integral `θ`, `quat_elem_is_odd_norm` is the oddness of `nrd(θ)` (**Derived**), which is our test on `d₁` |
| Assertions on membership, exact divisions and the sum of the norms, in debug builds | E1 to E6 on every output, in every build | The contract is checked where the reference trusts |
| Returns `μ₁`, `μ₂` in the small ideal, and the caller rebuilds `β₁`, `β₂`, `d₁`, `d₂` | Returns `β₁`, `β₂`, `d₁`, `d₂`, `θ`, `b` | The contract is stated on the input ideal and does not expose `J` |

**Failure.** The first failure row of 3.12, an input outside the "small-norm envelope", is concrete here: when `n` is below about `2³⁴·p/2^t` (near `2³⁴·f` at `t = e`) a generator can be dropped by step 2's bound at its first multiplier, and the multipliers left to a generator shrink as `n` does. **Measured** in part 3d (3.10): in no call, at any set or exponent, was a generator dropped at step 2 or a kept pass counted with `m ≤ 0`, which is what "Step 2's drop at the five sets" gives for a drawn input. F10 is one bounded invocation and reports `Exhausted`. Whether its caller then draws again is not this stage's: the exporter retries the whole translation up to 16 times with a fresh challenge ideal and the reference's key generation retries without a cap (**Read**), and the native count and what a retry shows of the key are Stage 5's (O-3.13). What an exhaustion shows is a row of 3.9.

**As built (part 3d).** `equation::norm_equation` takes the prime, the norm `T` and what the reducer returned, as F9 takes them, then the exponent and the source; the set and the width of the primality test are type parameters. The thirteen integers leave Stage 2's type through F9's exit and no other (X2 of 3.9; row 7 of 2.1.3), and F9's function on them is the search's first call, so F9's tests of its input (the form held to the pair, the bound, the terminal state) are F10's, under F9's invariant names. A `t` outside `[4, e]` is `Count` before any integer leaves the secret type and before any draw. The primality width is held to `e + 2` bits where the call is compiled for a set and a width: a narrower one does not build, which a compile-fail example holds, and a test puts `2^(e+1)` and the largest prime below it through F5 at each set. The output type `Solution` holds `β₁`, `β₂`, `θ`, `d₁`, `d₂`, `b` and the call's tally; it has no `Debug`, `Display` or comparison, and its integers and counts are wiped on drop. E1 to E6 are one function, `check`, called on every output in every build; it reads the output, `t`, `T`, the prime and the input pair, and no value of the search. Its E1 is Cramer's rule over `Z[i]` on the pair, where the oracle uses Stage 2's lattice test: two routes to one statement. Its E5 is three tests with a name each (`θ` in the order, its norm, the product), so that a control fails each alone; the product implies the other two once E1 and E2 hold and `T` is odd. Each identity inside the search (the exact divisions, the inverse, the class of an integral `θ`) is an `Invariant` with its own name, nine names. The public function has 3.2's caps; the crate's tests give smaller ones through a private entry, to reach each at toy size. A generator's cap is a count that has no zero there (`NonZeroU32`): a generator has its first pass whatever the cap, so a cap of zero would draw generators without a pass spent and end only with the source, and the oracle refuses one before a byte is drawn. The same private entry takes `Conditions`, three switches that 3.10's paired run turns on: the reference's second generator condition, its refusal of `M ≡ 0` modulo 8, and the refusal of `M ≡ 0` modulo 4 on an even `n` that "The sum modulo 8" derives. The public function passes all three off, and no public item names the type. The tally counts passes, generators and eighteen events under the oracle's names; step 2's drop and a kept pass with `m ≤ 0` are counted apart (R19). Two orderings the steps above leave open: step 1 is the generator's first pass, after that pass is counted, and it is not repeated; on the first kept pass the generator's norm over `n` and step 3's lattice are computed once, so a generator that step 1 or step 2 ends costs no reduction; and step 8 is decided after that pass and kept for the generator's later multipliers.

**Ran (part 3d).** The Rust agrees with the oracle on every line of `prism-norm-equation/tests/data/equation.tsv`, in the witness, the tally and the bytes used. Those are: 37 lines at the sets through the public function, the ideal of F8's first key and a signing intersection at `t = e` and `e − 2`, and further streams so that each of step 7's four outcomes on an integral `θ` (each class, accepted and dropped) is on a line at every set; 26 lines at toy primes: 25 that are each the first stream of its parameters to reach a named branch (every event of the tally, an accepted witness with `n = 1`, one with `m < 0`, a second multiplier, a tie in step 4's rounding, step 8's length at its bound, a generator's cap of one pass, exhaustion), and one on a generator given by its coefficients, where `m = 0` and `M = 0`; 16 lines with a switch of `Conditions` on, six at toy primes that are each the first stream to reach a switch's refusal or an acceptance past it (the third switch on an even `n` and on an odd one, where it refuses nothing) and ten at the sets; the order at each set to a cap of 4,096 passes; and the order on eight generators with `b = 0` at each set. At the three sets the reference builds for, its witnesses `(μ₁, μ₂, θ, small)` on the 16 ideals of F9's comparison, made at `t = e − 2` from a fixed public stream, pass `check` with `β_k = μ_k·small/n` formed by our arithmetic and `θ` the reference's own: 48 of 48, 7 of them with `b = 1` (`scripts/check_equation_conventions.sh`, in the `c-vectors` job, holds the committed `prism-norm-equation/tests/data/reference.tsv` to the reference; the crate's test reads it). The conjugate of the reference's `θ` is refused by E5's product, so the test is not blind to the convention it is there for. Step 7's enumeration is a test of the crate as well as of the oracle: of the 32 classes modulo 4 of an integral `θ` of norm 7 modulo 8 ours accepts 8 and the reference's table 7, and the difference is the one class of the table above. Each of E1 to E6 and each of the nine inner names is reached by a test that names it. Where one name covers the same statement of `β₁` and of `β₂`, or two statements, a control fails each alone: E1 with either element outside the ideal and the other inside, E2 by either norm and by either degree below one, and the two parities of E5's test of the order. Step 8's test is two conditions and a bound under one event: the toy line `not_retained_at_equality`, at `p = 31` with `n = 3`, where the squared length 5 is `⌊√p⌋`, is the one line whose result changes if a generator is kept at equality, and the oracle's `check_step_eight` holds each condition to a line whose result changes without it. Step 2's bound has no such line, because it has no such input (above). The two other bounds of the search that hold at an equality are on the line `m_zero_M_zero`: the generator `a = 4`, `b = 0` on the order at `p = 7` and `t = 5` has `m = 0`, counted by step 2 with `m ≤ 0`, and `M = 2·m = 0`, refused by step 5 with `M ≤ 0`. `m = 0` needs `λ²·nrd(α₀)/n` to be a power of two, and no search over streams was tried for it: its four coefficients are written down. Three uses of an inner identity are reached by no test and cannot be: the inverse in step 3 after step 1's test, the halvings of step 6 after step 5's test of the residue, and the first halving of step 7, of numerators found even.

### 3.7 Widths

Notation of 2.1.2: `L = b(p)`; `2W' + 1 = b(D)` with `W'` the set's `WIDTH_BITS`; `B = ⌈L/2⌉ + 32`. All of Stage 3 works at the general width `G` of 2.1.2. Its interface with Stage 2's narrower widths is a change of limb count on values that fit, checked. Every bound below is **Derived**; the checker is owed by the part that builds the function, as an extension of `scripts/ideal_widths.py` (D16) that recomputes the table from the parameter files in CI. Part 3b's rows are checked there, every cell: `L`, F7's modulus `D`, the product modulo `D`, `n`, `M`, the two products of F6 and of F4 and F5, and the general width, with the requirement that `D` and `M` are at most half that width. Part 3c's rows for F7 and F9 are checked there too: the modulus `q`, the norm `T` of the input ideal in signing and a Hermitian numerator of its pair, with the requirements that `q` is at most half the width and that the lift of the largest root crosses to Stage 2's coordinate width, which F7's test of the largest value is held to. F8's three rows are checked there since it was built: the checker takes the box's radius from `candidate.rs` and the completion's bound below, and is held to a test that puts the largest candidate of each set through the general width and gets an overflow at a width that holds the inputs and not the element's norm. F10's rows are checked there since part 3d: every row of F10 from the parameter files, each held to a value built at the bounds its derivation names, and the margin; a test of the crate (`equation::tests::the_largest_values_fit_at_every_set`) takes those operands through F10's own arithmetic at each set, reaches E1's dividend, the largest value, exactly, and gets an overflow one bit past the general width. Overflow at any intermediate is the integer layer's error, never a wrap.

| Quantity, bits | Bound | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `L` | | 251 | 326 | 383 | 505 | 669 |
| F7: the modulus `D` | `2W' + 1` | 513 | 769 | 769 | 1,025 | 1,537 |
| F7: the modulus `q` | `2e − 5` | 491 | 643 | 747 | 995 | 1,323 |
| F2, F7: a product of two residues modulo `D`, the largest value of key generation's side | `2·(2W' + 1)` | 1,026 | 1,538 | 1,538 | 2,050 | 3,074 |
| F8: a numerator before the division by `2T` (a Hermitian product of `Û` and `W`) | `L + (2W' + 1) + 17` | 781 | 1,112 | 1,169 | 1,547 | 2,223 |
| F8: a candidate norm before the test of Q4 | `L + 14` | 265 | 340 | 397 | 519 | 683 |
| F8: an accepted norm | `B` | 158 | 195 | 224 | 285 | 367 |
| F8: the square of the form's second diagonal, in the test of the class | `2L − 2` | 500 | 650 | 764 | 1,008 | 1,336 |
| F9, F10 in signing: the norm `T = N·q` of the input ideal | `B + 2e − 5` | 649 | 838 | 971 | 1,280 | 1,690 |
| F9: a Hermitian numerator of the input pair before the division by `2T` | `b(T) + ⌈L/2⌉ + 4` | 779 | 1,005 | 1,167 | 1,537 | 2,029 |
| F9: `N4(V)` of the input pair before the division by `4T`, formed to check the form (as built, part 3c) | `b(T) + L + 1` | 901 | 1,165 | 1,355 | 1,786 | 2,360 |
| F9: `n`, at most `⌊√(p/2)⌋` | `b(⌊√(p/2)⌋)` | 125 | 163 | 191 | 252 | 334 |
| F10: a numerator of `λ·α₀` | `b(n) + 35` | 160 | 198 | 226 | 287 | 369 |
| F10: `4·nrd(λ·α₀)` | `max(2·b(n) + 70, L + 65) + 1` | 321 | 397 | 453 | 575 | 739 |
| F10: `2^t`, `m`, `d₁`, `d₂`, for `4 ≤ t ≤ e` (kept passes for `m`) | `e + 1` | 249 | 325 | 377 | 501 | 665 |
| F10: `M` | `e + 2` | 250 | 326 | 378 | 502 | 666 |
| F6: a product in the closest-vector step | `2·b(n)` | 250 | 326 | 382 | 504 | 668 |
| F4, F5: a product of two residues modulo a cofactor of `M` | `2·(e + 2)` | 500 | 652 | 756 | 1,004 | 1,332 |
| F10: `nrd(γ_k) = n·d_k`, and a term of `γ₂·conj(γ₁)` | `e + b(n) + 2` | 375 | 489 | 569 | 754 | 1,000 |
| F10: a term of `γ_k·s` before the division by `n` | `b(n) + ⌈(b(T) + e + 1)/2⌉ + 5` | 579 | 750 | 870 | 1,148 | 1,517 |
| F10, E2 and E5: `4·T·d_k`, and a term of `β₂·conj(β₁)` before the division by `T` | `b(T) + e + 3` | 900 | 1,165 | 1,350 | 1,783 | 2,357 |
| F10, E1: a dividend of the membership test of `β_k` in the input ideal, the largest value of the stage | `2·b(T) + ⌈e/2⌉ + 3` | 1,425 | 1,841 | 2,133 | 2,813 | 3,715 |
| The general width, `64·G` | | 1,664 | 2,112 | 2,432 | 3,136 | 4,160 |
| Margin of the largest value | | 239 | 271 | 299 | 323 | 445 |

Where each comes from:

- *F7.* `mul_mod` and `pow_mod` take a modulus of at most half the width (2.1.4): `b(D)` is 513 to 1,537 against 832 to 2,080.
- *F8.* In the terminal state `A·C ≤ 8pT²` and `A ≥ 4T`, so `C = N4(V) ≤ 2pT`. The test of the input forms `N4(U)`, `N4(V)` and the Hermitian numerators of that pair, which are F9's values at `T = D` and shorter than the candidate's below. A coefficient has modulus at most `64·√2`. The completion's entries have modulus at most `√2` times that, 128: with remainders `rₖ` and cofactors `tₖ` of Euclid's algorithm on `(a, b)`, `tₖ·rₖ₋₁ − tₖ₋₁·rₖ` is `a` up to a unit, and the nearest quotient gives `|rₖ| ≤ |rₖ₋₂|/2`, so `|tₖ|·|rₖ₋₁| ≤ 2·|a|` by induction, and the remainder before the last has modulus at least `√2`. With coefficients of at most 8 bits in `(a, b)` and in the completion `(c, d)`, `N4(Û)` and `N4(W)` are at most `2¹⁶·C`, and by Cauchy–Schwarz so is each Hermitian product and each of its partial sums. That is `2¹⁷·p·D` before the division. After it, `N' ≤ 2¹³·C/T ≤ 2¹⁴·p`. The form's second diagonal is `C/(4T) ≤ p/2`, so its square in the test of the class is below `p²/4`, and the bound it is compared with is `2¹⁶·p`.
- *F10.* The second vector of `J`'s pair is `(g, ε)` with `|ε| = 1` and both components of `g` at most `n` in magnitude. With `|a|, |b| ≤ √2·2¹⁷`, a generator's `z₁` is at most `2^19.3·n` and its `z₂` at most `2^17.5` in magnitude; `λ < 2¹⁵`. `d_k ≤ 2^t`, and `M ≤ 2·2^t`. The reduced basis of `Λ` has entries at most `n` and the target is below `n`.
- *Signed target on a kept pass (R19, Derived).* Write the Gaussian numerator components of `α₀` as `z₁ = 2na + bg` and `z₂ = bε`. With `H = 2^t`, the drop test gives `0 < H − pλ²|z₂|²/(2n) ≤ H` because `|ε| = 1`. Subtracting `λ²|z₁|²/(2n)` leaves exactly `m`. Each component of `a` and `b` has magnitude at most `R = 2¹⁷`, and each component of `g` at most `n`. Each component of `bg` therefore has magnitude at most `2Rn`, each component of `z₁` at most `4Rn`, and `|z₁|² ≤ 32R²n²`. The multiplier starts at one and every skipped multiplier consumes a pass, so `λ ≤ 20,000`. Thus `−K < m ≤ 2^t` for `K = 16R²·20,000²·⌊√(p/2)⌋`, using F9's bound on `n`. The bit lengths of `K` in set order are 192, 229, 258, 319 and 401. Each is at most its set's `e`, so `K < 2^e`. For every `4 ≤ t ≤ e`, the signed magnitude fits in `e + 1` bits. The positive endpoint `2^e` itself needs that extra bit. `scripts/ideal_widths.py` checks both endpoints against this row using the parameter files.
- *The input ideal in signing.* F9 and F10 run on the terminal pair of the intersection, of norm `T = N·q` below `2^(B + 2e − 5)`. There `A ≤ 2·√(2p)·T` and `C ≤ 2pT`, and every term and partial sum of a Hermitian product is at most `√(A·C) ≤ 2·√2·√p·T` by Cauchy–Schwarz, with two bits for the sums. F9 as built also forms `N4(V) = C` itself, to check the form it was given against the pair: at most `2pT`, which is longer than a Hermitian product and has a row of its own; a test at each set takes a pair with `N4(V) = (p + 1)·T` at the largest `p` and `T` of these lengths. `β_k = γ_k·s/n` has reduced norm `T·d_k`; the product `γ_k·s` has reduced norm `n²·T·d_k` and each term of it is at most `4n·√(T·d_k)`. A term of `β₂·conj(β₁)` is at most `4T·√(d₁·d₂) ≤ 2T·2^t`. The membership test of E1 is Cramer's rule of 2.2.3 on the pair: with `|det(X, Y)| ≤ √(N4(X)·N4(Y)/p)` (2.2.4), `N4` of `β_k`'s numerators equal to `4T·d_k` and `N4(V) ≤ 2pT`, a determinant is at most `2·√2·T·2^(t/2)`, and its product with the conjugate of `det(U, V)`, of magnitude `2T`, is at most `4·√2·T²·2^(t/2)`. That dividend is the largest value Stage 3 holds. In key generation the input ideal has a norm below `2^B` and the same rows are smaller.

This replaces rows 6 to 9 of 2.1.2 for the methods of this section; the largest value there, row 3, is not held by any native code. `G` is confirmed and not changed, with 239 to 445 bits to spare above E1's dividend. E1 is a check and not a step of the search: a part that finds the margin too small may test membership through `J` instead (`β_k·conj(s)/T` in `J`, whose dividends are those of the `γ_k·s` row) and says so in its section.

### 3.8 The oracle for each function

The reference builds at `p248`, `p376` and `p500` only. At `p324` and `p664` its stand-in is a Python oracle on the standard library alone, `scripts/stage3_oracle.py`, in the manner of `scripts/int_vectors.py` and `scripts/stage2c_oracle.py`: it is owed by 3b, written from this section and not from the Rust, runs at toy primes and at all five sets, and each later part extends it. Part 3c's extension is a second file, `scripts/stage3c_oracle.py`, which imports the first and Stage 2's oracle and writes `prism-norm-equation/tests/data/ideal.tsv`; CI holds each file to its script. Part 3d adds `scripts/stage3d_oracle.py`, which uses those earlier oracles for F1–F9 and generates `prism-norm-equation/tests/data/equation.tsv` on public fixtures. It checks E1–E6 from the input and output and tests each identity with a named negative control. The Python code is the oracle of record at every set; the reference adds a second witness at three. In parts 3b and 3c the oracle and the Rust have one author and one source, this section, so agreement between them shows less than agreement with an independent party would. In part 3d they have two authors: one coding agent wrote the oracle's algorithm, its check of E1 to E6 and its first 20 lines from this section before any Rust existed, and another wrote the Rust and the oracle's later lines (the branches by name, step 7 at the sets, the order). The later lines run the first author's algorithm, and the notebook lists the lines of it the second author changed and why. Both still have one source, so a misreading of this section that both share is not found by their agreement; the reference's witnesses and step 7's enumeration are the checks that do not rest on it. Two rules for that: in each part the oracle's functions are committed before the Rust they check, in a commit of their own; and every disagreement found between the two is recorded in the notebook with which side was wrong. The independent end-to-end check is the verifier, in Stage 5.

| Function | Oracle | Why this one |
| --- | --- | --- |
| F1 | Exact: the accepted value is a function of the bytes, and the Python oracle computes it. Exhaustive at small bounds: every byte string of one and two bytes | Deterministic given the stream |
| F2, F4, F5 | Values. The Python oracle at all five sets; values from the reference at three (`scripts/c/number_conventions.c`, which gives the oracle's committed operands to the reference's functions as `scripts/c/int_conventions.c` does, in the `c-vectors` job), on residues, primes and targets that reach each branch of F2 and each refusal of F4 and F5. A line outside the reference's contract (a composite or non-positive modulus, a target below one) is not given to it and is counted | Deterministic. F2's root convention is the reference's, so its values compare. F5 compares as "the same representation or its refusal" where the reference's bad-prime list does not intervene, and as postconditions where it does. **Ran (part 3b):** the reference's product of bad primes is 1 at every level (**Read**, `id2iso.h`), so the list never intervenes, and all 448 pairs of F4 and F5 are the reference's in order and sign |
| F3 | The verifier's vectors for its own test; agreement with the Python oracle's independent Baillie–PSW on the operands of F8 and F10 | It is the verifier's test (O-3.1) |
| F6 | Postconditions, and the Python oracle's exact reduction | The reduced basis is unique up to sign and ties; the conventions are ours |
| F7 | Postcondition (the congruence), exact agreement with the Python oracle on a recorded stream, and the exhaustive enumeration of 3.4 at toy primes | No replay of a reference stream: the two samplers draw different things. The distribution is closed by enumeration, not by sampling |
| F8 | Postconditions P-a to P-d, with P-d recomputed in unbounded integers; exact agreement with the Python oracle on a recorded stream | No replay: the box is on our basis, and the reference has no Q4 and no admission |
| F9 | The research checkers of D19, brought to `dev`; the Python oracle; and the value `n` against the reference's `small` norm on common ideals at three sets | `n` is the class minimum and basis-independent. The pair is not: equal-norm shortest vectors differ by basis (2.3) |
| F10 | Postconditions E1 to E6 on every output; exact agreement with the Python oracle on a recorded stream; the residue enumeration of step 7, with the one class of difference from the reference asserted; and the reference's exported witnesses `(μ₁, μ₂, θ, small)` at three sets passed through our check of E1 to E6 | No replay: other basis, other generator conditions, other step 7. The witnesses test that our postconditions and conventions accept what the reference produces. What part 3d ran is in 3.6, "Ran" |

"Exact agreement on a recorded stream" is a replay of our own algorithm in a second implementation. It is not a replay of the reference, and none is claimed for a function that draws.

**No byte replay of the reference (ruled 2026-12-24, R8).** Stage 3 as specified here cannot reproduce the reference's keys or signatures byte for byte from a recorded stream: F7 draws other values, and F8 and F10 draw on another basis with other acceptance rules. To do so the sampler, the four-dimensional reduction and the generator conditions would have to be the reference's, which is the transcription the Round 0 rule excludes. R8 accepts that and drops "replay at `e − 2`" as a concept. Two test-only cross-checks with the reference remain, at the three sets it builds for: the values of the deterministic functions (the F2, F4, F5 row above), and the reference's exported witnesses passed through E1 to E6 at the exponent they were produced at (the F10 row). The exponent stays an argument of F10 for that. The end-to-end oracle is the verifier, in Stage 5. No production code depends on the reference.

### 3.9 The inventory for hardening

Every data-dependent construct this stage introduces. It is the list the last stage works from (G8). It is not designed around now. `scripts/ci/check_secret_exits.py` counts the rows of the table of 2.1.3 against call sites, so a counted exit below becomes a row **there** in the pull request that adds its call; until then it is listed here only.

**Exits from the secret type** (counted, 2.1.3):

| # | Part | Function | What leaves | Exit |
| --- | --- | --- | --- | --- |
| X1 | 3c | F8, on entry | The terminal pair and form of the ideal of norm `D`: twelve integers | `declassify` on the integers. Row 8 of 2.1.3 since part 3c (F8) |
| X2 | 3c, 3d | F9 and F10, on entry | The terminal pair and form of the input ideal and its norm `T`: thirteen integers. In signing this is the intersection, a function of the key and of the response | `declassify` on the integers. Row 7 of 2.1.3 since part 3c (F9) |
| — | 3c | F8, step 5 | The admission verdict | Row 3 of 2.1.3, existing |
| — | 3c | F8, step 0 | Whether the class is inside the guard: one bit of the form's second diagonal, as the error `RefusedClass` | On integers already out through X1; no new exit |
| — | 3c | F8, the test of the input | Which identity of the input pair and form failed, or that the pair is not terminal, as the name of an `Invariant` | On integers already out through X1; no new exit. Unreachable on what the reducer returned |

**Secrets born in the public type** (not counted by the check):

| # | Part | Function | Value |
| --- | --- | --- | --- |
| N1 | 3c | F7 | `y`, `σ`, `a`, the root; every rejected `y` |
| N2 | 3c | F8 | The coefficients `(a, b)`, `N'`, the completion, the root of the output; every rejected candidate |
| N3 | 3c | F9 | `J`'s pair and `n` |
| N4 | 3d | F10 | Every generator, `λ`, `m`, `x`, the reduced lattice, `(A, B)`, `M`, its factorization, `(u, v)`, `γ_k`, `d_k`, `θ`, `b`, `β_k`; the tally of the call |

**What F10's values reveal (part 3d).**

| Value | Where it is held | What it reveals |
| --- | --- | --- |
| `β₁`, `β₂`, `d₁`, `d₂` | `Solution`, returned | The input ideal itself: `I = O0·β₁ + O0·β₂`, since the two are in `I` and their norms `T·d₁`, `T·d₂` have greatest common divisor `T`. In signing `I` is the intersection, a function of the key and of the response |
| `θ`, `b` | `Solution`, returned | `θ` is `β₂·conj(β₁)/T`, a function of the row above. `b` is one bit of the path the search took |
| The tally: passes, generators and eighteen counts of events | `Solution`, returned; a local of a call that fails | How the search went on this ideal and this stream: the count of H11, by kind. It is read by this stage's tests and by 3.10's measurements. Stage 5 returns none of it (O-3.13) |
| `n`, `J`'s pair, every generator, `γ_k` | Locals of the search | `n` is the least norm of the class. An element of `J`, with `n` and the input pair, gives an element of `I` |
| `λ`, `m`, `x`, the reduced lattice, `τ`, `(A, B)`, `M`, `(u, v)` | Locals of a pass | Functions of the generator, `n` and `t` |
| The drawn coefficients `a`, `b` | Locals; F1's byte buffer | The stream. F1 wipes its buffer (R12) |

Every integer of the table is an `Int`, wiped on drop, in a local or in a type that has no `Debug`, `Display` or comparison (`Solution` and four private types; `scripts/ci/check_norm_equation_surface.py` and the compile-fail examples hold that). The counts of the tally and the bit `b` are wiped on drop. Not wiped: machine words on the stack that are functions of these values, which are the counter of a generator's passes, equal to `λ`, the loop's flags, and the sum of two parities that step 5 compares `M`'s residue with. The hardening stage decides for them (G4). No error carries any of the table: an `Invariant` carries a fixed name and `Exhausted` its cap, and the crate's test that no way of formatting an error prints a digit runs over every one of the 52 invariant names.

**Constructs.** "Count" is a loop whose number of iterations depends on data; "branch" a choice; "exit" a return before the function's last statement.

| # | Function | Construct | Kind | Depends on |
| --- | --- | --- | --- | --- |
| H1 | F1 | Draws until below the bound | Count | The stream. Every bound F1 is called with is public (129, `2¹⁸ + 1`, `ℓ`) |
| H2 | F2 | The Jacobi symbol's reduction; `pow_mod`'s exponentiation | Count, branch | The residue `a` (N1, N4); the modulus, public in F7 and secret in F4 |
| H3 | F2 | Tonelli–Shanks: the non-residue search and the inner loop | Count, branch | The modulus, a secret cofactor of `M` |
| H4 | F3 | The whole test | Count, branch, exit | The operand: `N'` (N2) or a cofactor of `M` (N4) |
| H5 | F4 | Euclid's loop; the exact square root; the three refusals | Count, branch, exit | The cofactor of `M` |
| H6 | F5 | The valuations; the power in `Z[i]`; which primes divide | Count, branch | `M` |
| H7 | F6 | The reduction's steps; the rounding | Count, branch | `x`, `n`, `τ` (N4) |
| H8 | F7 | Attempts; the three failures of an attempt | Count, branch, exit | The stream, `p`, `ℓ`. Not the key |
| H9 | F8 | The test of the class; candidates; the four refusals of a candidate; Euclid in `Z[i]` | Count, branch, exit | The ideal of norm `D` (X1), the stream. The count of refused candidates is the function of discarded draws that 2.2.6 already names |
| H10 | F9 | None beyond the divisions' own | — | Variable-time division on X2 |
| H11 | F10 | Passes; every refusal of steps 1, 2, 5 and 7; the retention test; the skipped multipliers | Count, branch, exit | The input ideal (X2), the stream. In signing the number of passes is a function of the key and the response |
| H12 | F10 | Exhaustion | Exit | The same. In signing it fails the signature, and the failure is observable. Which cap was reached, and the name an `Invariant` carries, are themselves functions of secret data: they are for this stage's tests and measurements, and Stage 5 returns one undifferentiated failure to its caller (O-3.13) |
| H13 | All | Every `Int` operation: division, `gcd`, `inv_mod`, comparison | Variable time | Its operands |

**Fixed choices that shape F10's output (ledger O4).** Among the solutions a class has, F10 returns one, picked by choices that are fixed and not drawn: F5's choice of factor (3.3); the exchange of `u` and `v` to match the parity of `A`, each keeping the sign F5 gave it; the order of the search, which is generators in the order of the stream, multipliers ascending and the first accepted candidate returned, with `γ₁` the candidate of `+u` and `+v`; and step 7's `γ₁' = (γ₁ − γ₂)/2`. With F8's representative these are what a response is conditioned by beyond the discard rate of 3.10. This stage randomizes none of them, and O4 carries them to the review.

**`Exhausted` as a signal (H12).** F10 exhausts on some inputs with certainty and not by chance: on the principal class at every set (3.6), and on any other class, if there is one, whose solutions are all outside the search's family. A caller that reports the failure tells an observer that this draw was such an input or such a stream. How often it happens on drawn inputs is 3.10's measurement, and what a caller does next is Stage 5's (O-3.13).

No function of this stage indexes a table by a secret (the prime list of F5 is walked in order, in full), and none allocates: every value is a fixed-width integer or a fixed array of them.

### 3.10 The crate, its labels, and what the code parts report

**The crate (G1, G2).** **Ruled 2026-12-24 (R10):** `prism-norm-equation`, one crate for the stage, with modules `number` (F1 to F6), `sample` (F7), `equivalent` (F8, F9) and `equation` (F10). The stage table has one layer here and the norm equation is its defining member; the number theory is not put into `prism-int` because 2.1.4 says it is this stage's. Dependency order: `prism-ct-barrier`, `prism-int`, `prism-prime`, `prism-ideal`, `prism-norm-equation`, and then Stage 4's crate; `scripts/ci/check_no_upward_edge.py` gains the edge in 3b. No new dependency without a ruling, with one standing exception (**ruled 2026-12-24, R12**): a signer crate may take `zeroize` at the workspace's pin. This crate does, and it is the library's one external dependency: F1 wipes the buffer it draws into. Since part 3c the crate also has one development dependency, `sha3` at the workspace's pin, for the deterministic stream of its measurement example (**ruled 2026-12-25, R13**); the brief for 3c names a hash already in the workspace as the source of that stream, and no crate is added to the lock file. F3 and F5 take the width of the primality test as a type parameter in 3b; the parts that bind a parameter set fix it. `forbid(unsafe_code)`, `deny(missing_docs)`, no `unwrap` or `expect` outside tests. Its public surface is a committed list with a check, as `prism-int/surface.txt` is; the surface at each part is the functions F1 to F10 of that part, the error type and the source trait, and no more. The front crate re-exports it as `hazmat::norm_equation` behind the `signer` feature. From its first commit it has a nightly mutation job of its own, and every source file whose arithmetic is method calls joins the list in `scripts/ci/arith_mutants.py` (all of them are).

**The label (G8, guardrail 4).** "Not constant time: variable-time on secret values until the hardening stage (G4)" appears in three places from 3b's first commit, each held by a check that fails if the sentence is removed: the crate's own documentation; the front crate's `hazmat` module, at the re-export; and the README's row for the crate. The `signer` feature stays off by default (`scripts/ci/check_consumer_build.py`).

**What each code part reports**, in its notebook entry, with the commit and the command, at all five sets:

| Part | Measurement | Over |
| --- | --- | --- |
| 3b | F1: draws per call. F2: the count of each branch. F4, F5: refusals by kind | The oracle's operand sets |
| 3c | F7: attempts per call, and exhaustion at the cap `root` | 100,000 calls a set for each of `D` and a `q` |
| 3c | F8: candidates per call and the refusals by kind (even, above `2^B`, composite, not coprime); the classes refused before a draw; the bit length of the accepted norm; exhaustion at `box` | At least 256 keys a set, the count of 2.1.2's reference runs, and the number used is stated |
| 3c | F9 on signing intersections, parity and bit length of `n`. **Measured 2026-12-25.** Part 3d cites this completed measurement. [Five-set table at `9e0d699`](https://github.com/Shekyl-Foundation/shekyl-prism/blob/9e0d699/docs/lab/NOTEBOOK.md#L2107-L2115) | 512 keys × 8 challenges, 4,096 intersections per set |
| 3d | **Measured 2027-01-01** (below). F10, aggregated across calls for each set, input kind and exponent: passes per call, generators per call, refusals by step, the fraction with `b = 1`, generators dropped at step 2 and kept passes with `m ≤ 0` (disjoint counts, R19), exhaustion at `passes`; each at `t = e` and `t = e − 2` | The same keys and challenges: at least 256 calls a set from key generation and 2,048 from signing |
| 3d (R20) | **Measured 2027-01-01** (below). The discard rate of a signing draw, for each key and by kind: the intersection refused, F9, and F10 with its exhaustion apart. The largest and the mean over keys, and the pooled figure. It upper-bounds the distance of the response distribution from uniform for the key in use (3.4, ledger O4) | Enough challenges a key that a rate for one key means something; the part says how many and why |
| 3d (R20) | **Measured 2027-01-01** (below). The paired run for O-3.3: the same calls with the reference's second generator condition and its refusal of `M ≡ 0` modulo 8 switched on. The switch is not reachable from the crate's public surface and does not change the library's default path; the part says how it is done | The calls of the first 3d row |

A measured rate is not a bound, and the per-key figures do not prove that refusals are independent of the key; the part says so beside them. The independent isogeny review reviews both of R20's measurements, and O4 and O-3.3 stay open as conditions of any release until it has (R18).

These are the measurements R2 made its four bounds wait for. A cap is changed, or kept, in the part that measures it, with the figures; at `p324` and `p664`, where there is no reference to compare, the figures are the only evidence and the part says so.

**Part 3d's figures (Measured 2027-01-01).** The runs' output is `docs/benchmarks/stage3d/`, one file a set, with the commit and the command; `scripts/stage3d_tables.py` prints every table from those files, `TABLES.md` there is that output, and CI holds both the identities of the counts and that file. The notebook's entry of 2027-01-01 has the commands and what each file was checked against. The inputs are part 3c's 512 keys and 4,096 signing intersections a set. Every figure is a count over public fixtures; none is a time.

*F10 as 3.6 has it.* 46,080 calls: every one returns a witness. No call ends at the cap `passes`, none is refused by F9, none ends any other way. No generator is dropped at step 2 and no kept pass has `m ≤ 0`. The fraction of outputs with `b = 1` is 0.20 to 0.27 over the twenty rows, and a call draws 18 to 23 generators in the mean and 366 at the most.

| Set | `t` | Calls | Passes a call, mean | Most passes of a call | The cap `passes` over it | Generators at their cap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | 248 | 12,800 | 631.5 | 11,739 | 34.1 | 0 |
| `p324` | 324 | 12,800 | 850.8 | 12,166 | 32.9 | 0 |
| `p376` | 376 | 12,800 | 1,756.9 | 28,134 | 14.2 | 0 |
| `p500` | 500 | 12,800 | 1,436.5 | 16,261 | 24.6 | 0 |
| `p664` | 664 | 12,800 | 1,801.2 | 30,459 | 13.1 | 0 |
| `p248` | 246 | 4,608 | 629.6 | 8,212 | 48.7 | 0 |
| `p324` | 322 | 4,608 | 812.9 | 8,833 | 45.3 | 0 |
| `p376` | 374 | 4,608 | 6,199.7 | 101,721 | 3.9 | 16 |
| `p500` | 498 | 4,608 | 3,522.0 | 66,559 | 6.0 | 1 |
| `p664` | 662 | 4,608 | 3,193.9 | 37,935 | 10.5 | 0 |

The calls at `t = e` are the 4,608 of the first row and the 8,192 draws of the second; the mean is over the 4,608, and the most over all 12,800. What sets the mean is the bit length and the cofactor (3.6, "Step 5's refusal of `M ≤ 0`, and the cofactor"), which is why `p376` costs what `p664` does at `t = e` and the most of all at `t = e − 2`.

*The caps are kept (O-3.4; R22).* `passes` = 400,000: at `t = e`, which the native signer uses, the largest of 64,000 calls took 30,459 passes, 13 times under the cap; at `t = e − 2`, a test-only exponent, the largest of 23,040 took 101,721, 3.9 times under it. A generator's 20,000: reached by no generator at `t = e`, and by 17 at `t = e − 2`, each in a call that went on to its witness. R2's 17 bits were not varied: every figure here is at 17. That is room on these inputs and not a probability. The largest call is 6 to 19 times the mean of its row, where passes that each succeed at one rate would give about 7 times among 512 calls and 9 among 4,096: the tail is a mixture over inputs, and the argument 3.2 makes for `box` is not made for `passes`. The probability that a call exhausts is not established here; it is the hardening stage's (O-3.10, ledger O29). At `p324` and `p664` the reference does not build, and these figures are the only evidence. On them R22 (2027-01-01) sets the label of `passes`, 20,000 and 17 at all five sets: kept; measured workable; exhaustion probability not established.

*The discard of a signing draw (R20; ledger O4).* For each of a set's first 32 keys, 256 further challenge ideals, at `t = e`: 8,192 draws a set. None is discarded, of any kind: no intersection refused, none refused by F9, none at the cap `passes`, no other end. So the measured rate is 0 for every key, 0 at the most, 0 in the mean over keys and 0 pooled, at every set. *How many, and why.* 256 draws resolve a rate near one in a hundred for one key: a key that discards one draw in 50 shows a discard among 256 with probability 0.994, and none in 256 puts one key's rate below 1.2 in 100 at 95 in 100. The 32 keys make the pooled count 8,192, which puts a rate common to the keys below 4 in 10,000. A smaller rate is not resolved key by key. That resolution stands, with no rerun (R23). *What the figure is.* The discard rate upper-bounds the distance of the response distribution from uniform for the key in use (3.4); it is not that distance. And a measured rate is not a bound: the true rate is not zero, since F10 exhausts on the principal class (3.6), which is drawn with probability about `14/p`. With no discard there is nothing to compare between keys, so these figures show neither that refusals depend on the key nor that they do not. What does vary with the input is the work. A key's mean passes a call is 559 to 720 at `p248` and 1,584 to 1,979 at `p664`; the standard deviation over keys is 6 to 8 in 100 of the mean at every set, which is of the size chance gives a mean of 256 such counts. An input whose `n` is even takes 1.5 to 1.9 times the passes of one whose `n` is odd, at every set. Every second multiplier of such an input shares the factor 2 with `n` and is a skipped pass (step 8), which accounts for most of that (**Derived**: the files do not count skipped passes by the parity of `n`). The harness is held to count each kind of discard: a test makes each of the four happen, the kinds in unequal numbers, and reads the four counts.

*The paired run (R20; O-3.3).* *How the switch is done.* The three tests are lines of the search, each behind a field of `Conditions` (3.6, "As built"), a crate-private type that the public function passes with every field off. The measurement is a module of the crate compiled only for its tests; it calls the search's private entry after the same exit from the secret type. The surface check's list gains no line: it has 162. A test holds the plain arm's counts to the public function's at every set, and 16 lines of the oracle's file hold each switch to the oracle. *The arms*, on the inputs and streams of the first row: `generator`, the reference's second generator condition; `sum`, its refusal of `M ≡ 0` modulo 8; `both`; and `derived`, which is `sum` with the refusal of `M ≡ 0` modulo 4 on an even `n`. `both` runs on every call of the first row, the other three on the keys at both exponents and on the signing inputs at `t = e`. *Measured:* every call of every arm returns a witness, 168,960 calls with the plain arm's, so no call has a witness in one arm and none in another. Each arm's least and greatest ratio to the plain arm over its rows at the five sets:

| Arm | Calls | Passes | Generators | F5 calls | Calls in 100 that return another witness than 3.6's |
| --- | ---: | --- | --- | --- | --- |
| `both` | 46,080 | 0.95 to 1.16 | 1.38 to 1.99 | 0.70 to 0.84 | 44 to 55 |
| `generator` | 25,600 | 0.91 to 1.16 | 1.72 to 2.38 | 0.91 to 1.07 | 35 to 44 |
| `sum` | 25,600 | 0.98 to 1.06 | 0.76 to 0.84 | 0.73 to 0.79 | 17 to 25 |
| `derived` | 25,600 | 0.94 to 1.16 | 0.65 to 0.74 | 0.62 to 0.70 | 27 to 36 |

So on these inputs neither condition of the reference changes whether F10 succeeds. Each changes which witness a call returns, and what the call costs: the generator condition about doubles the generators drawn for the same passes, and the refusal on the sum saves about a quarter of the calls of F5. Where `n` is odd the arm `derived` is the arm `sum`, count for count; where `n` is even it calls F5 0.46 to 0.60 times as often as the plain arm and returns another witness in 35 to 49 calls of 100. Neither refusal is taken in part 3d (3.6, "The sum modulo 8"). The independent isogeny review reviews this run (R18).

### 3.11 Open items

| # | Open | What closes it |
| --- | --- | --- |
| O-3.1 | **Answered in part 3b.** F3 is `prism-prime`'s test with no second implementation, once the crate's test of a given integer is public; it was private (3.3, F3) | Closed with ledger O34 |
| O-3.2 | **Closed in part 3c (Ran).** The generic class of Stage 2's reducer accepts the ideal of norm `D` at every set and is terminal within the generic class's count of the step table: 48 roots a set, sampled as F7 samples them from a fixed stream; no output is marked, and the pair and form are those of the exact step (`prism-norm-equation/tests/norm_d.rs`, the oracle's `norm-d` lines). A root that is wrong by two in `y` comes back marked. No class is added to the reducer | Closed |
| O-3.3 | What the reference's second generator condition and its refusal of `M ≡ 0` modulo 8 do to the success rate. **Measured in part 3d (3.10):** nothing on these inputs. Every one of 46,080 calls at the five sets returns a witness with both on, as with both off, and so does each call run with one alone. They change the witness returned, in 44 to 55 calls of 100 with both on, and the cost of a call (3.10's table). Neither is taken in part 3d; that no refusal on the sum is a step of 3.6 is ruled (R21) | The independent isogeny review of the paired run (R18): open before any release until that review. The hardening stage revisits whether a refusal on the sum becomes a step (R21) |
| O-3.4 | The cap `passes` and R2's 17, at `p324` and `p664`, on our basis. **`box` = 65,536 and R2's 64 are kept by part 3c (Measured, 3.2; the label of 64 is R22's)** for a class admission takes: 6,613 to 17,628 candidates would do. A class admission refuses, about one call in 320,000 (3.2, extrapolated), is refused before a draw as `RefusedClass` (R16). **`passes` = 400,000, a generator's 20,000 and R2's 17 are kept by part 3d (Measured, 3.10; their label is R22's):** at `t = e` the largest of 64,000 calls takes 30,459 passes and no generator reaches its cap; at `t = e − 2` the largest of 23,040 takes 101,721, and 17 generators reach theirs. 17 was not varied. The sets that come nearest the cap are `p376` and `p664` at `t = e`, and `p376` at `t = e − 2`, where the cofactor counts four times (3.6). At `p324` and `p664` these are the only evidence. No probability of exhaustion is claimed for `passes`, 20,000 or 17; for `box` it is estimated under 3.2's assumption and not proved | Part 3d's measurements are made. Left: Stage 5's cap on the draws of a new ideal (ledger O45), and the probability that a call exhausts, which is O-3.10's |
| O-3.5 | No proved bound for the least non-residue at these sizes. The cap `nonresidue` rests on a density, `2⁻¹⁷¹` (3.2) | None proposed. The cap is an error, not an assumption: exhaustion is `Exhausted`, in F2, F4 and F10 alike |
| O-3.6 | That E1 to E6 are what Stage 4's chain needs, E6 in particular | Stage 4's section |
| O-3.7 | **Ruled 2026-12-24 (R10).** The crate is `prism-norm-equation` | Closed |
| O-3.8 | **The two lemmas of 3.5: closed in part 3c (Ran)**, by enumeration on 671 toy ideals (3.5.1, 3.5.3; `scripts/stage3c_oracle.py`). They are checked at toy primes and argued at the five sets; no proof is machine-checked. **Step 7: its enumeration is committed in part 3d (Ran)**, in `scripts/stage3d_oracle.py` and as a test of the crate, which also runs the built step on a `θ` of each of the 32 classes (3.6, "Ran"). The derivation of step 7 beyond that enumeration is argued in 3.6 and not machine-checked | Closed at the level of an enumeration |
| O-3.9 | **Closed in part 3c at toy size (Ran).** The count of ideals of 2.2.2 that the uniformity claim of 3.4 rests on is `ℓ + 1` at 17 pairs of a toy prime and a norm, with the ideals enumerated as lattices and the sampler run on every pair `(y, σ)` (3.4, "As built"). At the five sets it stays Unproved; a proof is not proposed | Closed at toy size |
| O-3.10 | The failure budget of a complete invocation and its composition across key generation and signing (ledger O29) | The hardening stage, from 3.12 and the measurements of 3.10 |
| O-3.11 | **Ruled 2026-12-24 (R8).** No byte replay of the reference; two test-only cross-checks of values, and the verifier as the end-to-end oracle (3.8) | Closed. Stage 5's section says how its signatures are checked |
| O-3.12 | R3 said the Montgomery model of a key (1.6, ledger O28) "is looked at again when the work reaches stage 3". No function of this stage touches a curve. **Ruled 2026-12-24 (R9):** it is looked at in Stage 4's section, where the chain that makes the choice is specified | Closed here; ledger O28 stays open until Stage 4 |
| O-3.13 | How often a caller draws again. The exporter retries a whole translation up to 16 times with a fresh challenge ideal, and the reference's key generation retries without a cap (3.12.1). Each function here is one bounded invocation that reports `Exhausted`; the number of retries, and what a retry shows of the key, are its caller's. Two things Stage 5's section owes with it: the caller sees one undifferentiated failure, never the cap's name or an `Invariant`'s (3.9, H12); and the discard rate of 3.10 upper-bounds the distance of the responses from uniform (3.4, ledger O4) | Stage 5's section, starting from the exporter's 16 |

Carried from other sections and not changed by this one: O4 (the distribution of responses and failures), to which F5's fixed choice of factor, F8's representative and F10's search order all belong; O28 and R3; O38; O45.

### 3.12 The fixed-work norm-equation design — INPUT TO HARDENING (G4), does not gate Stage 3 code (ruled 2026-12-24)

This subsection is the design round of 2026-12-01. Its text is kept; what changed on 2026-12-24 is the headings, a status phrase in the first cell of its two tables, and its last paragraph, where "before implementation" became "before the hardened implementation" and "implementation evidence" became "hardening evidence". Its "pinned byte replay" was dropped by R8 the same day. By the ruling of 2026-12-24 it is input to the hardening stage: the 2⁻⁶⁴ failure budget, the four-event allocation and the cost table are what that stage starts from, with the inventory of 3.9 and the measurements of 3.10. It is not the specification of the functional stage, which is 3.1 to 3.11, and no Stage 3 code waits on its review. Where it says "must" it states an obligation of the hardening stage.

The input is the reduced ideal and its norm form from §2.4.3. An invocation
must accept both parities of its norm. A successful output supplies the
equivalent ideals and the endomorphism data for the translation, with the
square-root-chain theta postcondition (odd `d1`). For selected exponent
`t` and a secret bit `b` equal to one for a transformed output and zero
otherwise, require `Norm(I₁) + Norm(I₂) = 2^(t − b)`. Stage 4 receives
the corresponding `t − b` chain length under a mask.
[Pinned witness test](https://github.com/mariascrs/PRISM_v2/blob/87fad7da5f12f79112521677f4f5530672afe9ba/src/quaternion/ref/generic/test/qlapoti.c#L764-L769)
Stage 4 must consume both cases on one public
schedule. Native schedules use exponent `e`. The reference's witnesses were
produced at `e − 2` and are checked at that exponent; nothing is replayed
(R8, 2026-12-24).

#### 3.12.1 Fixed work and failure accounting — INPUT TO HARDENING (G4), ruled 2026-12-24

Use the two-stage Qlapoti search of the experiment. Draw a public count of
generators, compact valid generators obliviously, and visit the same public
block of prime multipliers for each retained generator. Sieve all slots
before compacting survivors into the fixed expensive-stage capacity. Each
expensive slot performs stripping, primality testing, Cornacchia and the
theta check. Mask dummy slots and select the first valid witness. Capacity,
iteration bounds and memory addresses depend only on the parameter set.
Candidate coordinates, occupancy, parity, success position and the
transformation bit stay secret. Keep intermediates in owned, zeroizing secret
types. Exhaustion returns one failure after the complete schedule.

For review, allocate four disjoint first-failure events per invocation. Give
each an upper bound of 2⁻⁶⁶. Their sum is 2⁻⁶⁴. The figures are proposed
obligations. The experiment did not establish them.

| First failed condition (hardening input, 2026-12-24) | Evidence needed at each set |
| --- | --- |
| Input falls outside the supported small-norm envelope | Bound the mass under key generation and the distribution induced by signing with an accepted key. An entire key class can lie outside the envelope. |
| The generator pool supplies too few usable generators | Lower-bound conditional generator validity, including composite even norms with small factors, and bound the tail at the chosen draw cap. |
| No eligible witness among the multiplier blocks | Bound joint failure under a shared ideal and within-generator correlations. Include the theta mask and primality-test error in the analysis. |
| A witness is lost to compaction or an arithmetic iteration cap | Bound survivor overflow and truncation, including nearest-plane and Cornacchia bounds. Prove that every returned witness satisfies the algebraic postconditions. |

Write `K` and `S` for the public maxima of norm-equation invocations per
key generation and per signature, including retries. For one key generation
and `m` signatures the contribution is at most
`min(1, (K + m·S)·2⁻⁶⁴)` if each invocation satisfies the bound conditional
on the allowed history. With one translation each and no retries, one
key/sign pair therefore costs at most 2⁻⁶³ in the budget. The pinned key generator may call the
translation once per attempt in an uncapped loop. The Section 5 exporter
allows at most 16 translation attempts per signature, each with one
norm-equation call. Its 64 sampling draws precede translation. A native
design using one invocation for each operation would need a public cap
and a defined exhaustion outcome at its caller.
[Pinned key generation](https://github.com/mariascrs/PRISM_v2/blob/87fad7da5f12f79112521677f4f5530672afe9ba/src/signature/ref/lvlx/keygen.c#L29-L41)
· [Section 5 exporter](../scripts/c/export_s5_vectors.c#L429-L442)

Other keygen and
signer failure sources require their own allocation. If a proof instead
excludes a set of bad keys of mass δ, charge δ once per generated key, then
apply the conditional bounds on the remaining keys. Measure repeated
signatures on the same keys and adversarially selected supported messages.
A marginal fit on independent ideals cannot certify these conditional tails.

#### 3.12.2 Cost and the hardening review — INPUT TO HARDENING (G4), ruled 2026-12-24

Modelled work is in millions of the experiment's units. Factors use the
mean reference work at `e − 2` for that set. The 99.9% schedule gives a cost
comparison. The 2⁻⁶⁴ schedule is the starting point for sizing and must be
recomputed against the joint allocation above.

| Set (modelled, hardening input, 2026-12-24) | Work, 99.9% | Factor | Work, 2⁻⁶⁴ | Factor | Multiplier slots | Expensive slots |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| P248 | 3.5 | 11.1 | 20.2 | 64.5 | 12,544 | 3,229 |
| P324 | 5.1 | 10.0 | 29.3 | 57.5 | 16,288 | 4,152 |
| P376 | 25.4 | 34.6 | 145 | 198 | 91,392 | 18,994 |
| P500 | 19.5 | 15.5 | 112 | 88.6 | 53,312 | 12,400 |
| P664 | 24.2 | 11.4 | 139 | 65.4 | 51,648 | 12,325 |

At P500 the model draws 28,538 generators for 833 blocks of 64 multipliers.
The pinned reference uses a 20,000-multiple bound with up to 20 times that
many passes and uncapped inner searches (§1 item 26). Compare observed
reference work at its three sets, and report extrapolations at P324 and
P664 separately. The odd-norm Qlapoty comparison excludes stuck first
loops. Its adoption requires a bounded equivalence map for every accepted
input. [Five-set model and assumptions](https://github.com/Shekyl-Foundation/shekyl-prism/blob/53e2eb4fdd772ff8a53708ba60314c3dabea9d05/research/qlapoti-redesign/REPORT.md)

Independent review must check the input distribution, witness contract,
invocation counts, cap allocation and model assumptions before the hardened
implementation. O29 remains open for justified distributional bounds and
measured work on all five sets. Subsequent hardening evidence must include
both parities, transformed outputs, exhaustion and cross-set native
verification. "Pinned byte replay" stood here until 2026-12-24 and was
dropped by R8.
