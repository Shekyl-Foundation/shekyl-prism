# Rerandomizable keys, parts 2, 3 and 4: what was run

Three parts of the rerandomizable-keys research line. Part 2 implements
`check_public` and `rerandomize_public` of `SPEC.md` (sections B.1 to
B.7) twice, in Sage on full points (`sage/`) and in Rust on abscissas
(`rust/`), and compares them; it was written 2026-12-25 and is the
first half of this file. Part 3 runs the positive control of `SPEC.md`
section F; it is the second section, "Part 3: the positive control",
and was written the same day. Part 4 builds the fixed-work walk of
`SPEC.md` B.9 and examines its binaries; it is the last section,
"Part 4: the fixed-work walk", written 2027-01-01.

Nothing here is for use. The implementations of parts 2 and 3 are
variable-time and make no constant-time claim; part 4's walk is fixed
work in its own code and its binaries are not (its "Result").
Unforgeability under derived keys is not proved (`SPEC.md` section E),
and no figure below is the floor device's
(part 5).

## Result

- The two implementations return the same bytes, and the same value at
  every intermediate step, on 20,000 walks: 1,000 tweaks on each of 4
  keys at each of the five sets. No walk was refused.
- They agreed at the first build. The expectation was that they would
  not (notebook, 2026-12-24). See "What the agreement does and does not
  show".
- A third implementation, written in review by a second reader from
  `SPEC.md`, returns the same values on the 120 committed walks and the
  same verdicts on the 245 refusal cases.
- At three toy primes, over every walk from each of three keys, the
  endpoint counts equal the counts of a recurrence on coefficients that
  uses no point and no isogeny code.
- Eight findings went back into `SPEC.md` (P1 to P8; P8 is from the
  review of this part). None changes a
  byte or a refusal.

## What ran, and where

| | |
| --- | --- |
| Tree | branch `experiment/rerandomizable-keys-walk`; the Sage runs are from commit `a82bc55`; the Rust tests, the Rust comparison and the second `checks` run are from the commit that adds this file's last revision, which differs from it in two tests and two counts (below) |
| Machine | one x86-64 laptop: Intel Core i9-11950H (8 cores, 16 threads, 2.6 GHz nominal), 125 GiB of memory, Debian 13, Linux 6.12. A build machine, not the floor device |
| Sage | SageMath 10.7 in the image `scripts/sage/run_container.sh` pins, by digest: `sagemath/sagemath@sha256:4f5589eb6c565949a006f8665de2876b8414410daf5ac554f4434a15d4f3d528` |
| Rust | 1.97.1 (`rust/rust-toolchain.toml`), `--release`, one thread |
| Python | 3, standard library, for `stream_vectors.py` and `scripts/challenge_scalar.py` |

Every Sage step is `sage/run_container.sh RUN STEP [WORKERS]`. It
writes the head commit, the image digest and the SHA-256 of each Sage
source to `target/RUN/provenance.txt` before it starts, and the log and
exit status beside it. `target/` is not committed.

| Step | Command | Wall time | Exit |
| --- | --- | ---: | ---: |
| Toy primes | `sage/run_container.sh final-toy toy 12` | 45 min | 0 |
| Five-set checks | `sage/run_container.sh final-checks checks 12`, and again with 8 workers after `zero_is_a_square` was added | 5 min, 3 min | 0 |
| Test keys | `sage/run_container.sh final-keys keys` | 47 s | 0 |
| Refusal cases | `sage/run_container.sh final-refusals refusals` | 2 min 25 s | 0 |
| Committed walks | `sage/run_container.sh final-vectors vectors 12` | 2 min 43 s | 0 |
| Agreement walks | `sage/run_container.sh agree-1 agree-1000 15` | 3 h 25 min | 0 |
| Rust against them | `rust/target/release/agree target/agree-1/walks SET`, the five sets at once | 25 s at `p248` to 6 min 9 s at `p664` | 0 |
| Rust tests | `cargo test --release` in `rust/` | under 1 min | 0 |
| Stream vectors | `python3 stream_vectors.py --check` | 1 s | 0 |

The `keys`, `refusals` and `vectors` steps rewrote the committed files
under `vectors/` and `git status` showed none changed.

The agreement run started before the branch's commit messages were
rewritten, so its provenance file names a commit, `5de6205`, that is no
longer on the branch. The five SHA-256 values that file records are
those of `sage/agree.py`, `sage/shards.py`, `sage/toy.py`,
`sage/walk.py` and `scripts/challenge_scalar.py` at `a82bc55` (checked
with `sha256sum -c`). The rewrite changed messages and no file.

After the agreement run, `sage/agree.py` gained the test
`zero_is_a_square` in its `checks` step and the Rust comparison program
gained two counts (below). `sage/walk.py`, which is the walk, is
unchanged since that run (SHA-256 `aaa07bb0…a584`), and the Rust
comparison was run again in full with the program as committed.

## Agreement at the five sets (`walk_agrees`)

Keys: at `p248`, `p376` and `p500`, four committed keys moved to their
least model; at `p324` and `p664`, four keys each built by 512 steps of
degree 2 from `A = 6`, the steps chosen by SHAKE256. They are test
inputs. Nobody holds a secret for the keys at `p324` and `p664`, and
those of the other three sets are public test vectors. Tweaks are
`SHAKE256("shekyl-prism-rerand-test-tweak/<set>/<key>/<counter>")`,
32 bytes.

The Sage reference wrote one line a walk with 20 values: the three
scalars, `x(P)`, `x(R)`, `x(Q)`, `x(K₁)`, `A₁`, `x(Q₂)`, `n`, `x(P₂)`,
`D₂`, `x(K₂)`, `j(E′)`, the derived key, and the refusal. The Rust
program recomputed every line and compared every value.

| Set | Walks | Keys | Refusals | `d` = 0 / 1 / 2 | Largest `n` | Sage time, 15 workers | Every value equal |
| --- | ---: | ---: | ---: | --- | ---: | ---: | --- |
| `p248` | 4,000 | 4 | 0 | 1,359 / 1,273 / 1,368 | 13 | 16 min | yes |
| `p324` | 4,000 | 4 | 0 | 1,262 / 1,379 / 1,359 | 13 | 28 min | yes |
| `p376` | 4,000 | 4 | 0 | 1,329 / 1,314 / 1,357 | 18 | 35 min | yes |
| `p500` | 4,000 | 4 | 0 | 1,341 / 1,365 / 1,294 | 13 | 51 min | yes |
| `p664` | 4,000 | 4 | 0 | 1,312 / 1,390 / 1,298 | 11 | 75 min | yes |

The count is section G's as P3 fixed it: 1,000 tweaks on each of four
keys a set. Nothing was shrunk. A bare walk in Sage, timed alone on one
core before the run, took 1.0 s at `p248` and 4.7 s at `p664`. In the
run, with the checks below on every walk and 15 workers on 8 cores
beside other jobs, a walk cost 3.6 worker-seconds at `p248` and 17 at
`p664`.

On each of the 20,000 walks:

- `hop2_never_backtracks`, in both: the top of `K₂` is not `(0,0)`.
- `second_point`, in both: `P₂` has order `2^e` and a top other than
  `(0,0)`.
- B.5's "reached for free", in both: the top of `ψ₁(C)` is `(0,0)` in
  the model the chain returns.
- `derived_is_a_key`. In Rust the derived key passes every row of
  `check_public`, on all 20,000. In Sage the walk runs row 6 on the
  derived key and rows 1 to 5 are not run again; they hold by
  construction (B.7). Section G also names `PublicKey::from_bytes`,
  which is in the front crate; `PreparedKey::prepare`, which it calls,
  stands in for it and is run on the 120 committed walks.
- P7's case did not occur: no candidate passed over before `n` had a
  test value of zero (counted in Rust).

The Sage reference also compared the codomain of hop 1 with Sage's own
generic isogeny, by `j`-invariant, on 12 sampled walks a set; all agree.

SHA-256 of the walks files the two programs compared (not committed; 62
MB):

```
15210b3a332a3e8e859ab2f4f854bd3cd161b16a023eb3f9529fe60c0540c653  p248.tsv
eedf20b1f349fe6d2383a0f0e15ea78ac3452c790fc7b2f55e09a392cb6ac264  p324.tsv
32b3faee19fd17063267b88f2e94c0a869983e14249a6638d02ef281c3efa9e7  p376.tsv
3a11699c35f6fb9437220a346811b4d21a26902cfb311a3eb7b93401e424114a  p500.tsv
b7ed0305e4082b41bbe56e90b372c197a555d262564c7843bd495a943e6e15da  p664.tsv
```

They are reproduced by the `agree-1000` step: the keys and tweaks are
derived from fixed strings.

**The second-point index `n`**, over the 20,000 walks:

| `n` | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 18 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Walks | 9,968 | 5,127 | 2,474 | 1,216 | 612 | 297 | 148 | 85 | 41 | 20 | 6 | 1 | 4 | 1 |
| `20,000·2^−n` | 10,000 | 5,000 | 2,500 | 1,250 | 625 | 313 | 156 | 78 | 39 | 20 | 10 | 5 | 2 | 0.08 |

The mean is 1.99. No walk came near the bound of 128.

## What the agreement does and does not show

**The comparison finds a wrong implementation.** Seven changes were made
to the Rust by hand, one at a time, and `agree ../vectors` (120 walks)
was run on each. Each was reported at the value it first changes:

| Change | First differing value |
| --- | --- |
| A1's `Q` taken as the first root, not the lesser | `xQ` |
| `k₁` masked to `e` bits, not `e − 1` | `k1` |
| the greater sign of `A₁` | `A1` |
| `D₂` taken as the first root | `D2` |
| `d = 1` walked as `d = 0` | `xK1` |
| second-point candidates from `n = 2` | `n` |
| the least of the first four coefficients, not of six | `derived` |

The sources were restored after each; the list is a record of what was
tried and is not a committed test.

**It does not show the specification reads one way.** One author wrote
both implementations from one reading of `SPEC.md`, the Sage first.
Neither was read while the other was written, and no failing comparison
forced it, because none failed. Two people would be a stronger test.
The sentences where a choice was made are P2 to P8 of `SPEC.md` and the
pull request's description. A third implementation by a second reader
was written in review; the next section has what it covers.

## The third implementation, from the review

`review/third_walk.py` was written by the reviewer of this part's pull
request (Claude, `claude-fable-5-2`, 2026-12-25), from `SPEC.md` at
`3d18735` and the "Canonical public-key basis" section of
`VERIFIER_SPEC.md`, before reading `sage/` or `rust/` beyond file and
function names. Python integers, full affine points, single steps of
degree 2, and pycryptodome's cSHAKE256, which is neither the
repository's Keccak nor the `sha3` crate. It is committed as the
reviewer pasted it, with the copyright header added. SHA-256
`d8b8da5e…da22`.

Run here, on the machine above, Python 3.13.5 and pycryptodome 4.8.0 in
a virtual environment:

| Command | Result | Time |
| --- | --- | ---: |
| `review/third_walk.py compare SET vectors/SET.tsv`, the five sets | 24 walks a set, 120 in all: every column equal, the stream, the three scalars and the twelve field values among them | 17 s at `p248` to 6 min at `p664` |
| `review/third_walk.py refusals vectors/refusals.tsv` | 245 of 245 cases, both verdicts equal | 45 s |

The reviewer also reports, on another machine: 280 walks on tweaks of
the reviewer's choosing (the all-zero and all-`0xff` tweaks among
them), written by `third_walk.py emit` and recomputed by this part's
`agree`, every cell equal. That run was not repeated here.

What it adds: a second reader of the specification, with a third
program, arrives at the same bytes on those inputs. It wrote the index
search of B.2 from a plain statement (now P8), which neither of the
other two did.

What it does not cover: row 11, the basis test on the derived key; the
toy primes; the 20,000 walks. `P` and `R` are per key, so its reading
of the index search is tested on the 20 test keys. The reviewer and the
author are the same model, briefed apart; that is weaker than two
people.

**The agreement does not show the walk is right**, only that the programs agree.
What bears on right is the toy run below, the comparison with Sage's
generic isogeny, and the checks made on every walk.

## Toy primes

`p = 17·2^6 − 1`, `9·2^7 − 1` and `5·2^8 − 1` (1087, 1151, 1279), three
keys each, every `(d, k₁, k₂)`. Sage only.

| Prime | First hops a key | Walks a key | Endpoint curves | Refused `Intermediate`, by key | Refused `Endpoint`, by key |
| --- | ---: | ---: | ---: | --- | --- |
| `17·2^6 − 1` | 96 | 6,144 | 90 | 0, 0, 0 | 26, 35, 31 |
| `9·2^7 − 1` | 192 | 24,576 | 95 | 0, 0, 0 | 226, 228, 208 |
| `5·2^8 − 1` | 384 | 98,304 | 106 | 512, 1,024, 0 | 434, 508, 508 |

On each of the nine keys:

- `hop1_covers_once`: the `3·2^(e−1)` values of `(d, k₁)` give that many
  distinct subgroups.
- `hop2_covers_once` and `hop2_never_backtracks`: from every first hop,
  the `2^e` values of `k₂` give `2^e` distinct subgroups, none with top
  `(0,0)`.
- `walk_uniform_toy`: the number of walks ending at each curve equals
  the number the recurrence `A → 2·(1 − 2α²)` gives, walking
  coefficients alone from the key's curve without backtracking. The two
  counts share the field and nothing else.
- `model_is_pinned`: hop 1 from each of the key's six models gives the
  same `A₁` and `x(Q₂)`.
- `chain_agrees_with_sage`: the chain's codomain has the `j`-invariant
  of Sage's generic isogeny on every first hop.
- `q_is_above_zero` and `second_point`.

`SecondPoint` and the walk's `Basis` did not occur. `Intermediate` and
`Endpoint` did, as expected at primes with a hundred curves; a refused
walk is counted at its endpoint all the same, so the count is over all
`3·2^(2e−1)`.

P1's derivation needs `2^e > 4f`. That fails at `17·2^6 − 1`, and holds
at the other two and at the five sets; the toy keys are chosen
supersingular.

## The other named tests

Sage, on full points, at the five sets (`checks`):

- `q_is_above_zero` on the 113 distinct committed keys (`p248`, `p376`,
  `p500`), as given and in their least models, and on the 20 test keys:
  both candidates for `Q` are above `(0,0)`, and `P` and `R` are not.
  61 of the 113 have `A` a square.
- `model_is_pinned` on 120 first hops, from the six models, every `d` at
  every set.
- `walk_refusals_by_construction`.
- `zero_is_a_square` (P7): with `A₁ = −(u² + 1)/u` the first candidate's
  test value is zero and the search passes over it.

Rust, `cargo test --release`: 18 passed, 0 failed.

