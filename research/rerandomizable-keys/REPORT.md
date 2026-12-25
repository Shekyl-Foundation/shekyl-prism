# Rerandomizable keys, part 2: what was run

Part 2 of the rerandomizable-keys research line. It implements
`check_public` and `rerandomize_public` of `SPEC.md` (sections B.1 to
B.7) twice, in Sage on full points (`sage/`) and in Rust on abscissas
(`rust/`), and compares them. Written 2026-12-25.

Nothing here is for use. Both implementations are variable-time and make
no constant-time claim. Unforgeability under derived keys is not proved
(`SPEC.md` section E), the positive control is not run (part 3), and no
figure below is the floor device's (part 5).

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
- The positive control (part 3).
- Anything on the secret side: no signer produced or used a derived key.
- No change on `dev` and none to a library crate.
- No run on the floor device (part 5).
- No second human author. A second reader wrote the third
  implementation; see above.