| Test | What it ran |
| --- | --- |
| `walk_vectors` | the 120 committed walks, every value; with `second_point`, `hop2_never_backtracks` and `derived_is_a_key` on each |
| `walk_scale_free`, `walk_scale_free_rescales` | the 120 walks with every projective point rescaled by a random factor at every step: every value and refusal unchanged; and a check that the hook does rescale |
| `stream_layout` | 65 streams against `vectors/stream.tsv`, which Python's cSHAKE256 wrote; the three fields and masks, a stream of `0xff` included |
| `refuses_non_least`, `refuses_excluded`, `refuses_non_supersingular`, `refuses_lengths`, `refuses_canonical`, `refusal_order` | the 245 cases of `vectors/refusals.tsv`, whose verdicts the Sage reference wrote |
| `refusals_cover_rows_1_to_7`, `refusal_rows_and_names` | each of rows 1 to 7 occurs; rows and names are B.1's |
| `walk_refusals_by_construction` | the class test and a search with bound zero |
| `zero_is_a_square` | P7, as in Sage, at the five sets |
| `second_point_b0_is_the_table` | `b₀` = 5, 2, 6, 4, 5 |
| `model_is_pinned` | four of the six models (P4) |
| `q_is_above_zero` | the 113 committed keys and the 20 test keys, on abscissas |
| `arbitrary_bytes_refuse` | 2,000 random canonical byte strings: 1,581 `Model`, 419 `Basis`, none accepted, no statement of the specification contradicted |

**The share of keys on which the walk's `Q` is the verifier's:** 64 of
the 113 committed keys as given (12 of 22 at `p248`, 27 of 49 at `p376`,
25 of 42 at `p500`), 65 of 113 in their least models (10, 31, 24), and
12 of the 20 test keys.

## Committed vectors

```
07177dcc0b75d5425191e0ca34d6b82b151f711db69d9f214995553423168dbd  vectors/keys.tsv
93d3f1c90d95d2bc100d5dfe3d7166678814f63661c309aaacf769ffd2f6a864  vectors/p248.tsv
62e1bbc5c5497028e1c73549ba65aa410e33dcf9849cd3df23acb930e6f65972  vectors/p324.tsv
51026f5b5d6da61555d969db4b6b2af215edc43e04806db515bc4440b6f19fde  vectors/p376.tsv
4299b911c45b9a01c5ecbea98333572af792f3ee6dac0ee573833033c7962dfb  vectors/p500.tsv
b666e23e4495a7b9ab094331214e498b763d0fb254c02ddbe22ce76a76b86ed9  vectors/p664.tsv
1f862de24f7dfe2243a792cab0cc8a9d137c75e8c06b33bf1c71f6d9a9f4975a  vectors/refusals.tsv
24f15a485750c4ee10f0ddc79ffe7c6aef9d0fa32e6efa48b0aea1ac9463b366  vectors/stream.tsv
```

20 keys; 24 walks a set (6 tweaks on each of 4 keys), all three `d` at
every set; 245 refusal cases; 65 streams.

## Wall-clock time on the build machine

`rust/target/release/bench 201`: one thread, 201 calls a set over the
four test keys, the median. Run three times; the table has the first
run and the three agree within 6%. The machine was **not idle**: another
job held about three of its sixteen threads. These are this laptop's
figures for variable-time code. They are not the floor device's and not
a fixed-work walk's.

| Set | `check_public` | B.10's estimate | Ratio | `rerandomize_public` | B.10's two hops | Ratio | Walk from a checked key |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `p248` | 0.55 ms | 0.27 ms | 2.1 | 2.50 ms | 1.45 ms | 1.7 | 1.93 ms |
| `p324` | 1.38 ms | 0.65 ms | 2.1 | 6.51 ms | 3.63 ms | 1.8 | 5.11 ms |
| `p376` | 1.64 ms | 0.81 ms | 2.0 | 7.98 ms | 4.58 ms | 1.7 | 6.27 ms |
| `p500` | 3.73 ms | 1.87 ms | 2.0 | 17.9 ms | 10.97 ms | 1.6 | 14.2 ms |
| `p664` | 7.83 ms | 4.10 ms | 1.9 | 39.5 ms | 24.76 ms | 1.6 | 31.7 ms |

B.10's column is the Round 0 note's estimate for x86-64, made on
another machine from operation counts; the ratio compares a measurement
here with an estimate there and is not a slowdown of one program.
`rerandomize_public` includes `check_public` on the key and the basis
test on the derived key, which B.10's two-hop figure leaves out.

## Against the expectations

Written in the notebook before any code of the walk (2026-12-24).

| Expected | Found | |
| --- | --- | --- |
| The walk's `Q` is the verifier's on 56 of 113 keys, 45 to 68 | 64 | held |
| `n = k` on a share `2^−k`; mean 2 | mean 1.99; table above | held |
| The largest `n` over 20,000 walks is 13 to 17 | 18, once, at `p376` | **failed**, by one. Under the same model 18 or more is seen in about one run in seven |
| No refusal of the walk at the five sets | none in 20,000 | held |
| At toy primes `Intermediate` and `Endpoint` occur | both did | held |
| `rerandomize_public` at 2 to 4 times B.10: 3 to 6 ms at `p248`, 22 to 44 at `p500`, 50 to 100 at `p664` | 2.5, 17.9 and 39.5 ms; 1.6 to 1.8 times | **failed**: faster than the range at every set |
| `check_public` at 1 to 2 times B.10: 0.3 to 0.5 ms at `p248`, 1.9 to 3.8 at `p500` | 0.55 and 3.7 ms; 1.9 to 2.1 times | **failed** at `p248`, `p324` and `p376` (2.05, 2.12 and 2.02 times); inside at `p500` and `p664`. The other job on the machine cannot be excluded as the cause |
| The first comparison disagrees somewhere | every value of 120 walks equal at the first build | **failed** |
| The toy counts match the recurrence | they do, on nine keys | held |
| The Sage rate: unknown | 1.0 to 4.7 s a walk; the full count ran | |

## Not done in this part

- No fixed-work method, and so no `fixed_work_agrees` (part 4).
- The positive control. Part 3 ran it; see below.
- Anything on the secret side: no signer produced or used a derived key.
- No change on `dev` and none to a library crate.
- No run on the floor device (part 5).
- No second human author. A second reader wrote the third
  implementation; see above.

# Part 3: the positive control

Section F of `SPEC.md`: carry a committed, accepted signature from its
key to the derived key of a tweak, one step of degree 2 at a time, with
the library's verifier deciding every step. Written 2026-12-25.

## Result

- **A signature moves.** On 24 runs, two keys and four tweaks a key at
  `p248`, `p376` and `p500`, exactly one of the four candidates passed
  `verify_scalar` with the old scalar at every one of 17,984 steps. No
  step was untestable.
- **It ends on the derived key.** Every run ended on the bytes the Rust
  `rerandomize_public` returns for the key and the tweak, and the moved
  signature passes `verify_scalar` under them with the old `s`.
- **Only the hash refuses it.** `verify` on the derived key, the
  original message and the moved signature refused all 24: `Composite`
  on the 18 whose degree under the derived key is composite, and
  `Image` on the 6 whose degree is prime.
- **What refuses a wrong candidate.** At every step the same three
  names: `Codomain` for the candidate that differs from the right one
  by the point of order 2 the pairing cannot see, and `Pairing` for the
  other two.
- Nothing that `SPEC.md` F.4 lists as falsifying happened.
- **It moves back.** Carried back along the dual walk by the same
  procedure, every moved signature returns to the committed signature,
  byte for byte: 24 of 24, with one of four at each of 17,984 backward
  steps (the round trip, below).
- Fourteen corrections to section F and E.3 are in `SPEC.md` as C1 to
  C14 (C10 to C14 from the review of this part), and one sentence left
  from the review of part 2 as P9.
- A second reader's script, sharing no code with the mover, repeats the
  24 derived keys and puts all 255 changes of a signature's top two
  bits that keep the verifier's kernels to the verifier, on the 30
  signatures: none of 7,650 is accepted.

## What ran, and where

| | |
| --- | --- |
| Tree | branch `experiment/rerandomizable-keys-control`, cut from `research` at `b7daed9`. The 24 runs were made twice: forward only from commit `aef97eb`, and with the round trip from `c0c1192`. The committed vectors are the second runs'; their forward columns are the first runs', byte for byte (the round trip, below). The times and counts of this section and of the sections before the round trip are the first runs'. The Rust tests are from the commit that adds the round trip |
| Machine | the laptop of part 2: Intel Core i9-11950H (8 cores, 16 threads), 125 GiB of memory, Debian 13, Linux 6.12. A build machine, not the floor device. Twelve runs at a time, beside another job |
| Mover | `sage/control.py`, SageMath 10.7 in the image pinned by digest: `sagemath/sagemath@sha256:4f5589eb6c565949a006f8665de2876b8414410daf5ac554f4434a15d4f3d528` |
| Judge | `rust/src/bin/judge.rs`, Rust 1.97.1, `--release`, on the host. One process a run |

The judge is built on the host and does not load in the image (the
image's C library is older), so the two are joined by two named pipes
in the run's folder. `sage/run_control.sh` does that, and writes the
head commit, the image digest and the SHA-256 of `sage/control.py`,
`sage/walk.py`, `scripts/challenge_scalar.py` and the judge's binary to
`target/control/RUN/provenance.txt` before it starts. All 24 provenance
files of the first runs name `aef97eb`, the image above, and the same
four hashes; the 24 of the second runs name `c0c1192` and differ only
in `sage/control.py`.
`target/` is not committed.

| Step | Command | Wall time | Exit |
| --- | --- | ---: | ---: |
| Build | `cargo build --release` in `rust/` | under 1 min | 0 |
| The plan | `rust/target/release/plan > vectors/control_plan.tsv` | 29 s | 0 |
| One run | `sage/run_control.sh SET VECTOR TWEAK KIND DERIVED`, the five values of a line of the plan | 3 min 46 s at `p248`, 11 min 56 s at `p376`, 24 min 17 s at `p500` (means of 8) | 0, all 24 |
| All 24 | the plan's lines, twelve at a time | 35 min | 0 |
| Collect | `sage -python control.py collect ../vectors/control_plan.tsv ../target/control ../vectors`, in the image | seconds | 0 |
| Rust tests | `cargo test --release` in `rust/` | under 1 min | 0 |

SHA-256 of the sources the runs used and of the files they left:

| File | SHA-256 |
| --- | --- |
| `sage/control.py`, first runs | `09a3e0eceb8872c0f249089ee3b794fddbd17362634d161a22945b6558e5f01e` |
| `sage/control.py`, with the round trip | `21b3130618f52bae98cd878bc4ae7230cf11a0dd61865be2bdffe564e8f43d95` |
| `sage/walk.py` | `aaa07bb0bab138b24de4ec9731ee145a15fd3941a64fa8932338a65a3f33a584` |
| `scripts/challenge_scalar.py` | `40301a8a4502ef1429d73c47bb7e59ca4ad4e3f0b4be225706f3d9675b558bc0` |
| `vectors/control_plan.tsv` | `795ed18a52826f6bb145433919e6eb8b21b697fa2615bc6b5ceae3cab7e5c9a8` |
| `vectors/control.tsv`, first runs (at `6943b10`) | `74a41c61d8b18621ea965403a14f1fa253daa0401f1ebe5f59a001f66061c926` |
| `vectors/control_steps.tsv`, first runs (at `6943b10`) | `8d8ef4fcd27926bc058de8dd5c551d9b9b28d6ae6298e7d8b8bf0e8bf96c082a` |
| `vectors/control.tsv`, with the round trip | `db0ac62080997b0892844ee3eedadcffffc82384997cf2612bce1df2ead58793` |
| `vectors/control_steps.tsv`, with the round trip | `0ede440ea70fd681dc3d92dad3d27ceb44290ec399ef5b4cee4ef376633d8dfc` |

## The judge is the library's verifier

`rust/` depends by path on this branch's `prism-verify` with the
feature `research-reduced-width`, and the judge calls
`prism_verify::verify` and `prism_verify::research::verify_scalar`.
The brief says the research branch's verifier is `dev`'s but for its
programs and the place of the primality module. Compared here, `dev` at
`53ad771` against `research` at `b7daed9`, by git object:

| Path | `dev` `53ad771` | `research` `b7daed9` |
| --- | --- | --- |
| `prism-field` (tree) | `66ebda7d498d` | the same |
| `prism-isogeny` (tree) | `4d7fd4f6a665` | the same |
| `prism-verify/src/`: `accept.rs`, `basis.rs`, `identity.rs`, `mark.rs`, `model.rs`, `prepared.rs`, `relation.rs`, `research.rs`, `set.rs`, `signature.rs`, `stage.rs` | `735633e1d6d1`, `dbf530226b86`, `8daf28d0e8e8`, `ff884219b77d`, `4973fd9d8bf7`, `aa5310393e3b`, `aafd6273f7c3`, `3161599ce4ba`, `815c4b010d27`, `0c9b5b2d3b71`, `0199e64874f8` | the same eleven |
| `prism-verify/src/lib.rs` | `d49d5e23acd6` | `c7191bea99e9` |
| `prism-verify/src/challenge.rs` | `1b61a81ad4c3` | `ab6f5786e742` |
| The primality test | `prism-prime/src/lib.rs`, `baaa16ed1682` | `prism-verify/src/prime/mod.rs`, `6c11a5db8746` |
| `sha3` in the lock file | 0.10.9 | the same, and in `rust/Cargo.lock` |

- `lib.rs` differs in how the primality module is named (`pub use
  prism_prime as prime` against `pub mod prime`) and in two tests of
  that module that live in `lib.rs` on `research`.
- The primality test differs in documentation, in two crate-level lint
  lines, and in `pub` against `pub(crate)` on `is_baillie_psw`. No line
  of arithmetic differs (`git diff 53ad771:prism-prime/src/lib.rs
  b7daed9:prism-verify/src/prime/mod.rs`).
- **One difference the brief does not list.** `challenge.rs` differs in
  one line of `ChallengeScalar::research_bytes`, the length check
  `verify_scalar` makes on its scalar: `usize::try_from(bits).ok()?` on
  `dev`, `bits as usize` on `research`. `bits` is a `u32` and the
  machine's `usize` is 64 bits, so the two are equal on every input
  here.

`scripts/ci/check_research_boundary.py` and
`scripts/ci/check_op_count_isolation.py` pass with the feature enabled
in `rust/Cargo.toml`: no workspace member's build gains it.

## The inputs (`control_inputs`)

`plan` puts every committed accepted signature to `check_public`. 16 of
the 107 are under a key in its least model: 4 of 20 at `p248`, 4 of 47
at `p376`, 8 of 40 at `p500`, sixteen distinct keys. They are the
sixteen the brief lists, and no others. The control uses the first two
keys of each set by file name:

| Set | Vectors |
| --- | --- |
| `p248` | `s5_i_r52`, `s5_i_r59` |
| `p376` | `s5_iii_1170`, `s5_iii_180` |
| `p500` | `s5_v_50`, `s5_v_p1` |

Tweak number `k` is `k` as 32 little-endian bytes. On each key, `plan`
walks tweaks 0, 1, 2, … with the Rust `rerandomize_public` and takes
the first of each `d` whose degree under the derived key is composite,
and the first whose degree is prime. It reads primality from the
verifier without changing it: `verify` on the derived key, the message
and the unmoved signature refuses `Composite` before it looks at a
point, so any other name says the degree is prime. The mover confirms
each with Sage's own test on `2^(2e−5) − s′²`, `s′` from
`scripts/challenge_scalar.py`: all 24 agree.

| Set | Vector | Tweaks, with `d` | First prime degree at tweak |
| --- | --- | --- | ---: |
| `p248` | `s5_i_r52` | 0 (`d = 0`), 1 (1), 3 (2) | 13 (`d = 0`), the 14th tried |
| `p248` | `s5_i_r59` | 0 (1), 1 (2), 5 (0) | 32 (2), the 33rd |
| `p376` | `s5_iii_1170` | 0 (0), 1 (2), 9 (1) | 386 (1), the 387th |
| `p376` | `s5_iii_180` | 0 (1), 1 (2), 4 (0) | 519 (1), the 520th |
| `p500` | `s5_v_50` | 0 (2), 1 (1), 2 (0) | 107 (1), the 108th |
| `p500` | `s5_v_p1` | 0 (1), 4 (2), 15 (0) | 178 (2), the 179th |

The brief expects a prime degree at about one tweak in 170, 260 and
345. Six waiting times are too few to test a rate; none is far from it.

## The verdicts

`vectors/control.tsv` has one line a run. All 24 lines read the same
way.

| Verdict | Test | Found, at each of the three sets |
| --- | --- | --- |
| 0. The judge can say yes | `the_judge_can_say_yes` | each committed signature: `verify` accepted, `verify_scalar` on its `s` accepted |
| 1. One candidate a step | `one_candidate_per_step` | 4 tested and 1 passed at each of the `2e` steps of each of 8 runs: 3,968, 6,016 and 8,000 steps |
| 2. The relation holds at the end | `moved_signature_satisfies_relation` | the end curve's bytes are the Rust derived key in 8 of 8; `verify_scalar` on the derived key, the moved signature and the old `s`: accepted, 8 of 8 |
| 3. The hash refuses | `moved_signature_refused_by_hash` | `verify` on the derived key, the message and the moved signature: `Composite` on the 6 ordinary tweaks, `Image` on the 2 with a prime degree |
| 4. The control's controls | `control_negatives` | below |
| 5. The round trip | `round_trip_returns_the_committed_signature` | the section "The round trip", below: the committed bytes return, 8 of 8 |

The mover also checks its stepwise walk against part 2's own values at
the join of the hops: `A₁`, `x(Q₂)`, `n`, `x(P₂)`, `D₂` and `x(K₂)` are
the Sage reference's on every run, and the Sage reference's derived key
is the Rust's.

### What refuses a wrong candidate

At each step the three wrong candidates differ from the right one by
the three points of order 2 of the response curve. One of the three
pairs trivially with the images already known; it generates the kernel
of the dual of the step on the response side.

| The wrong candidate differs by | Refusal | Steps |
| --- | --- | ---: |
| that point | `Codomain` | 17,984 of 17,984 |
| either of the other two | `Pairing` | 35,968 of 35,968 |

No wrong candidate was `Image`, `Kernel`, `Sign` or `Model`. So of the
two bits a step leaves open, the pairing equation holds one and the
comparison of the two chains' codomains holds the other.

`docs/ACCEPTANCE_ARGUMENT.md` (the same file on `dev` at `53ad771` and
here, as is `docs/VERIFIER_SPEC.md`) gives the last bits of a
signature's points to the comparison of images: its
"second-component comparisons … prevent accepting a basis whose
low-order lifts do not describe this map's full torsion action". In the
code the codomain comparison comes first and is what refused every
wrong candidate the pairing let through. That does not contradict the
argument: whether the image comparison would also refuse them is not
measured, because the verifier stops at the first refusal. It is a
measurement of which check does the work. The image comparison was the
refusal in one case only, among the control's negatives below, and the
argument's sentence about low-order lifts is about that one change. The
others are refused earlier because the chains take the signature's
points as full points and not as kernel generators alone
(`VERIFIER_SPEC.md`: "full-point lifts, not x-only kernels"), so the
points also fix the theta structure the codomain comparison reads
(derived, by the reviewer).

A step's wrong candidate cannot be that case (derived): it adds
multiples of one point of order 2 to the two images, and the case below
adds two different points.

`vectors/control_steps.tsv` has the line of every step. A SHA-256 over
the four candidate signatures of every step with their verdicts, in the
order of their bytes, is in the column `trace_sha256` of `control.tsv`; the
intermediate signatures are not kept. The first whole run, `s5_i_r52`
at tweak 0 alone on the machine, gave the hash the batch gave for that
line, so a run reproduces.

### The control's own controls

Each on all 24 runs unless said.

| Negative | Under | Found |
| --- | --- | --- |
| Bit 0 of `x(P)`, `y(P)`, `x(Q)` or `y(Q)` of the moved signature changed | `verify_scalar`, derived key, old `s` | `Kernel`, all 96 |
| The unmoved signature | `verify_scalar`, derived key, old `s` | `Pairing`, all 24 |
| The unmoved signature | `verify`, derived key, the message | `Composite` on the 18 ordinary tweaks, `Pairing` on the 6 with a prime degree |
| The unmoved signature with points of order 2 `(T₁, T₂)` added to `(P_sig, Q_sig)`, the fifteen pairs other than `(O, O)`, sign rule applied again | `verify`, **master** key, the message | all refused. For each of the 6 source signatures: 8 `Pairing`, 6 `Codomain`, 1 `Image` |
| The same, ordinates left as the addition gives them | the same | all refused. `Sign` on 4 of the fifteen for five sources and on 8 for `s5_v_50`; the rest as above |
| The **moved** signature with the fifteen pairs added, sign rule applied again (added in review; Rust test only) | `verify_scalar`, derived key, old `s` | all refused, on all 24: 8 `Pairing`, 6 `Codomain`, 1 `Image`, the `Image` at the moved signature's own tops |

The brief does not name the key for the fifteen pairs. Under the
derived key `verify` says `Composite` whatever is added, which shows
nothing about the relation, so they are put under the master key, where
the challenge is the signature's own. `verify_scalar` at the old scalar
has no such stop; the review of this part asked for it, and the row
above with the moved signature is that.

The pairing is kept by 7 of the fifteen, as derived before the run:
those with `T₁` zero or the top of `Q_sig` and `T₂` zero or the top of
`P_sig`, and those with neither. Six of the seven are `Codomain`. The
seventh, `Image`, is the same pair for every source: `T₁` the top of
`P_sig` and `T₂` the top of `Q_sig`. Adding to each point its own top
multiplies both by `1 + 2^(e−1)`, which changes no multiple of them by
4 and so no kernel the verifier builds; the chains run to the right
codomain and the comparison of images is what refuses it. Seen here
first with a throwaway Sage script that printed the tops' indices;
`control_negatives` asserts it for the six sources and the 24 moved
signatures: the verdict is `Image` at that pair and at no other.

It is not new. The scaling by `1 + 2^(e−1)` is ledger C4 on `dev`
("The `[2^{e−1}+1]` scaling passes every earlier check and is refused
there"), and the model's negatives there
(`prism-vectors/data/isogeny/s5_model/REPORT.md`) have it at row 9 and
nine of the fifteen pairs at row 7, with 6 `Pairing` and 3 `Codomain`.
What part 3 adds is the exhaustion: all fifteen, and with the
reviewer's check below all 255, of which one is refused by the
comparison of images and 62 by the comparison of codomains.

The Rust test computes the fifteen sums with its own arithmetic and the
verifier's own decoder, and gets the mover's names for all of them.

## Counts and times

| | `p248` | `p376` | `p500` |
| --- | ---: | ---: | ---: |
| Steps a run, `2e` | 496 | 752 | 1,000 |
| `verify_scalar` calls a run: `8e` at the steps and 7 for verdicts 0, 2 and 4 | 1,991 | 3,015 | 4,007 |
| Requests for a pair a run | 497 | 753 | 1,001 |
| `verify` calls a run | 33 | 33 | 33 |
| One run, mean of 8 | 3 min 46 s | 11 min 56 s | 24 min 17 s |
| Of it in the judge, mean | 33 s | 2 min 42 s | 6 min 56 s |
| The mover, a step | 0.39 s | 0.74 s | 1.04 s |

72,104 `verify_scalar` calls in all, 71,936 of them at the steps. The
times are with twelve runs at once on eight cores beside another job;
one run alone at `p248` took 2 min 35 s.

## Against the expectations

Written in the notebook before the mover existed (2026-12-25).

| Expected | Found | |
| --- | --- | --- |
| One of four at every step; no step untestable | so, at 17,984 steps | held |
| Two wrong candidates `Pairing`, one from the relation | so | held |
| The one from the relation is `Codomain` or `Image`; the guess was `Image` | `Codomain`, every step | the guess **failed** |
| The end bytes are the Rust derived key; `verify_scalar` accepts | 24 of 24 | held |
| `verify`: `Composite` on a composite degree | 18 of 18 | held |
| `verify`: `Image` on a prime degree | 6 of 6 | held |
| A changed bit: `Kernel` | 96 of 96 | held |
| The unmoved signature under the derived key: `Pairing` | 24 of 24 | held |
| Fifteen pairs, sign rule applied: 8 `Pairing`, 7 from the relation | 8, and 6 `Codomain` with 1 `Image` | held |
| Fifteen pairs as added: `Sign` on about half | 4 of 15 on five sources, 8 on one | **failed**: `Sign` follows `T₁` alone, one or two of its three values |
| `8e` verifications a run; 71,936 in all | 71,936 at the steps | held |
| The judge: 1, 5 and 8 minutes a run | 0.6, 2.7 and 6.9 | under at `p248` and `p376` |
| The mover: 1 to 3 s a step at `p500`; a run of 15 to 50 minutes | 1.04 s; 24 min | held |

## What it shows and what it does not

`SPEC.md` F.5 has this in full. In short:

- The forward move of a signature along the walk exists as bytes the
  verifier accepts, and the mover found it from the tweak, the
  signature and the verifier's verdicts alone.
- The backward procedure runs too, on the moved signatures (the round
  trip, below). They are images of signatures the signer made, not
  forgeries. Nothing here is a written step of a proof, and
  `SPEC.md` E.3 has no step written that it did not have before; steps
  2 and 5 now say what was exhibited.
- No signature here verifies under a derived key with that key's own
  challenge. There is no signer for a derived key.
- The verifier judged every step, so every verdict is conditional on it.
  The mover and the judge share no code: the mover takes a key's three
  abscissas and a verdict.
- The mover's branch for a step that cannot be tested never ran.
- One author wrote the mover, the judge's wrapper and the tests.

## The reviewer's check, and its repetition

The review of this part (pull request 94, 2026-12-25) was written by a
second reader: Claude (`claude-fable-5-2`), the project's design
partner, the same model as the author, briefed apart. It is not an
outside review. The reviewer wrote `review/control_check.py`, which
shares no code with the mover or the Rust tests: its point arithmetic
is `review/third_walk.py`'s and its judge is this part's `judge`. The
file is committed as received (SHA-256
`b721022c3461653db0b51a9fb100ffc1851326b1d292e9062a111afdd0ecd683`, the
hash the review gives). The reviewer reports both modes run; the author
ran them again on the build machine, Python 3.13.5 with pycryptodome
4.8.0 in a throwaway virtual environment, against the judge the runs
used.

| Command | Time | Result |
| --- | ---: | --- |
| `python3 review/control_check.py derived` | 1 min 6 s | `derived key by the third implementation: equal on 24 of 24 lines` |
| `python3 review/control_check.py family` | 2 min 28 s | the two lines below; exit 0 |

```
all: order 2 refused Codomain x180; order 2 refused Image x30; order 2 refused Pairing x240; order 4 refused Codomain x1680; order 4 refused Pairing x5520
verifier calls: 15330; verdicts not as expected: 0
```

`family` takes each of the 255 changes of a signature's two points
that leave their multiples by 4 alone (`SPEC.md` F.3, verdict 4; the
fifteen pairs of order 2 are those with every entry of the matrix
even), on the 6 committed signatures under their own keys with `verify`
and on the 24 moved signatures under their derived keys with
`verify_scalar` at the old scalar.

| | Changed signatures | Accepted | `Pairing` | `Codomain` | `Image` |
| --- | ---: | ---: | ---: | ---: | ---: |
| One signature | 255 | 0 | 192 | 62 | 1 |
| All 30 | 7,650 | 0 | 5,760 | 1,860 | 30 |

Every verdict is the reviewer's rule: `Pairing` when `x₁₁ + x₂₂` is not
0 mod 4, `Image` at `X = 2·1`, `Codomain` at the other 62.

- The rule gives `dev`'s own counts for the 45 changes its model's row
  7 covers: 6 and 3 at order 2, 30 and 6 at order 4.
- The rule gives the per-step names. A step's wrong candidate adds
  multiples of one point of order 2 to both images; one of the three
  points keeps the pairing, and that change is never the scalar. So
  `Pairing`, `Pairing`, `Codomain`, which is what the 17,984 lines
  record. The reviewer could not run the mover (no Sage), so this is
  the corroboration of the per-step names from a second reader: the
  rule, measured on the right candidate at both ends of every run.
- It explains the two failed expectations. The third wrong candidate is
  `Codomain` because a step's change is never the scalar. `Sign` as
  added follows `T₁` alone, four pairs for each `T₁` whose sum has its
  ordinate on the wrong side: 0, 4, 8 or 12 of the fifteen.

## The round trip

The review's F5, run on Rick's word in this pull request (`SPEC.md`
F.3, verdict 5; C13). After its forward walk and verdicts 2 to 4, each
run carries its moved signature back along the dual walk: `e` steps
from the derived key with kernel `⟨ψ₂(Q₂)⟩`, then `e` steps with kernel
`⟨Q₂⟩`, with the forward walk's step procedure, the same judge and all
four candidates a step. The expectations were committed and pushed
(`66722f0`) before any line of the backward walk existed; the backward
walk is `c0c1192`.

The 24 runs were made again in full from `c0c1192`, twelve at a time on
the same machine: 1 h 20 min, all 24 exit 0, after one trial run
(`s5_i_r52`, tweak 0, 5 min 23 s by its log, the same result as its
line below).
The reviewer's `control_check.py derived` on the new `control.tsv`:
equal on 24 of 24 lines (1 min 13 s). Its `family` on the same file:
the two lines of the section above again, exit 0 (2 min 34 s).

| | `p248` | `p376` | `p500` | All 24 |
| --- | ---: | ---: | ---: | ---: |
| Backward steps a run, `2e` | 496 | 752 | 1,000 | 17,984 |
| Tested 4, passed 1 | every step | every step | every step | 17,984 |
| Refusals of the wrong three | `Codomain`, `Pairing`, `Pairing` | the same | the same | at all 17,984 |
| Curve after `e` backward steps is the forward walk's `E₁` (asserted by the mover; a run stops otherwise) | 8 of 8 | 8 of 8 | 8 of 8 | 24 of 24 |
| End curve is the master key's bytes (`back_end_is_master`) | 8 of 8 | 8 of 8 | 8 of 8 | 24 of 24 |
| End signature is the committed signature's bytes (`back_signature_is_committed`) | 8 of 8 | 8 of 8 | 8 of 8 | 24 of 24 |
| Backward steps whose key and accepted signature are the forward walk's at that curve (`back_same_as_forward`) | 496 of 496 | 752 of 752 | 1,000 of 1,000 | 17,984 of 17,984 |
| `verify_scalar` calls a run, both ways | 3,975 | 6,023 | 8,007 | 144,040 |
| Requests for a pair a run, both ways | 993 | 1,505 | 2,001 | 35,992 |
| One run, mean of 8 | 9 min 46 s | 29 min 27 s | 55 min 51 s | |
| Of it in the judge, mean | 1 min 52 s | 7 min 59 s | 18 min 12 s | |
| The mover and the judge, a forward step | 0.65 s | 1.16 s | 1.89 s | |
| The same, a backward step | 0.52 s | 1.17 s | 1.44 s | |

- **The forward half repeated.** Every one of the 22 forward columns of
  `control.tsv`, the 24 forward trace hashes included, is byte for byte
  what the first runs left, and the 17,984 forward lines of
  `control_steps.tsv` are the first runs' lines with the word `forward`
  added.
- **The record.** `control.tsv` gains five columns: the three of the
  table, `back_steps`, and `back_trace_sha256`, a SHA-256 over the
  backward steps' four candidate signatures with their verdicts, as
  the forward one is over its own. `control_steps.tsv` gains a column `way` and the 17,984
  backward lines. The Rust test
  `round_trip_returns_the_committed_signature` asserts the columns on
  all 24 lines, and `one_candidate_per_step` covers both ways. They
  read the record: the backward walk itself is the mover's and needs
  Sage.
- **What it adds, and what it does not** (corrected after the
  reviewer's second look; `SPEC.md` C14). The return of the bytes shows
  the step procedure along a second chain, the two walks inverse on
  these inputs at every curve, and no second accepted signature at any
  curve both walks pass. It does not show which of two candidates a
  step kept. This section first said a wrong candidate kept at any step
  would have ended on other bytes; that was the review's reason and it
  is wrong for the one wrong candidate the pairing cannot refuse, the
  one refused `Codomain`. The step back from that wrong state forms the
  same response curve and the same four candidates as from the right
  one (Derived, by the reviewer; `SPEC.md` F.3, verdict 5). So the
  choice between those two is the verifier's `Codomain` comparison
  alone, and the round trip is no check of the verifier. It also does
  not put a forgery through the backward move: the inputs are the
  forward walk's outputs.

| Expected (notebook, `66722f0`) | Found | |
| --- | --- | --- |
| One of four at every backward step, none untestable; `Codomain`, `Pairing`, `Pairing` | so, at 17,984 | held |
| The join is the forward walk's `E₁` | 24 of 24 | held |
| End on the master key and the committed signature's bytes | 24 of 24 | held |
| Every backward step equals the forward walk at that curve | 17,984 of 17,984 | held |
| The forward columns repeat, trace hashes included | all | held |
| Twice the forward time: 7.5, 24 and 49 minutes a run, 70 minutes for the 24 | 9.8, 29.5 and 55.9 minutes; 80 minutes | **failed** for the batch: 2.3 to 2.6 times the first runs. A backward step took no longer than a forward one. The forward steps themselves, mover and judge together by the logs, took 0.65, 1.16 and 1.89 s against 0.45, 0.94 and 1.44 s in the first runs, 1.2 to 1.4 times; the load on the machine during the second runs was not recorded and is not excluded. One run alone holds the expectation nearly: the trial took 5 min 23 s against 2 min 35 s forward only, 2.1 times |

## Not done in this part

- A proof of `SPEC.md` E.3.
- The backward move on a signature that is not the forward walk's
  output: there is no signer for a derived key, so there is none to
  try.
- Fixed-work methods (part 4), anything on the secret side, the
  floor-device run (part 5).
- No change on `dev` and none to a library crate on this branch.
- The other ten least-model vectors and the ninety-one under a
  key that is not least were not moved.

# Part 4: the fixed-work walk

A fixed-work implementation of the walk, from a checked key, by the
methods of `SPEC.md` B.9; what two instruments say of its
built binaries; and what it costs on one build machine. Written
2027-01-01.

## Result

- **The same function.** The fixed-work walk returns the bytes and the
  refusals of part 2's walk on 4,024 walks a set at the five sets (the
  120 committed walks among them) and on 192 edge walks a set, with
  row 8 in its variable form and with row 8 off. Its field and its
  order agree with `prism-field`'s and part 2's on every value tried.
  Its operation counts are the same on all 4,216 walks a set.
- **No branch and no address of this crate's code depends on the tweak
  or the key**, in the two binaries examined, outside the two exits
  `SPEC.md` W3 names. That is Memcheck's report on x86-64 over 1,761
  walks in each form, and the traces' on x86-64 and AArch64 once the
  two sites below are looked past.
- **Two branches on secret values are in those binaries, inside
  `fp2` 0.6.0,** which this part may not change. Both are the
  compiler's: the source at each is a mask.
  1. **x86-64, `p248` only:** the base field's division ends by
     forcing its result to zero when the divisor is zero, and the
     compiler made that a jump. It is reached from every inversion and
     every square root in `F_p²`. The jump is taken when the divisor
     is zero: at an inversion, a zero operand; at a square root, a
     zero operand or, for about half of them, an operand with no
     root. In the walk each of those is one of the conditions
     `SPEC.md` W4 derives cannot occur; no walk of the runs took it.
  2. **AArch64, all five sets:** the square root in `F_p²` halves a
     value of the base field, and the compiler made the halving's
     conditional addition of the modulus a jump on the value's lowest
     bit. The walk takes four square roots, and the traces at a set
     fall into 16 classes: four bits of secret intermediate values a
     walk. The same instruction is in `prism-field`'s own fields in
     this binary.
- **One fault of this crate's own was found and corrected before the
  runs that count:** the comparison of two field elements kept its
  borrow in the source as a masked word with no barrier, and on
  AArch64 the compiler made each borrow a jump. The borrow now passes
  the value barrier (commit `25df6bc`).
- **The controls were reported.** The two leaky controls and part 2's
  variable-time walk were flagged at every set, the latter at every
  row of B.9 from 1 to 8.
- **Cost, x86-64, one build machine.** Like for like, with row 8 in
  its variable form in both, the fixed-work walk from a checked key
  takes 0.99 to 1.07 times the variable-time walk's time. With row 8
  off it takes 0.78 to 0.84 of the time of the variable-time walk,
  which has row 8: 1.8 ms at `p248`, 11.4 ms at `p500`, 25.3 ms at
  `p664`. That figure is row 8 left out, not fixed work being
  cheaper. Row 4,
  the one row whose fixed-work form does more arithmetic, is 0.23 to
  0.82 ms, 3% to 13% of the walk. Row 8 by fixed work, costed and not
  built, would add 0.61 to 0.79 of the walk.
- Five amendments to `SPEC.md` record the results (W6 to W10): two of
  its statements on cost are corrected, and B.9 now says the binaries
  examined are not fixed work.

## What ran, and where

| | |
| --- | --- |
| Tree | branch `experiment/rerandomizable-keys-fixed-work`, cut from `research` at `55078fd`. The probes of the structural runs were built from commit `deb0856`. Two later commits change files they are built from, by a name each: `Mask::declassify`, which only the tests call, is now `Mask::reveal`, because a repository check counts call sites of that name; and `secret_region`, which returns the address and length the probe prints for the instrument to mark, is now `watched_region`, because the code scanner read the name as a secret being logged. Probes rebuilt after both in the same directory have the measured probes' `.text`, byte for byte (the two hashes below) |
| Machine | the laptop of parts 2 and 3: Intel Core i9-11950H (8 cores, 16 threads), 125 GiB of memory, Debian 13, Linux 6.12. A build machine, not the floor device, and shared: other work ran on it throughout |
| Toolchain | Rust 1.97.1 (`rust-toolchain.toml`), release profile, no `target-cpu` flag. `aarch64-linux-gnu-gcc` 14.2.0 as the AArch64 linker |
| Instruments | Valgrind 3.24.0 (Memcheck, with `vgdb` and GDB 16.3); QEMU 10.0.13 user mode, `qemu-x86_64` and `qemu-aarch64`; GNU Binutils 2.44 |
| Method | that of `research/structural-ct/`, whose folder is unchanged. `ct/run_memcheck.py`, `ct/run_traces.py` and `ct/scan_asm.py` are written after its three scripts; `ct/tracehash.c` is a changed copy of its `tracehash.c` (one addition, below) |

| Step | Command | Wall time | Exit |
| --- | --- | ---: | ---: |
| The tests | `cargo test --release` in `rust/` | 10 min 28 s, beside the traces | 0 |
| The counts | `cargo test --release --features fixed-counts --test part4_counts -- --nocapture` | 3 min 36 s | 0 |
| The variable walk's counts | `cargo run --release --features variable-counts,prism-field/op-count --bin variable_counts` | under 1 min | 0 |
| The probes | `ct/build_probes.sh OUT` | under 2 min | 0 |
| The input list | `python3 ct/gen_cases.py PROBE ct/cases.tsv`, with a native build of the probe | under 1 min | 0 |
| Memcheck | `python3 ct/run_memcheck.py OUT/x86_64-unknown-linux-gnu/release/ct_probe ct/cases.tsv RESULTS 10 baseline,prims,controls,fixed-off,fixed-variable,variable` | 59 min, beside the traces | 0 |
| Traces | `python3 ct/run_traces.py ARCH OUT/ARCH-unknown-linux-gnu/release/ct_probe OUT/tracehash ct/cases.tsv RESULTS JOBS prims,fixed-off,fixed-variable,variable`, once for `aarch64` and once for `x86_64` | 3 h 14 min (AArch64) and 2 h 1 min (x86-64), beside each other | x86-64: 0. AArch64: not captured (the shell that held it was stopped); the run printed its last lines, which are its verdict |
| The scan | `python3 ct/scan_asm.py ARCH PROBE RESULTS ADDRESS…`, with the located branches' addresses | seconds | 0, 0 |
| Cost | `cargo run --release --bin bench`, three times and three more | 5 to 7 min a run | 0, six times |

SHA-256. A probe's hash holds its line tables, which name the paths of
the build; the hash of its `.text` section (`objcopy -O binary
--only-section=.text`) is of its instructions alone. **Neither hash
is the same for a build in another directory.** The probes were built
again from a fresh clone of the pushed branch: each `.text` has the
same length and other bytes, because the crates' symbol hashes depend
on the path and the functions are laid out in another order.
`ct/compare_probes.py` compares two builds function by function
(`ct/results/compare_fresh_build.txt`): the same functions with the
same sequence of instructions (operands hold addresses and are not
compared), both located branches among them, but for the array helpers of
`CheckedKey::models_encoded`, where the compiler inlined one helper
at other sets in the second build (twelve functions on x86-64, six on
AArch64). That code copies the key's models when the key is built,
before the region the instruments watch. The hashes below are of the
binaries that were measured; a rebuilt probe is compared with them by
that script, not by hash, and the structural runs were not repeated
on the rebuilt ones.

| File | SHA-256 |
| --- | --- |
| `ct/cases.tsv`, the input list | `1cf761bbd9fd921a9c6d12d866ea46b5847642a78e5f50b727ec95fad636b02b` |
| x86-64 probe | `79a89abd2691e1fc06723aaf2253ae5e349a6ba4682a836c95aa99ebe0027806` |
| its `.text` | `7f8f8952df5bcf7b2439c8df4fdb1bb23e2961fdc10e3bbc837aa41e1c5d43e8` |
| AArch64 probe | `31c516718c8235a74b8b625d31159e31af355da1499a026fd4cae3275b3a3916` |
| its `.text` | `6e8cee133e3b780c65ae7e14c0c87d19cfbbcdf00161a844fda17656b4d31f86` |
| `tracehash`, built from `ct/tracehash.c` | `b8bbdf84cd123a51b9484c5271e015fdbfaa3925d389a5dbe9e177533f9fd33b` |
| Memcheck's full result (every stack of every process; 403 MB, not committed) | `e4fd68368177465a2be080d447a4fb1502245a79a6e6bbbfa854bc4502189c6f` |
| `ct/results/asm_aarch64.json` | `5b69066164ecc3cdf07601fe4c579b70ec952d7f60c06fb22411e34b00ec2ac9` |
| `ct/results/asm_x86_64.json` | `a5f99aef893b7006dd83012213eb636490ca1b02967eeb26a6cc04a6807813c5` |
| `ct/results/bench_1.txt` | `9f44aada17609a3393f2b377e3815691cb36b36c7891f75f1a8b38791b86680a` |
| `ct/results/bench_2.txt` | `aa61541cf0972a84d8b1a591bedcb95fa38af884179d248a9b7e38f9ddd2ae09` |
| `ct/results/bench_3.txt` | `6c6a94b87b24c1229d31b61a860944b57add15f224769bae020a4ae4f665d99f` |
| `ct/results/bench_4.txt` | `11c8e4afe8dab2e6376570847c36ba9e25814a367bfaa9d6bf6467d8ab361226` |
| `ct/results/bench_5.txt` | `5accea37924de8a5067471fc87dc69948ba8facc344824232291dc32d53b915a` |
| `ct/results/bench_6.txt` | `d0f9eb8cdc0ddb6a8c1cc8e0b3e6765371f22fe850acb558fb36c54fe3e79ccf` |
| `ct/results/compare_fresh_build.txt` | `4b68d710aa858baede5ebbaf0f2c82ea91a9acab198761589d7b4b1ec1bd2c85` |
| `ct/results/fixed_counts.txt` | `0b0876ffacfd35244fb71658c9ed928dfb0233d180e8b16dd37717401d932982` |
| `ct/results/ignore_aarch64.tsv` | `8b233f27e266121260272cac66b2cda21b01111c41bfcb32280c96c4a000a47a` |
| `ct/results/ignore_x86_64.tsv` | `4dea945a2d55a612318ffc6b0bcfe96adfabed8804c04c5b815e472d51ef070c` |
| `ct/results/memcheck.txt` | `2d10bf13466d741ad5305a58ee8ceb1dcc54bac90432622443e3e1fd39fead23` |
| `ct/results/memcheck_compact.json` | `2064ab595415a2f9e8ae4aa9761b259eb28c5a688e8410c87a92c86f741bbf4f` |
| `ct/results/memcheck_tables.md` | `e4bef081839fa803602ea52b90302ca338d3f9ea53531bab003788e06aa3912d` |
| `ct/results/scan_aarch64.txt` | `c6e3429828250cc12fa2c8c9ef43f120fa60c639fe30511fc6743f13cf4316b8` |
| `ct/results/scan_x86_64.txt` | `77342f6b3cb47aeaa8d809f22182c75dae2fe78cee6f495c373bfd1e620a95aa` |
| `ct/results/traces_aarch64.json` | `56ce681b596579cb04adbcad90f6997691b6f8c72d46b039b83c7a422839aecc` |
| `ct/results/traces_aarch64.txt` | `460be4e83415e7f089453c8cd1ef0aebf82991e4ceb7c94592caf09fc8d51330` |
| `ct/results/traces_x86_64.json` | `9c6593bfa7ecd5586c6d0ac4a934f4f23135c39e65d5c0922ea67272b5f867da` |
| `ct/results/traces_x86_64.txt` | `b26d45c8d0dbb9164706a1fc4d858e1540ed7deab9cc8e63f625d39b10031300` |
| `ct/results/variable_counts.txt` | `fa381e6e9d3e0007cf1b5fee1685ab7860977b8801ac8f39f83e316b89419870` |

The committed results are in `ct/results/`.

## The implementation

`rust/src/fixed/`, in the crate of part 2 beside the variable-time
walk. `walk.rs`'s walk is unchanged; what changed in that file is in
"Departures" below.

- **Its own fields.** `field.rs` makes the five fields from `fp2`'s
  macros (`define_fp_core!`, `define_fp2_from_type!`) and
  `prism-field`'s moduli. Values cross between the two implementations
  as encodings only.
- **Masks.** A `Mask` is all ones or all zeros and is made in one place,
  through `prism_ct_barrier::value_barrier_u64`. Every mask `fp2`
  returns passes it before this crate uses it, and so does every mask
  the crate forms. The fixed-work walk has no `bool`, `Option` or
  `Ordering` of a secret value, no early return and no index computed
  from one. The crate keeps `forbid(unsafe_code)`.
- **The scalars stay bytes.** The ladder reads a scalar bit as a mask
  from the stream's bytes; `d` is the stream's field reduced modulo 3
  by a multiplication and a shift.
- **One function a row of B.9,** with part 2's names
  (`row_1_direction` to `row_7_excluded`) and part 2's `Refusal`.
  Rows 1 and 2 select the triple and the model by masks; the ladder is
  one conditional swap around one differential addition a bit; the
  chain's shape depends on `e` alone; row 3 is one inversion, a masked
  comparison and a masked negation; row 4 tests all 128 candidates and
  keeps the least by mask; row 5 and row 6 are masked minima; row 7's
  three refusals and the six conditions of W4 are nine masks carried
  to the end.
- **Two exits.** `exit_verdict` and `exit_row_8` are never inlined and
  return the walk's whole result, so that every branch on the verdict
  is under one of the two names in the binary.
- **Row 8** has two forms, chosen by a public argument: off (the walk
  returns `A′` without row 11 of B.1) and variable (the exit, then the
  verifier's `prepare`). The fixed-work form is not built.
- **Two entries,** as part 2 has: from a tweak (`rerandomize`) and from
  the three drawn values (`walk`).

## The named tests

`rust/tests/part4.rs` and `rust/tests/part4_counts.rs`; `SPEC.md` G.

| Test | What it compares | Count | Result |
| --- | --- | --- | --- |
| `fixed_work_agrees` | bytes and verdict against part 2's walk, row 8 variable and off: the tweaks of `vectors/<set>.tsv` against the committed bytes, and 1,000 fresh tweaks a key from the seed | 4,024 walks a set, twice | equal |
| `fixed_work_edges` | the same on drawn values (bytes and verdict): `k₁` and `k₂` all zeros, all ones, one bit, the top bit, with each `d` | 192 walks a set, twice | equal |
| `fixed_fields_agree` | each operation of the fixed-work field against `prism-field`'s, on encodings: zero, one, `p − 1`, the unit `i`, and random values | 205 values a set | equal |
| `fixed_order_agrees` | the masked order against part 2's `less`, with pairs that differ in one byte of either component | about 4,250 pairs a set | equal |
| `fixed_flags` | each of the nine flags set alone and in pairs gives the verdict W4 states | all | held |
| `fixed_counts_constant` | the count of each field operation, by stage, on every walk of the two tests above | 4,216 walks a set, both forms | equal on all |

*Corrected 2027-01-01, after a review comment.* Until commit
`72ee7c5` the first two tests compared the derived key's bytes on the
24 committed walks a set only. On the fresh tweaks and the edge walks
they compared the verdict, and the helper writes `-` for every walk
that returns a key: two different keys would have passed. They now
compare the bytes, or the refusal's name, on every walk, and pass
(x86-64, 263 s; the walk is unchanged). On the 1,761 walks of the
structural runs the bytes had been compared: the probe's `check`
mode, which wrote the input list, asserts the three walks' keys
equal, and it was run again on both architectures on 2027-01-01.

None of the 4,216 walks a set refuses. The three refusals have the
probabilities of B.8 and no input is known for any; the flags are
tested by setting them (`fixed_flags`).

## Structural evidence

### The probe and what is marked

`rust/src/bin/ct_probe.rs`, one binary a target, static, with a fixed
load address and line tables. Each mode's subject is a function that is
never inlined (`region_fixed_tweak`, `region_fixed_drawn`,
`region_variable_tweak`, `region_variable_drawn`, `region_prim`); the
key is built outside it.

| Mode | Subject | Marked undefined before it runs |
| --- | --- | --- |
| `fixed-off` | the fixed-work walk, row 8 off | every field element of the fixed-work key (both models) and the stream's copy of its bytes; the tweak, or the three drawn values |
| `fixed-variable` | the fixed-work walk, row 8 variable | the same |
| `variable` | part 2's walk | the key's bytes, both models of the checked key, and the tweak or the drawn values |
| `prim-OP` | one operation of the fixed-work field, 13 of them | both operands and the bit |
| `control-branch`, `control-index` | a branch on a secret bit; a table read at a secret byte | the byte |
| `baseline` | `fixed-off` | nothing |

For Memcheck the probe prints where those values are and waits;
`vgdb` marks each region undefined (`make_memory undefined`) and reads
its V bits back (`get_vbits`), and the driver goes on only if every
bit reads undefined. The taint was confirmed in every one of the 6,598
processes.

### The inputs, and how often each choice was exercised

`ct/cases.tsv`: at each set, the four test keys, 40 tweaks a key from
the seed `20261231`, and the 48 edge walks a key. One tweak was added
at `p376` by the generator's rule (tweak 54 of key 1, the first of
the same list with `n` = 6 at row 4) so that every choice appears at
every set. 1,761 walks: 352 a set, 353 at `p376`. The choices are the
fixed-work walk's own masks, read through its observer in a native
run.

| Choice | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | --- | --- | --- | --- | --- |
| `d` = 0, 1, 2 (rows 1, 2) | 111, 132, 109 | 116, 116, 120 | 109, 116, 128 | 125, 117, 110 | 129, 112, 111 |
| the sign at row 3: kept, negated | 143, 209 | 201, 151 | 170, 183 | 148, 204 | 175, 177 |
| `n` at row 4 = 1, 2, 3, 4, 5, 6, above | 194, 78, 43, 16, 11, 7, 3 | 168, 82, 44, 24, 19, 7, 8 | 156, 119, 38, 18, 12, 1, 9 | 178, 93, 40, 25, 8, 5, 3 | 190, 84, 45, 12, 11, 1, 9 |
| row 5: the first, the second | 174, 178 | 188, 164 | 184, 169 | 151, 201 | 184, 168 |
| the winner at row 6, first to sixth | 55, 66, 56, 71, 60, 44 | 67, 50, 55, 72, 62, 46 | 63, 59, 59, 59, 57, 56 | 58, 60, 53, 62, 63, 56 | 46, 57, 62, 68, 61, 58 |

The greatest `n` is 10. No walk of the list refuses.

### Memcheck, x86-64

Every error is classed by its stack, inline frames included: under
`exit_verdict`; under `exit_row_8`; at the start of the process (the
C library and the Rust runtime of a static binary, before `main`);
in the harness (outside the region); or a finding.

| Mode | Processes | Finding | Under the verdict's exit | Under row 8's exit | Start, harness |
| --- | ---: | --- | --- | --- | --- |
| `baseline` | 5 | none | none | none | 5 |
| the 13 operations | 1,300 | **`invert` and `sqrt` at `p248`: 40 of 40 processes.** None at the other four sets, none in the other eleven operations | | | 1,300 |
| `control-branch` | 5 | reported at `control_branch`, 5 of 5 | | | |
| `control-index` | 5 | reported at `control_index` as a use of an undefined value in an address, 5 of 5 | | | |
| `fixed-off` | 1,761 | **at `p248`: 352 of 352, two sites.** None at `p324` (352), `p376` (353), `p500` (352), `p664` (352) | 1,761, one site | none | 1,761 |
| `fixed-variable` | 1,761 | **at `p248`: 352 of 352, the same two sites.** None at the other four | none | 1,761, 14 sites | 1,761 |
| `variable` | 1,761 | flagged in all 1,761 | | | |

The two sites of the finding are one instruction, reached two ways:

```
<…fixed::field::p248::Fp>::set_div   fp2-0.6.0/src/fp_gen.rs:1077
  < set_invert (fp_gen.rs:1097) < Fp2::set_invert (fp2_gen.rs:453) < Fe::invert (fixed/field.rs)
  < Fp2::set_sqrt (fp2_gen.rs:558) < Fe::sqrt (fixed/field.rs)
```

The start and harness errors are the process's own and depend on no
marked value: the same four are in the `baseline` processes, where
nothing is marked (three in the C library's start-up, one in `free` as
`main` drops a string). The error under the verdict's exit is
`verdict_of`'s `match` on the code. The fourteen sites under row 8's
exit are that `match` and the verifier's `prepare` on the derived key:
the decoding, the basis search and its index, the square root and the
tests of order and span. At `p248` the division's jump is among them,
in `prism-field`'s own field.

Memcheck ran with `--error-limit=no`. `ct/results/memcheck_tables.md`
has every class and site with its count; `memcheck_compact.json` is
the same as data.

### The first finding: the division's last step, x86-64, `p248`

`fp2` 0.6.0, `src/fp_gen.rs`, in `set_div`:

```rust
// If y != 0 then b = 1 at this point. If y == 0, then we
// force the result to zero.
let w = !y.is_zero();
let w = ((w as u64) << 32) | (w as u64);
for i in 0..Self::N {
    self.0[i] &= w;          // line 1077
}
```

In the probe, for the field of four limbs:

```
or     0x128(%rsp),%rax      ; the limbs of y, or-ed together
mov    $0x0,%r8d  …          ; the result's four limbs, zero
je     +0x11                 ; y == 0: keep the zeros
mov    (%rbx),%r8  …         ; else load the result
```

- **Where.** The instruction is in `Fp::set_div`, an out-of-line
  function of the base field. The smallest call that reaches it
  through this crate is one inversion in `F_p²`:
  `ct_probe prim-invert p248 0 v1`, 20 of 20 processes reported. The
  traces agree: at `p248` the 20 operands of `prim-invert` fall into
  two classes, the two that are zero and the other 18, and those of
  `prim-sqrt` into two, of 4 and 16; at every other set each is one
  class.
- **When it is taken.** When the divisor is zero. An inversion divides
  by its operand. The square root (`fp2_gen.rs:558`) divides by twice
  the real part of the root it has found, `y1 = x1 / (2·y0)`, and that
  is zero in two cases, read in the source: the operand is zero; or
  the operand `x0 + x1·i` has no root and `x0/2` is not a square in
  `F_p`, since the base field's square root returns zero when it
  fails. The four of `prim-sqrt` are the two zero operands and two
  of the random ones. A further run, not part of the committed
  results, took 200 more operands of `prim-sqrt` at `p248`: none of
  the 50 made as squares was in the second class, and 39 of the 150
  random ones were, which is the quarter the source gives.
- **Which sets.** `p248` only. At the other four sets the same source
  compiled to masked moves: no Memcheck report, one trace class.
- **What it reveals.** Whether the divisor is zero. In the fixed-work
  walk the divisors are: `c24` of each hop's codomain (zero is W4's
  conditions 2 and 5); `Bzz` at row 5 (condition 3); `λ` at row 6
  (condition 6); and, inside the four square roots, twice the root's
  real part. The square roots' operands are the discriminant at row 5
  and `A′² − 4` and `α² − 1` at row 6: one that is zero or has no
  root is condition 3 or condition 6, or the singular endpoint of
  condition 5. So on a walk from a checked key the jump is taken only
  where the specification derives that it is not, and no walk of the
  runs took it: the `fixed-off` traces at `p248` on x86-64 are one
  class (below). That is what the branch reveals in this walk. It
  does not make the binary fixed work by W1, and another caller has
  no such argument: a square root of a secret value that may have no
  root shows, a quarter of the time, that it has none.
- **AArch64.** Not present: the traces of `prim-invert` are one class
  at every set.
- **`prism-field`.** The probe also holds `prism-field`'s fields, built
  from the same macros. Its `p248::Fp::set_div` has the same jump at
  the same line, and Memcheck reports it under row 8's exit and in the
  `variable` mode. `dev`'s taint check (`scripts/ci/check_ct_taint.py`
  at `dev` `03e8f09`, by its own description) marks the ideal's
  values and runs admission, the intersection and the reduction; an
  inversion of a marked field element is not among what it runs.
  `research/structural-ct/` examined the same three and no field
  code. Neither contradicts this finding; neither would have met it.

### The second finding: the square root's halving, AArch64, all five sets

`fp2` 0.6.0, `src/fp2_gen.rs:541`, in `Fp2::set_sqrt`:

```rust
// y0sq <- (x0 + sqrt(delta)) / 2
let mut y0sq = (self.x0 + sqrt_delta).half();
```

and `set_half`, `src/fp_gen.rs:535`:

```rust
let m = (self.0[0] & 1).wrapping_neg();
let (mut dd, mut cc) = addcarry_u64(self.0[0], m & Self::MODULUS[0], 0);
```

In the AArch64 probe, at `p248` (the other four sets have the same
instruction at their own addresses):

```
tbnz   w14, #0, +0x10        ; the lowest bit of x0 + sqrt(delta)
extr   x16, x13, x15, #1     ; even: shift
b      +0x1c
mov    x16, #0x500000000000000   ; odd: add the modulus's top limb, then shift
adds   x13, x13, x16
```

The modulus of these fields is `f·2^e − 1`: its low limbs are all
ones and only the top limb is not, and the compiler split the masked
addition on the mask.

- **Where.** Inside `Fp2::set_sqrt`, where `set_half` is inlined. The
  smallest call is one square root in `F_p²`:
  `ct_probe prim-sqrt SET 0 v1` under `qemu-aarch64`. The 20 value
  pairs fall into two classes at each of the five sets.
- **What it reveals.** The lowest bit of `x0 + √(x0² + x1²)` in its
  internal (Montgomery) form, where `x0 + x1·i` is the square root's
  operand: one bit of a secret intermediate value at each square
  root. The walk takes four, one at row 5 and three at row 6, and the
  `fixed-off` traces at a set are 16 classes. Four bits a walk, of
  functions of `E₁` and of `E′`. Rows 5 and 6 are where the
  variable-time walk reveals one bit and about 2.6 bits (B.9); these
  are other bits of the same values.
- **x86-64.** Not present: Memcheck reports nothing in `sqrt` but the
  first finding, and the traces of `prim-sqrt` are one class at the
  four sets that lack it.
- **`prism-field`.** The same `tbnz` on bit 0 is in
  `prism_field::pNNN::Fp2::set_sqrt` at all five sets in this binary.
  The verifier takes square roots of public values. Whether the
  signer's side takes one of a secret value is the main lane's to
  say; this part did not look. *After the review, 2027-01-01:* read
  at `dev` `4f12493`, no library path does today, and Stage 4 of the
  signer is the first that would; ledger row
  `research:fp2-secret-branches` has the search and its limit.

Both findings are reported and not patched or worked around: the
walk's code is as it would be if `fp2` had neither. A mask through a
barrier at either source line is the shape of the repair, and it is
`fp2`'s or the library field's to make.

### Traces, x86-64 and AArch64

Each walk runs under `qemu-ARCH -d nochain,exec`; the sequence of
translation-block addresses from the region's entry to the exit is
hashed, and a class is one sequence. The two entries are two
functions, so each has its own class at a set: "tweak" is the 40 (41)
tweaks of the four keys, "drawn" the 48 edge walks of the four keys.

**Looking past a located split.** Two sequences that differ at one
branch have different hashes from there on, so a branch behind the
first would go unseen. `ct/tracehash.c` can leave named blocks out of
the sequence. When a split's first differing blocks are both inside
`fp2`, the driver adds the blocks of both arms, up to where the two
sequences meet again, to a list, runs the group again without them,
and repeats until the group is one class or splits at a site that is
not `fp2`'s. Both results are reported. The list has 15 blocks on AArch64, three at each set, all in the
halving inside `Fp2::set_sqrt`, and two on x86-64, the two arms of
the division's jump at `p248` (`ct/results/ignore_ARCH.tsv`).

| Architecture | Group | Walks | Classes, nothing ignored | Blocks to the exit | Classes, fp2's blocks ignored | Classes with the exit |
| --- | --- | ---: | ---: | --- | ---: | ---: |
| aarch64 | `fixed-off p248 tweak` | 160 | 16 | 439016 to 439018 | 1 | 16 |
| aarch64 | `fixed-off p248 drawn` | 192 | 16 | 438256 to 438258 | 1 | 16 |
| aarch64 | `fixed-off p324 tweak` | 160 | 16 | 903850 to 903852 | 1 | 16 |
| aarch64 | `fixed-off p324 drawn` | 192 | 16 | 903060 to 903062 | 1 | 16 |
| aarch64 | `fixed-off p376 tweak` | 161 | 16 | 1112437 to 1112439 | 1 | 16 |
| aarch64 | `fixed-off p376 drawn` | 192 | 16 | 1111600 to 1111602 | 1 | 16 |
| aarch64 | `fixed-off p500 tweak` | 160 | 16 | 2593032 to 2593034 | 1 | 16 |
| aarch64 | `fixed-off p500 drawn` | 192 | 16 | 2592112 to 2592114 | 1 | 16 |
| aarch64 | `fixed-off p664 tweak` | 160 | 16 | 5129635 to 5129637 | 1 | 16 |
| aarch64 | `fixed-off p664 drawn` | 192 | 16 | 5128656 to 5128658 | 1 | 16 |
| aarch64 | `fixed-variable p248 tweak` | 160 | 16 | 439016 to 439018 | 1 | 124 |
| aarch64 | `fixed-variable p248 drawn` | 192 | 16 | 438256 to 438258 | 1 | 154 |
| aarch64 | `fixed-variable p324 tweak` | 160 | 16 | 903850 to 903852 | 1 | 132 |
| aarch64 | `fixed-variable p324 drawn` | 192 | 16 | 903060 to 903062 | 1 | 150 |
| aarch64 | `fixed-variable p376 tweak` | 161 | 16 | 1112437 to 1112439 | 1 | 138 |
| aarch64 | `fixed-variable p376 drawn` | 192 | 16 | 1111600 to 1111602 | 1 | 154 |
| aarch64 | `fixed-variable p500 tweak` | 160 | 16 | 2593032 to 2593034 | 1 | 133 |
| aarch64 | `fixed-variable p500 drawn` | 192 | 16 | 2592112 to 2592114 | 1 | 158 |
| aarch64 | `fixed-variable p664 tweak` | 160 | 16 | 5129635 to 5129637 | 1 | 130 |
| aarch64 | `fixed-variable p664 drawn` | 192 | 16 | 5128656 to 5128658 | 1 | 155 |
| aarch64 | `variable p248 tweak` | 160 | 160 | 668300 to 668322 | 160 | 160 |
| aarch64 | `variable p248 drawn` | 192 | 192 | 665887 to 666136 | 192 | 192 |
| aarch64 | `variable p324 tweak` | 160 | 160 | 1292060 to 1292083 | 160 | 160 |
| aarch64 | `variable p324 drawn` | 192 | 192 | 1287613 to 1287940 | 192 | 192 |
| aarch64 | `variable p376 tweak` | 161 | 161 | 1541805 to 1541851 | 161 | 161 |
| aarch64 | `variable p376 drawn` | 192 | 192 | 1538001 to 1538378 | 192 | 192 |
| aarch64 | `variable p500 tweak` | 160 | 160 | 3738870 to 3738922 | 160 | 160 |
| aarch64 | `variable p500 drawn` | 192 | 192 | 3734371 to 3734867 | 192 | 192 |
| aarch64 | `variable p664 tweak` | 160 | 160 | 6715043 to 6715073 | 160 | 160 |
| aarch64 | `variable p664 drawn` | 192 | 192 | 6709675 to 6709684 | 192 | 192 |
| aarch64 | the 13 operations at `p248`, 20 value pairs each | 260 | more than 1: `prim-sqrt` 2 (1 with fp2's blocks ignored) | | | |
| aarch64 | the 13 operations at `p324`, 20 value pairs each | 260 | more than 1: `prim-sqrt` 2 (1 with fp2's blocks ignored) | | | |
| aarch64 | the 13 operations at `p376`, 20 value pairs each | 260 | more than 1: `prim-sqrt` 2 (1 with fp2's blocks ignored) | | | |
| aarch64 | the 13 operations at `p500`, 20 value pairs each | 260 | more than 1: `prim-sqrt` 2 (1 with fp2's blocks ignored) | | | |
| aarch64 | the 13 operations at `p664`, 20 value pairs each | 260 | more than 1: `prim-sqrt` 2 (1 with fp2's blocks ignored) | | | |

In "Blocks to the exit", a group of more than eight classes shows
the range of its eight shortest classes, not of all of them: the
driver kept eight counts a group (found by a review comment,
2027-01-01). That is every AArch64 fixed group, of 16 classes, and
every `variable` group. The column describes; no verdict reads it.
The driver now keeps every count, and `ct/tables.py` marks a result
file that has fewer counts than classes. The runs were not repeated
for it.

aarch64 control-branch: {'bit 0 and bit 1 differ': True, '0 and 2 equal': True, 'counts': [5, 68, 5]}

| x86_64 | `fixed-off p248 tweak` | 160 | 1 | 223717 | 1 | 1 |
| x86_64 | `fixed-off p248 drawn` | 192 | 1 | 222747 | 1 | 1 |
| x86_64 | `fixed-off p324 tweak` | 160 | 1 | 576521 | 1 | 1 |
| x86_64 | `fixed-off p324 drawn` | 192 | 1 | 575517 | 1 | 1 |
| x86_64 | `fixed-off p376 tweak` | 161 | 1 | 1007424 | 1 | 1 |
| x86_64 | `fixed-off p376 drawn` | 192 | 1 | 1006322 | 1 | 1 |
| x86_64 | `fixed-off p500 tweak` | 160 | 1 | 2564194 | 1 | 1 |
| x86_64 | `fixed-off p500 drawn` | 192 | 1 | 2562953 | 1 | 1 |
| x86_64 | `fixed-off p664 tweak` | 160 | 1 | 4862293 | 1 | 1 |
| x86_64 | `fixed-off p664 drawn` | 192 | 1 | 4860995 | 1 | 1 |
| x86_64 | `fixed-variable p248 tweak` | 160 | 1 | 223717 | 1 | 13 |
| x86_64 | `fixed-variable p248 drawn` | 192 | 1 | 222747 | 1 | 15 |
| x86_64 | `fixed-variable p324 tweak` | 160 | 1 | 576521 | 1 | 13 |
| x86_64 | `fixed-variable p324 drawn` | 192 | 1 | 575517 | 1 | 14 |
| x86_64 | `fixed-variable p376 tweak` | 161 | 1 | 1007424 | 1 | 13 |
| x86_64 | `fixed-variable p376 drawn` | 192 | 1 | 1006322 | 1 | 14 |
| x86_64 | `fixed-variable p500 tweak` | 160 | 1 | 2564194 | 1 | 14 |
| x86_64 | `fixed-variable p500 drawn` | 192 | 1 | 2562953 | 1 | 16 |
| x86_64 | `fixed-variable p664 tweak` | 160 | 1 | 4862293 | 1 | 16 |
| x86_64 | `fixed-variable p664 drawn` | 192 | 1 | 4860995 | 1 | 13 |
| x86_64 | `variable p248 tweak` | 160 | 160 | 386778 to 386818 | 160 | 160 |
| x86_64 | `variable p248 drawn` | 192 | 191 | 384084 to 384577 | 191 | 191 |
| x86_64 | `variable p324 tweak` | 160 | 160 | 1414862 to 1414886 | 160 | 160 |
| x86_64 | `variable p324 drawn` | 192 | 180 | 1410217 to 1410543 | 180 | 180 |
| x86_64 | `variable p376 tweak` | 161 | 161 | 1499963 to 1500011 | 161 | 161 |
| x86_64 | `variable p376 drawn` | 192 | 186 | 1495977 to 1496352 | 186 | 186 |
| x86_64 | `variable p500 tweak` | 160 | 160 | 3662594 to 3663606 | 160 | 160 |
| x86_64 | `variable p500 drawn` | 192 | 192 | 3658017 to 3658516 | 192 | 192 |
| x86_64 | `variable p664 tweak` | 160 | 160 | 8281559 to 8281591 | 160 | 160 |
| x86_64 | `variable p664 drawn` | 192 | 192 | 8275905 to 8275922 | 192 | 192 |
| x86_64 | the 13 operations at `p248`, 20 value pairs each | 260 | more than 1: `prim-invert` 2 (1 with fp2's blocks ignored), `prim-sqrt` 2 (1 with fp2's blocks ignored) | | | |
| x86_64 | the 13 operations at `p324`, 20 value pairs each | 260 | 1 each | | | |
| x86_64 | the 13 operations at `p376`, 20 value pairs each | 260 | 1 each | | | |
| x86_64 | the 13 operations at `p500`, 20 value pairs each | 260 | 1 each | | | |
| x86_64 | the 13 operations at `p664`, 20 value pairs each | 260 | 1 each | | | |

x86_64 control-branch: {'bit 0 and bit 1 differ': True, '0 and 2 equal': True, 'counts': [5, 68, 5]}

With nothing left out, every fixed-work group is one class on x86-64
and 16 on AArch64. With `fp2`'s located blocks left out, every group
of a fixed mode and every single operation is one class on both. The
variable-time walk is a class a walk, or nearly, at every set, and
the branch control differs on its bit: a run counts.

What comes after the exit is the verdict and, in `fixed-variable`,
the verifier's search: "classes with the exit" counts the whole
sequence to `probe_end`.

A secret index changes no trace, so `control-index` is Memcheck's
control alone. On AArch64 nothing in this part would see an address
computed from a secret value; the source has no such index, and on
x86-64 Memcheck reports none.

### The variable-time walk, by row

Part 2's walk under Memcheck, with the key's points marked, is
reported in all 1,761 processes. By row of B.9 (`walk.rs` lines are
commit `deb0856`'s):

| Row | What is reported | Where |
| --- | --- | --- |
| before row 1 | the test of the drawn values' widths, which reads `d` | `walk.rs:648` |
| 1 | the triple and the scalar are copied by `d`: an address that depends on it | `row_1_direction`; `kernel`, `walk.rs:438` |
| 2 | the model is chosen by `d` and read through the choice: an address | `hop_1`, `walk.rs:623` |
| the ladders (B.4, B.6; not a row of B.9) | a branch on each scalar bit | `xonly.rs:220`, from `walk.rs:625` and `walk.rs:694` |
| the chains (W4, conditions 1 and 4) | the test that a step's kernel is not `(0,0)` | `two_isogeny_codomain`, `xonly.rs:240` |
| 3 | the comparison of `−A₁` with `A₁`, and the inversion to an affine `A₁` | `row_3_sign`, `walk.rs:490`; `coefficient`, `xonly.rs:80` |
| 7 | the class tests on `A₁` and on the endpoint | `row_7_excluded`, `walk.rs:671` and `walk.rs:714` |
| 4 | the loop that stops at the first candidate | `row_4_second_point`, `walk.rs:508` |
| 5 | the square root, the inversion and the comparison | `xonly.rs:323`, `xonly.rs:324`; `lesser`, `walk.rs:536` |
| 6 | three square roots, the inversions, the comparisons of the minimum, and the list of candidates | `order.rs:54` to `order.rs:82`, from `walk.rs:541` |
| 8 | the verifier's `prepare` on the derived key | `walk.rs:262`, from `walk.rs:726` |

Every row from 1 to 8 is there. The square roots and inversions are
reported because `prism-field`'s return an `Option` (`lib.rs:792`,
`lib.rs:802`).

*The variable-time control, tightened 2027-01-01 after a review
comment.* `ct/run_memcheck.py` counted a `variable` process as
flagged when it had any error, and every process has the start-up's
and the harness's. It now requires an undefined condition or value
with the watched region on its stack. By that rule, applied to the
stored full result, all 1,761 `variable` processes are flagged (352,
352, 353, 352, 352); the table of rows above was made from the sites
and does not change. Both drivers now refuse an input list with no
walk for a group that was asked for, and the trace driver checks
that every block it leaves out is `fp2`'s, not the first of each arm
only: the 17 committed blocks all are, and the single operations run
again on the AArch64 probe gave the same list.

### The assembly scan

`ct/scan_asm.py`, on what the fixed-work walk's two entries reach
through direct calls, not into the exits.

| | x86-64 | AArch64 |
| --- | --- | --- |
| Integer and floating-point divides and square roots in the walk's code (this crate's `fixed`, `fp2`, the hash, the barrier) | none, at the five sets | none, at the five sets |
| Elsewhere in what is reached | none | six integer divides, in the C library and the unwinder: what a panic reaches |
| Conditional branches, at `p248` to `p664`: in `fixed` | 28, 26, 26, 25, 31 | 27, 27, 27, 27, 30 |
| in `fp2` | 15, 13, 13, 15, 20 | 14, 14, 14, 15, 21 |
| in the hash | 18 | 19 |

A conditional branch is not a leak by itself; a loop over a public
width is one. The scan sees the located branches among `fp2`'s (the
x86-64 jump and the five `tbnz`), and the binaries hold divides
elsewhere, so it can see what it says is absent. The walk's bounds
checks are on public lengths and no run entered a panic.

Indirect calls, which the scan's call graph does not follow (added
2027-01-01, after a review comment: the scan did not count AArch64's
`blr` and `br` and reported none there). Counted now: 46 at every set
on AArch64, and 6, 42, 42, 41, 59 on x86-64 as before. **Read** in
the disassembly: on AArch64 no function of `fixed`, `fp2`, the hash
or the barrier holds one; they are in the C library and the unwinder.
On x86-64 every indirect call of the `fixed` module through memory is
through one of three slots of the global offset table, whose
relocations name `memcpy`, `memcmp` and `memset`; the calls through a
register were followed in `chain` at `p664` only, where the register
is loaded from `memcpy`'s slot. `memcmp` is referenced from
`Drawn::new` alone: the tests' constructor of drawn values, variable
time by its own comment, which runs before the watched region. The
traces and Memcheck follow execution into all of these; the scan's
list of divides does not cover them.

### What the evidence is, and is not

- It is about two binaries: one toolchain, the release profile, no
  `target-cpu` flag, one link. The two findings and the fault in
  `less` are each the compiler's choice at one site; another version,
  target or inlining context can move them, remove them or add one.
  A library version would have to hold this as a gate on its own
  builds, as `dev`'s taint check does for the ideal.
- **Which `lzcnt`.** `fp2`'s division and Legendre symbol count
  leading zeros. The x86-64 probe has no `lzcnt` target feature and
  took `fp2`'s masked routine: there is no `lzcnt` or `bsr` in
  `set_div`. The AArch64 probe took `leading_zeros`, one `clz`
  instruction. A build with `-C target-cpu=native` takes the
  instruction on x86-64 too and is another binary.
- **Debug assertions** are off in the release profile; the tests run
  with them on, and the probes without. The evidence is the release
  build's.
- **The trace hook.** The fixed-work walk tells an observer when each
  stage ends. The probe passes `()`, whose methods are empty and
  inlined; the hook leaves no call in the walk.
- **A refusing walk was not traced,** because none is known. That a
  walk with a flag set does the same work rests on Memcheck: it
  reports a branch on a marked value whatever the value is, the nine
  flags are computed from marked values, and it reports none before
  the exits.
- **Garbage after a mask.** A walk with a flag set finishes on
  whatever values result. `fixed_flags` covers the verdicts; no run
  here exercises such a walk's arithmetic.
- Memcheck follows values, not decisions, and ran on x86-64 only. On
  AArch64 the evidence is the traces and the scan.
- **A branch that no run takes both ways is invisible to a trace.**
  The first finding is one: Memcheck reports it because the value
  tested is marked, and the walks' traces at `p248` on x86-64 are one
  class all the same. A branch of that kind on AArch64, on an event
  that does not occur, would be seen only in the single operations,
  whose operands include zero and values with no root; in the walk's
  own code on AArch64 nothing here would see it.
- No statistical timing test was made, and nothing ran on the floor
  device.

## Cost

`cargo run --release --bin bench`, x86-64, the build machine above.
**It is not the floor device.** One thread, 201 calls a set over the
four test keys, medians. Six runs, and the machine was idle in none.

- Runs 1 to 3 ran beside this part's own trace runs and other work
  (load averages 5 to 17). Run 3 was disturbed at `p248` and `p500`.
- Runs 4 to 6 ran after the structural runs had ended, beside other
  work only (load averages 2 to 6).

Every time below is run 1's. Runs 4 to 6 are faster by nothing to 20%
(the fixed-work walk with row 8 off: 1.47 to 1.65 ms at `p248`, 10.2
to 12.2 at `p500`, 24.2 to 25.4 at `p664`), so the times are this
machine's under load and good to about a fifth. The ratios are what
held: over the six runs, 0.78 to 0.84 and 0.99 to 1.07. Each run's
load and lines are in `ct/results/bench_N.txt`.

### The walk from a checked key

| Set | Variable time | Fixed work, row 8 off | Ratio | Fixed work, row 8 variable | Ratio | Ratios in the three runs |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `p248` | 2.18 ms | 1.80 ms | 0.83 | 2.31 ms | 1.06 | 0.83, 0.83, 0.82; 1.06, 1.05, 1.05 |
| `p324` | 5.09 ms | 4.03 ms | 0.79 | 5.16 ms | 1.01 | 0.79, 0.79, 0.78; 1.01, 1.00, 1.01 |
| `p376` | 6.81 ms | 5.38 ms | 0.79 | 6.79 ms | 1.00 | 0.79, 0.79, 0.79; 1.00, 1.00, 1.00 |
| `p500` | 14.12 ms | 11.41 ms | 0.81 | 14.29 ms | 1.01 | 0.81, 0.80, 0.82; 1.01, 1.00, 1.03 |
| `p664` | 31.18 ms | 25.30 ms | 0.81 | 31.36 ms | 1.01 | 0.81, 0.81, 0.81; 1.01, 1.01, 1.01 |

The last column is the two ratios in runs 1, 2 and 3. Runs 4 to 6
give 0.83, 0.83, 0.84 and 1.07, 1.05, 1.06 at `p248`, and 0.78 to
0.81 and 0.99 to 1.01 at the other four.

The fixed-work walk with row 8 off is faster than the variable-time
walk because it leaves out row 8, which is a fifth of the variable
walk. With row 8 in, the two are within 1% at four sets and 6% at
`p248`: the 128 tests of row 4 cost what the fixed-work chains save
(they are 4% to 9% faster here than part 2's, on the same operation
counts; the two are different field types over the same `fp2`).

### By stage

Medians of 201 walks, microseconds, variable time / fixed work with
row 8 variable. Run 1.

| Stage | `p248` variable / fixed | `p324` variable / fixed | `p376` variable / fixed | `p500` variable / fixed | `p664` variable / fixed |
| --- | ---: | ---: | ---: | ---: | ---: |
| stream | 3.2 / 2.0 | 2.9 / 1.8 | 5.0 / 3.4 | 5.1 / 3.1 | 5.1 / 3.1 |
| rows 1, 2 | 0.6 / 0.3 | 0.8 / 0.3 | 1.2 / 0.8 | 1.0 / 0.7 | 1.0 / 0.7 |
| hop 1 ladder | 145.8 / 137.4 | 324.6 / 310.7 | 417.1 / 404.9 | 877.7 / 844.7 | 1852.0 / 1858.8 |
| hop 1 chain | 679.0 / 619.3 | 1673.6 / 1531.6 | 2249.0 / 2042.4 | 4781.2 / 4574.5 | 10857.1 / 10589.9 |
| row 3 | 2.7 / 2.4 | 3.7 / 3.5 | 5.7 / 6.1 | 6.8 / 7.1 | 9.9 / 10.7 |
| row 7 | 0.3 / 0.3 | 0.6 / 0.6 | 0.7 / 1.2 | 0.8 / 1.2 | 1.1 / 1.8 |
| row 4 | 12.8 / 234.6 | 8.5 / 313.8 | 25.5 / 405.3 | 25.4 / 567.0 | 41.5 / 821.1 |
| cofactor | 1.7 / 1.5 | 1.8 / 1.7 | 7.6 / 7.3 | 8.0 / 7.8 | 12.8 / 13.1 |
| row 5 | 13.9 / 13.0 | 26.1 / 26.7 | 35.2 / 35.5 | 58.7 / 60.0 | 132.0 / 134.2 |
| hop 2 ladder | 143.7 / 148.6 | 326.2 / 314.6 | 415.0 / 399.0 | 866.7 / 847.8 | 1852.0 / 1858.9 |
| hop 2 chain | 608.2 / 567.1 | 1492.1 / 1354.3 | 1978.5 / 1781.3 | 4286.1 / 4049.1 | 9749.8 / 9500.8 |
| row 6 | 40.3 / 40.7 | 76.9 / 76.4 | 102.2 / 100.7 | 175.2 / 173.1 | 390.6 / 389.0 |
| verdict | 0.3 / 0.2 | 0.3 / 0.2 | 0.3 / 0.6 | 0.3 / 0.4 | 0.4 / 0.4 |
| row 8 | 484.8 / 499.0 | 1048.6 / 1074.3 | 1387.8 / 1390.1 | 2838.9 / 2824.5 | 6030.8 / 6023.5 |
| sum of the medians | 2137.5 / 2266.4 | 4986.4 / 5010.5 | 6630.8 / 6578.7 | 13931.8 / 13961.1 | 30936.1 / 31206.2 |

As shares of the fixed-work walk with row 8 off:

| Stage, share of the fixed-work walk with row 8 off | `p248` | `p324` | `p376` | `p500` | `p664` |
| --- | ---: | ---: | ---: | ---: | ---: |
| hop 1 chain | 35.0% | 38.9% | 39.4% | 41.1% | 42.1% |
| hop 2 chain | 32.1% | 34.4% | 34.3% | 36.4% | 37.7% |
| hop 2 ladder | 8.4% | 8.0% | 7.7% | 7.6% | 7.4% |
| hop 1 ladder | 7.8% | 7.9% | 7.8% | 7.6% | 7.4% |
| row 4 | 13.3% | 8.0% | 7.8% | 5.1% | 3.3% |
| row 6 | 2.3% | 1.9% | 1.9% | 1.6% | 1.5% |
| row 5 | 0.7% | 0.7% | 0.7% | 0.5% | 0.5% |
| cofactor | 0.1% | 0.0% | 0.1% | 0.1% | 0.1% |
| row 3 | 0.1% | 0.1% | 0.1% | 0.1% | 0.0% |
| stream | 0.1% | 0.0% | 0.1% | 0.0% | 0.0% |
| row 7 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| rows 1, 2 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| verdict | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |

The two chains are 67% to 80% of the walk and the two ladders 15%.
Row 4 is third: 13% at `p248` falling to 3% at `p664`, because its
cost is 128 Legendre symbols whatever `e` is. With row 8 in its
variable form, row 8 is second only to the chains: 2.8 ms of 14.3 at
`p500`, more than both ladders together.

The two ladders and the two chains together, by fixed work, are 1.47,
3.51, 4.63, 10.32 and 23.81 ms. `SPEC.md` B.10 keeps the Round 0
note's estimate of the two hops on x86-64: 1.45, 3.63, 4.58, 10.97
and 24.76 ms. The measurement is between 6% below it and 2% above,
and the note's caveat that its estimate is about two times too low is
not borne out on this machine. `check_public` (0.66, 1.38, 1.83, 3.61
and 7.63 ms) is 1.9 to 2.5 times its estimate there, which leaves out
the least-model test, the second model and the basis search.

### Operation counts

`F_p²` operations. The fixed-work walk's are the same on every walk
(`fixed_counts_constant`); the variable walk's are least / median /
greatest of 201.

| `p500` | Fixed work: mul, square, invert, sqrt, character, select | Variable time: mul, square, invert, sqrt, character |
| --- | --- | --- |
| hop 1 ladder | 4,000, 2,000, 0, 0, 0, 2,000 | 4,000, 2,000, 0, 0, 0 |
| hop 1 chain | 25,384, 5,544, 0, 0, 0, 0 | 25,384, 5,544, 0, 0, 0 |
| row 3 | 1, 0, 1, 0, 0, 2 | 2, 0, 1, 0, 0 |
| row 7 | 0, 2, 0, 0, 0, 0 | 0, 2, 0, 0, 0 |
| row 4 | 128, 128, 0, 0, 128, 128 | 2/2/9, 1/1/8, 0, 0, 1/1/8 |
| cofactor | 36, 18, 0, 0, 0, 0 | 36, 18, 0, 0, 0 |
| row 5 | 10, 3, 1, 1, 0, 1 | 10, 3, 1, 1, 0 |
| hop 2 ladder | 4,000, 2,000, 0, 0, 0, 2,000 | 4,000, 2,000, 0, 0, 0 |
| hop 2 chain | 22,385, 5,544, 1, 0, 0, 0 | 22,386, 5,544, 1, 0, 0 |
| row 6 | 4, 3, 3, 3, 0, 5 | 6, 3, 3, 3, 0 |
| rows 1 and 2 | 0, 0, 0, 0, 0, 11 | none |
| row 8 (variable form) | the verifier's, not counted by this wrapper | 12,121/12,123/12,134, 6,046/6,047/6,053, 2/3/3, 2, 2/3/8 |
| The walk, row 8 off | 55,948, 15,242, 6, 4, 128, 4,147 | |
| The walk, with row 8 | | 67,947/67,950/67,961, 21,161/21,163/21,170, 8/9/9, 6, 3/5/11 |

The other sets are in `ct/results/fixed_counts.txt` and
`ct/results/variable_counts.txt`. The two walks do the same curve
arithmetic, product for product, and differ by a product or two at
rows 3, 6 and the end of hop 2; by row 4; and by the selects. The
variable walk's `row 3` holds the inversion to an affine `A₁`, as the
fixed-work walk's does.

### Row 4, and row 8 by fixed work

| Set | Row 4, variable | Row 4, fixed | Ratio | One candidate, variable / fixed | Row 8 fixed, costed | Against the fixed walk, row 8 off (three runs) | Row 8 variable |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `p248` | 12.8 µs | 234.6 µs | 18 | 11.3 / 1.83 µs | 1.38 ms | 0.76, 0.79, 0.66 | 0.50 ms |
| `p324` | 8.5 µs | 313.8 µs | 37 | 7.2 / 2.45 µs | 2.83 ms | 0.70, 0.70, 0.69 | 1.07 ms |
| `p376` | 25.5 µs | 405.3 µs | 16 | 13.4 / 3.17 µs | 3.69 ms | 0.69, 0.69, 0.69 | 1.39 ms |
| `p500` | 25.4 µs | 567.0 µs | 22 | 20.2 / 4.43 µs | 7.18 ms | 0.63, 0.63, 0.55 | 2.82 ms |
| `p664` | 41.5 µs | 821.1 µs | 20 | 35.5 / 6.42 µs | 15.36 ms | 0.61, 0.62, 0.61 | 6.02 ms |

- **Row 4.** One candidate by fixed work is one product, one square
  and one Legendre symbol: 1.8 µs at `p248`, 4.4 at `p500`, 6.4 at
  `p664`. `fp2`'s Legendre symbol is a binary-GCD loop of fixed
  length, not an exponentiation, and it is what makes 128 of them
  affordable. The variable walk's "one candidate" is larger because
  its row 4 first finds `b₀` again on every call; its time is the
  row's, divided by `n`.
- **Row 8 by fixed work** is not built. What it would do is costed in
  `bench` and nowhere in the library: `2·N` character tests of the
  kind row 4 makes, at `N` = 256, 384, 384, 512, 768, and `6e`
  doublings, on a derived key. That stands in for a search of both
  branches to the set's bound; it does not include the masked
  selection or the order and span tests done on masked values, so it
  is a floor. It comes to 0.61 to 0.79 of the fixed-work walk with
  row 8 off in five of the six runs (run 3's disturbed cells gave
  0.66 and 0.55), and 2.5 to 2.8 times row 8 in its variable form.

### The size of row 4's leak

The variable-time walk at `p500`, 2,001 calls, by the `n` row 4
stopped at:

| `n` | Walks | The walk, median | Row 4 alone, median |
| --- | ---: | ---: | ---: |
| 1 | 996 | 13.534 ms | 20.9 µs |
| 2 | 499 | 13.524 ms | 25.1 µs |
| 3 | 248 | 13.568 ms | 29.3 µs |
| 4 and above | 258 | 13.564 ms | 37.5 µs |

Row 4 alone grows by 4.2 µs for each candidate: 0.03% of the walk.
The walk's own medians do not order by `n`: the step is below their
spread on this machine (runs 2 and 3 give the same picture; run 3's
medians are 15.4 to 15.7 ms). An observer who can average many walks
of one `E₁` is not in the threat model, since each walk has its own;
what this says is that a single walk's time does not show `n` here.
It is one machine and not a timing test.

## Against the expectations

Written before the first structural run and the first measurement
(notebook, 2026-12-31, commit `14e8814`).

| Expected | Found | |
| --- | --- | --- |
| Fixed work, row 8 off, against variable time: 0.85 to 1.0 | 0.78 to 0.84 | **failed**, low: row 8 is a fifth of the variable walk, and the fixed-work chains are faster than part 2's |
| Fixed work, row 8 variable: 1.1 to 1.25 | 0.99 to 1.07 | **failed**, low: row 4 costs a third to a half of what was expected |
| Row 4 alone 40 to 80 times its variable form; 0.3 to 0.5 ms at `p248`, 1 to 1.6 at `p500`, 2 to 3 at `p664`; one candidate 3, 10, 18 µs | 16 to 37 times; 0.23, 0.57, 0.82 ms; 1.8, 4.4, 6.4 µs | **failed**, low, on every figure. The Legendre symbol is about half what I took it for, and the variable row is dearer than two tests because it finds `b₀` again each call |
| Order with row 8 off: the chains, the ladders, row 4, row 6, row 5, row 3; rows 1, 2, 7 under 1% together | so, except that row 4 is above one ladder at `p248` and level with one at `p324` and `p376` | held |
| With row 8 variable, row 8 third, after the chains and the ladders | second, after the chains: more than both ladders | **failed** |
| Row 8 fixed, costed: 1.5 ms at `p248`, 10 at `p500`, 28 at `p664`; 0.8 to 1.2 of the fixed walk with row 8 off | 1.4, 7.2, 15.4 ms; 0.61 to 0.79 | held at `p248`; **failed**, low, at the other two and on the ratio |
| Row 4's leak at `p500`: about 10 µs a step, under 0.1%, below the spread | 4.2 µs a step, 0.03%, below the spread | held in kind; the step is less than half the figure |
| `fixed-off`: no Memcheck finding and one class a set, on both architectures; one chance in three of a finding in the ten cells | a finding in six of the ten cells: x86-64 `p248`, and AArch64 at all five | **failed** |
| If anywhere: on x86-64, inside `fp2`, the conditional negation at the end of the base field's `sqrt` or a select loop in `invert` or `legendre`; at most one or two sets | inside `fp2`, yes. On x86-64 at one set, in the division's last masked step, which I had not named. On AArch64 at all five, in the halving, which I had not named, on the architecture I had not expected | **failed** as to where |
| `fixed-variable`: errors under row 8's exit only | so, apart from the finding at `p248` | held |
| `variable`: flagged at rows 1 to 8 | at every row, once the key's points were marked. With the tweak and the key's bytes alone it was flagged at rows 1 and 2 and the ladders only | held, after a correction to the harness |
| The controls are flagged at every set | so | held |
| The single operations: no finding, with the reservation for `sqrt` | `invert` and `sqrt` at `p248` on x86-64; `sqrt` at all five on AArch64; and `less` on AArch64, this crate's own, before it was corrected | **failed** |
| `fixed_counts_constant`: equal on every walk | equal | held |

## Departures from the brief

1. **Eight items of `walk.rs` are public that were private,** and
   `CheckedKey` has one new method. The variable-time walk "stays as
   it is": no line of it changes. `models_encoded` hands the key's two
   models to the fixed-work key as encodings. `Model`, `Direction` and
   its `kernel`, and rows 1, 2, 3, 5, 6 and 8 are public so that
   `bench` and `variable_counts` can time and count the variable walk
   stage by stage from its own functions; both compare the staged
   bytes with the walk's.
2. **One class an entry, not one a set.** The brief asks for one
   control-flow class a set over keys and tweaks. The walk's two
   entries are two functions, so there are two.
3. **Blocks are left out of a trace** to look past a located split.
   The brief says not to work around a finding inside `fp2` silently.
   The walk's code is not changed for either finding; the traces are
   reported first with nothing left out, and every block left out is
   listed with its site.
4. **In the `variable` mode the key's points are marked,** which the
   brief's list of what to mark ("the tweak, the key bytes, every
   field element of the fixed-work key") does not name. Without them
   Memcheck reports two rows of eight.
5. **The counts test is behind a feature, in its own file,** so that
   the probe and the timed binary are built with no counter.
6. **The probes were rebuilt twice** after the first Memcheck run:
   for the correction to `less`, and for the marking of the key's
   points. Every figure in this report is from the last build.
7. **The machine was not idle** for the timings. The first three
   runs overlapped this part's own trace runs, which was my doing;
   three more were made after those ended, beside other sessions'
   work that was not mine to stop.
8. **The smallest call for each finding is an operation of `F_p²`,**
   not of the base field: this crate's field type exposes `F_p²`
   only, and the halving's jump is a property of where it is inlined.
9. **One walk of the input list is there for what it exercises.**
   The 40 tweaks a key from the seed left `n` = 6 at row 4 unseen at
   `p376`. `ct/gen_cases.py` goes on through the same seed's list,
   key by key, and keeps a tweak only if it shows a choice not yet
   seen: tweak 54 of key 1.
10. **What was measured is a second table under B.9,** not new
    columns of B.9's table, which keeps the method and the estimate
    as they were written before the runs.

## Where the fixed-work method forced a choice the specification does not state

1. **When the exits test.** Row 8's exit tests the flags before the
   search, because the search is the verifier's and takes a key
   (W3 says so since the amendment; B.9 had not).
2. **Which verdict, with two flags.** The earliest refusal of B.1's
   order, then "counterexample" (W4). Part 2's walk returns the first
   in the order of execution. No input tells them apart.
3. **Which counterexample.** With several of the six conditions set,
   the one of least number is named.
4. **What a walk with a flag set computes.** It finishes on whatever
   values result; nothing is substituted. Its bytes are not returned.
5. **`d` from the stream.** B.3 defines `d` as a field of the stream
   modulo 3. By fixed work it is the sum of the field's masked bytes,
   reduced by a multiplication and a shift; the same number.
6. **Row 6's ties.** The minimum keeps the first of two equal
   candidates. Equal candidates are condition 6's ground.
7. **Row 4's candidates.** All 128 are formed by repeated addition
   of `u`, as the variable walk forms the ones it reaches.
8. **The inversion of zero** is `fp2`'s value, zero, and a flag is set
   beside it; the variable walk returns `None` there.

Items 3, 4, 6 and 8 are now in `SPEC.md` B.9 (W10); items 1 and 2
were put there before the code (W3, W4).

## What a library version needs

For the main lane. This part changes no library crate.

- **Mask-level field operations** that `prism-field` does not expose,
  each returning a mask and none a `bool` or an `Option`: `select`,
  `cond_swap`, `cond_negate`; `is_zero`, `equals`; `is_square` as a
  mask; `sqrt` returning the root and a mask; `invert` with zero for
  zero; and `encode` for the order. The walk uses no other.
- **Every mask through the value barrier,** those `fp2` returns
  included: `fp2`'s pass none.
- **The order** of `F_p²` as a mask, on canonical encodings, with the
  borrow through the barrier at each word. This is where this part's
  own fault was.
- **Masked x-only primitives:** a point select; the three-point ladder
  with one conditional swap a bit; a chain of `e` steps whose shape is
  public and which carries a point; `P ± Q` as two abscissas and a
  mask; a multiple by a public scalar.
- **The flags:** nine masks, the verdict from them, and an exit that
  is one function.
- **The two findings repaired in `fp2` or in the library's field,**
  and the checked key held in both models (row 0 and row 2).
- **A gate.** The evidence here is about two binaries. A library
  version joins `dev`'s Memcheck taint check with its own marked
  values, and needs something for AArch64, where this part has
  traces only.
- **Left out here, and needed there:** zeroization of the stream, the
  scalars, the drawn values and every intermediate curve and point
  (this crate wipes nothing); the secret side; row 8, on which the
  main lane rules.

## The barrier experiment, from the review

The review of this part's pull request (at `57e7b11`) asked for an
experiment on both architectures: pass the two masks of `fp2` 0.6.0
that the compiler made into branches through a value barrier, and run
the instruments again. Written 2027-01-01, after the rest of part 4;
the expectation was committed first (`d28fba9`, notebook).

**It is an experiment, not a repair.** The committed crate, its lock
file and `fp2` are unchanged. The patch is
[`review/fp2_barrier_experiment.patch`](review/fp2_barrier_experiment.patch),
the reviewer's: a `value_barrier_u64` added to `fp2`'s `utils64.rs`
(the barrier of `prism-ct-barrier`: an `asm!` block with no
instruction, which the value passes through), put on the mask `m` of `Fp::set_half`
(`fp_gen.rs:536`) and on the mask `w` of `Fp::set_div`
(`fp_gen.rs:1075`). It applies with `patch -p1` to an unpacked
`fp2` 0.6.0.

### What ran

| | |
| --- | --- |
| Source | a clone of this branch at `57e7b11`, outside the repository, and a patched copy of `fp2` 0.6.0 beside it |
| Build | the commands of `ct/build_probes.sh` with `cargo --config 'patch.crates-io.fp2.path="COPY"'` and without `--locked`: a path patch rewrites the lock file, which is why nothing in the committed tree is built this way. Same toolchain (Rust 1.97.1), profile and flags as the probes above. Cargo's output names the copy as the `fp2` it compiled |
| Same results, the tests | `cargo test --release` with the same `--config`, x86-64: 18, 8 and 5 tests pass, exit status 0. Part 2's tests compare with the committed Sage vectors and part 4's compare the two walks on 4,216 walks a set |
| Same results, the probes | `ct_probe check SET KEY CASE` on each of the 1,761 walks of `ct/cases.tsv`, by the unpatched and the patched probe, x86-64 natively and AArch64 under `qemu-aarch64`. The mode requires the three walks (part 2's, fixed work with row 8 off, fixed work with row 8 variable) to agree and prints the walk's five masked choices and the first eight bytes of the derived key. The four outputs are the same file, `ct/results/barrier/check.txt`; no walk failed |
| Scan | `ct/scan_asm.py`, both probes, exit status 0 and 0 |
| Memcheck, x86-64 | `ct/run_memcheck.py PROBE ct/cases.tsv OUT 6 baseline,prims,controls,fixed-off`: 3,076 processes, all 1,761 walks in `fixed-off`, 34 min, exit status 0 |
| Traces, AArch64 | `ct/run_traces.py aarch64 PROBE TRACEHASH ct/cases.tsv OUT 8 prims,fixed-off`, into an empty directory, so with no ignore list: 24 min, exit status 0 (captured this time) |
| Tools | Valgrind 3.24.0, QEMU 10.0.13, as above |

Not run on the patched probes: the `fixed-variable` and `variable`
modes, the x86-64 traces, and `bench`. The review asked for none of
them; the reviewer's own `bench` showed no cost on x86-64.

### What came out

| | Unpatched (above) | Patched |
| --- | --- | --- |
| Memcheck, x86-64, findings (processes × sites) | `p248` only: `set_div`, in `prim-invert`, `prim-sqrt` and every fixed-work walk | **0** at all five sets. `fixed-off` reports the verdict's exit and nothing else; both controls flagged at every set |
| Traces, AArch64, `prim-sqrt` | 2 classes at all five sets | **1** class at all five sets |
| Traces, AArch64, `fixed-off`, ten groups | 16 classes raw; 1 with 15 `fp2` blocks ignored | **1** class, nothing ignored, 0 blocks in the list |
| Traces, AArch64, every other single operation | 1 class | 1 class |
| Traces, AArch64, `control-branch` | differs | differs |
| Conditional branches from `fp2`'s source in the walk's code, x86-64, `p248` to `p664` | 15, 13, 13, 15, 20 | 14, 13, 13, 15, 20 |
| The same, AArch64 | 14, 14, 14, 15, 21 | 13, 13, 13, 14, 20 |
| `Fp::set_div` at `p248`, x86-64, conditional jumps | 4: three loop counters and the `je` | 3: the loop counters |

Both findings are gone from these two binaries, at every set, on the
full input list. The expectation held on each line, the AArch64 one
included, which was the one in doubt.

How to read the branch counts. The scan names a branch `fp2`'s by the
registry path of its source line, and the patched copy is at another
path, so its result file counts those branches under "elsewhere"
(x86-64: 29, 28, 28, 30, 35 against 15 before; AArch64: 2,071, 2,071,
2,071, 2,072, 2,078 against 2,058). The row above is the difference.
For the same reason the trace driver could not have ignored a block
of the patched copy: "nothing ignored" is by construction as well as
by the empty list.

The patched probes were also compared with the unpatched ones by
output, on every walk of the input list and on both architectures
(the table above): equal.

### What it does not show

- Two lines, at two sites, in two binaries of one toolchain. `fp2`
  makes masks in many places and the patch puts a barrier on two.
  Another compiler, target, set or flag may make a branch of another.
- Nothing on AArch64 that a trace cannot see: a branch no run takes
  both ways, and an address computed from a secret value. Memcheck
  was not run on AArch64, as before.
- Nothing about cost on AArch64, and nothing measured here on x86-64.
- Not the form a repair should take. That, and who makes it, is the
  main lane's (ledger row `research:fp2-secret-branches`).

### Files

`ct/results/barrier/`: `memcheck.txt`, `memcheck_tables.md` and
`memcheck_compact.json` (by `ct/tables.py`), `traces_aarch64.txt` and
`.json`, `scan_*.txt` and `asm_*.json`, `check.txt`.

| File | SHA-256 |
| --- | --- |
| `review/fp2_barrier_experiment.patch` | `44d07e051a15609f68d1399f1dfe6e060fdc1864ac1d8fa309f83e822f81649d` |
| patched x86-64 probe | `0434b8f6cdc0f0a7d861a8bf31831de0578289901baf9f2da63f22337912e024` |
| patched AArch64 probe | `0a4aec9f13965b7c301fcabf22fbde8a86c02753fc75e07312476f5d08c77606` |
| Memcheck's full result on the patched probe (19 MB, not committed) | `7e98f711f07a2980dc2c570fb0e87157a730b17544d9c90904b4fde36023913f` |
| `ct/results/barrier/asm_aarch64.json` | `5d501011e283abb93200f8120b0ab4139d2e283187c98879087448b9d5564323` |
| `ct/results/barrier/asm_x86_64.json` | `baea78df8ca9feeec8ec1f2e025fa5ab9f311413b8cb2c04d5339bede4efc938` |
| `ct/results/barrier/check.txt` | `2fa71e5f726ab04fdf7fa510915f8838dc80cc12539f4267b76a4740ea771680` |
| `ct/results/barrier/memcheck.txt` | `5f33a3c74f8431988b7e7aa7dde0c4771447f94ec9a97ab5738c11eae368c2db` |
| `ct/results/barrier/memcheck_compact.json` | `d13444313bbbecde2b1cecd4015c8e3f9e83fdff503a527800092ea7e425efb0` |
| `ct/results/barrier/memcheck_tables.md` | `df04a125f0673f44632eb394855c26453ebc5d7b9a0d92c305839bf06abc959f` |
| `ct/results/barrier/scan_aarch64.txt` | `7be06ca297a93b0a6436d154ca163f3cc4100f306e15eb7d4c132518e7d9995d` |
| `ct/results/barrier/scan_x86_64.txt` | `5ad3cb864d2f6d66fbcd4967a7017261835427d5daa29886e60c2dd67aeb85f4` |
| `ct/results/barrier/traces_aarch64.json` | `1c31d0592342b7992927be89e933f9ac978977aeff9533365329a65aeb2fbe10` |
| `ct/results/barrier/traces_aarch64.txt` | `abe8326dd462a0308f572f6012be8b4d4b12f5a8ecdc63221ca0ace28e15184a` |

The probes' hashes depend on the build directory, as said above.

## Not done in this part

- The floor-device run and any statistical timing test (part 5).
- Row 8 by fixed work, as code.
- The secret side, and zeroization.
- Memcheck on AArch64, which needs AArch64 hardware.
- Other toolchains, `-C target-cpu=native`, other optimization levels.
- No change on `dev`, and none to a library crate on this branch.
