# Rerandomizable keys (research line)

Research line for Shekyl PRISM. PRISM is the scheme of ePrint 2026/443
(Basso, Borin, Castryck, Corte-Real Santos, Invernizzi, Leroux, Maino,
Vercauteren, Wesolowski); `shekyl-prism` implements it. This folder does
not change the verifier, the signer, the signature format or any
parameter set, and nothing in it is on `dev`.

Status: **in progress.** Parts 1 to 3 of 5 are here: the research
specification, amended since (its "Amendments" list); two
implementations of the public walk that agree byte for byte; and the
positive control, a committed signature carried across the walk with
the library's verifier judging each step. [`REPORT.md`](REPORT.md) is
what parts 2 and 3 ran and found.

**Nothing here is for use.** Both implementations are variable time.
The secret side does not exist, unforgeability under derived keys is
not proved, and no outside review has happened.

## Question

Can a Shekyl PRISM public key be rerandomized by anyone who holds it and
a 32-byte tweak, into a derived key that the owner of the secret key can
sign under and that an observer cannot link to the original? The
construction is a non-backtracking walk of two hops of degree `2^e` from
the key's curve, after ePrint 2026/1169 (Basso, Borin, Corte-Real
Santos, Dartois, Invernizzi, Maino, Pedersen, Seck). On `dev` this is
ledger row O52 and `docs/DESIGN_NOTE_ROUND0.md`.

## Not the same thing as `secret-ideal-rerandomization/`

[`../secret-ideal-rerandomization/`](../secret-ideal-rerandomization/)
has a similar name and answers a different question. It draws a fresh
equivalent secret ideal `J = I·β̄/N` for each signature, as a
side-channel defence. The key's curve, and so the public key, does not
change. Here the public key changes: the derived key is another curve.
Neither folder depends on the other.

## Parts

| Part | What | Status |
| ---: | --- | --- |
| 1 | The research specification, and the mixing table | merged (#82) |
| 2 | The public walk in Sage and in Rust, agreeing byte for byte | merged (#87) |
| 3 | The positive control: a signature moved across the walk | this pull request |
| 4 | The fixed-work walk | not started |
| 5 | The floor-device run | not started; on Rick's word |

## Files

| File | What |
| --- | --- |
| [`SPEC.md`](SPEC.md) | The specification: `check_public` and `rerandomize_public` to the byte; the mixing bound; what `rerandomize_secret` asks of the Rust signer; the security statement and the status of each step of its proof; the positive control as a procedure; the named tests for parts 2 and 3; corrections to the Round 0 note. |
| [`REPORT.md`](REPORT.md) | Parts 2 and 3: what was run, on what, and what came out, with the commands and the hashes. |
| [`mixing_table.py`](mixing_table.py) | Prints the tables of `SPEC.md` section C from Theorem 1 of ePrint 2026/1169, with exact integers. Standard library only. |
| [`sage/walk.py`](sage/walk.py) | The Sage reference: `check_public` and `rerandomize_public` on full points of Sage's own curve objects. |
| [`sage/toy.py`](sage/toy.py) | The toy-prime tests, with the recurrence on Montgomery coefficients that `walk_uniform_toy` counts against. |
| [`sage/agree.py`](sage/agree.py) | Writes the test keys, the refusal cases and the walks the Rust is compared with; runs the five-set tests that need full points. |
| [`sage/shards.py`](sage/shards.py) | Runs tasks in child interpreters. |
| [`sage/run_container.sh`](sage/run_container.sh) | Runs one step in the pinned Sage image and keeps its log and provenance. |
| [`sage/control.py`](sage/control.py) | Part 3's mover: carries a committed signature across the walk one step of degree 2 at a time, on full points, and puts the four candidates of each step to the judge; then carries the moved signature back along the dual walk the same way. |
| [`sage/run_control.sh`](sage/run_control.sh) | One run of the positive control: the mover in the pinned Sage image and the judge on the host, joined by two named pipes. |
| [`review/control_check.py`](review/control_check.py) | The reviewer's check of part 3: the 24 derived keys by `third_walk.py`, and the 255 changes of a signature's points that keep the verifier's kernels, put to the judge. Needs pycryptodome and the judge built. |
| [`review/third_walk.py`](review/third_walk.py) | A third implementation of the walk, written by the reviewer of part 2 from `SPEC.md`, in plain Python. Needs pycryptodome. |
| [`stream_vectors.py`](stream_vectors.py) | Writes `vectors/stream.tsv` with the Python cSHAKE256 of `scripts/challenge_scalar.py`. Standard library only. |
| [`rust/`](rust/) | The Rust walk: a standalone crate, on abscissas, with its own arithmetic. `src/walk.rs` is the walk, one function a row of `SPEC.md` B.9; `tests/part2.rs` is the named tests; `src/bin/agree.rs` and `src/bin/bench.rs` are the agreement run and the timing. For part 3: `src/bin/judge.rs` is the library's verifier behind three requests, `src/bin/plan.rs` picks the signatures and tweaks, and `tests/part3.rs` puts every moved signature to the verifier again without Sage. |
| [`vectors/`](vectors/) | `keys.tsv`: 4 test keys a set. `<set>.tsv`: 24 walks a set from the Sage reference, every intermediate value. `refusals.tsv`: the refusal cases and the Sage reference's verdicts. `stream.tsv`: the stream and its fields. `control_plan.tsv`, `control.tsv`, `control_steps.tsv`: part 3's runs, its 24 moved signatures with their verdicts and the round trip's, and the record of every step, forward and backward. |

## The test keys are test inputs only

`vectors/keys.tsv` has four keys a set. At `p248`, `p376` and `p500`
they are committed keys of `prism-vectors`, moved to their least model.
At `p324` and `p664`, which have no signer, each is the end of a fixed
public walk of 512 steps of degree 2 from `A = 6`, chosen by a hash of a
label. Anyone can retrace that walk, so **the endomorphism rings of
those eight curves are known**. They exercise the public walk and
nothing else.

## Running it

The Sage steps run in the image `scripts/sage/run_container.sh` pins,
by digest. Each writes `target/<run>/run.log`, `status` and
`provenance.txt`; `target/` is not committed.

```
sage/run_container.sh RUN toy 14         # the toy-prime tests
sage/run_container.sh RUN checks 14      # q_is_above_zero, model_is_pinned, at the five sets
sage/run_container.sh RUN keys           # rewrites vectors/keys.tsv
sage/run_container.sh RUN refusals       # rewrites vectors/refusals.tsv
sage/run_container.sh RUN vectors 14     # rewrites vectors/<set>.tsv
sage/run_container.sh RUN agree-1000 15  # 1,000 tweaks a key into target/RUN/walks/
python3 stream_vectors.py --check        # vectors/stream.tsv is what the script writes
```

The third implementation, written in review, with Python 3 and
`pip install pycryptodome` (a virtual environment will do):

```
python3 review/third_walk.py compare p248 vectors/p248.tsv   # every column of a walks file; one set a call
python3 review/third_walk.py refusals vectors/refusals.tsv   # both verdicts of every refusal case
python3 review/third_walk.py emit p248 IN.tsv OUT.tsv        # walks for set<TAB>key<TAB>tweak lines
```

The positive control of part 3. The judge is built first, and each run
is one line of `vectors/control_plan.tsv`:

```
(cd rust && cargo build --release)
rust/target/release/plan > vectors/control_plan.tsv           # the inputs and the tweaks
sage/run_control.sh SET VECTOR TWEAK KIND DERIVED             # one run, forward and back, into target/control/
```

Then, in the pinned image with the repository mounted at `/workspace`
(as `sage/run_control.sh` mounts it), from `sage/`:

```
sage -python control.py collect ../vectors/control_plan.tsv ../target/control ../vectors
```

The reviewer's check of part 3, with the judge built and pycryptodome
installed:

```
python3 review/control_check.py derived   # the 24 derived keys, by the third implementation
python3 review/control_check.py family    # 255 changes on each of 30 signatures; 15,330 verifier calls
```

The Rust, from `rust/`, with the toolchain its `rust-toolchain.toml`
pins:

```
cargo test --release                       # the named tests, on vectors/
cargo run --release --bin agree -- ../target/RUN/walks   # walk_agrees
cargo run --release --bin bench            # medians on this machine
```

`agree` names the first walk that differs and its first differing
value, and exits with status 1.

## The Rust crate's dependencies

`rust/` is not a member of the workspace. It depends by path on this
branch's `prism-field`, `prism-isogeny` and `prism-verify`, and on
`sha3` at the workspace's pin.

| Path | Tree or blob at `research` `85316eb` | At `dev` `66d5a2d` |
| --- | --- | --- |
| `prism-field` | `66ebda7d498d` | the same |
| `prism-isogeny` | `4d7fd4f6a665` | the same |
| `prism-verify` | `8406d7d2e9c9` | `34ccc15d7ad4` |
| `prism-verify/src/basis.rs` | `dbf530226b86` | the same |

`prism-verify` differs between the two branches in its primality test,
its binaries, a test and one line of `challenge.rs`. The walk uses
`basis.rs` and `prepared.rs` and the error type; `git diff 66d5a2d
85316eb -- prism-verify` lists neither file.

The crate takes `PreparedKey::prepare` for row 6 of `check_public`, and
`torsion::even_basis` only to compare the walk's second point with the
verifier's. Its doubling, addition, ladders and isogenies are its own;
the library's are private and stay so.

For part 3 the crate enables `prism-verify`'s feature
`research-reduced-width` and calls `verify` and
`research::verify_scalar`. `REPORT.md` compares the verifier on this
branch with `dev`'s, file by file.

## What parts 1 to 3 establish, and what they do not

- The function from `(set, key bytes, tweak)` to derived key bytes is
  defined (`SPEC.md`) and implemented twice. The two implementations
  return the same bytes and the same intermediate values on 20,000
  walks, 4,000 at each of the five sets, and neither refused one
  (`REPORT.md`).
- One author wrote both from one reading of the specification. A
  second reader wrote a third in review (`review/third_walk.py`), and it
  agrees on the 120 committed walks and the 245 refusal cases. Seven
  hand-made faults in the Rust were each found by the comparison.
- At three toy primes the walk reaches each curve as often as a count
  that uses no point and no isogeny code says it should, over every
  walk from nine keys.
- Theorem 1's own formula gives 115, 153, 177, 239 and 321 bits of
  statistical distance at the five sets for two hops. The figures on
  `dev` (118, 157, 180, 243, 325) are a rounded condition and are 2.5 to
  3.2 bits too high.
- Both candidates for the walk's `Q` are above `(0,0)`, on the 113
  distinct committed keys and the 20 test keys. A key `check_public`
  accepts is supersingular (derived, `SPEC.md` B.2).
- On one build machine, variable-time, `rerandomize_public` takes 2.5 ms
  at `p248`, 17.9 ms at `p500` and 39.5 ms at `p664`. That is not the
  floor device.
- Unforgeability under derived keys is **not proved**, here or anywhere.
  `SPEC.md` section E lists the six steps and where each stands.
- A signature moves across the walk. On 24 runs at `p248`, `p376` and
  `p500`, a committed signature was carried from its key to the derived
  key one step of degree 2 at a time; at each of 17,984 steps exactly
  one of four candidates passed the library's verifier at the old
  scalar. The moved signature satisfies the relation under the derived
  key, and `verify` refuses it there because the key's bytes are in the
  challenge: `Composite` on 18, `Image` on the 6 whose degree is prime.
  That is an instance, on these runs, judged by the verifier. It is not
  a proof. Carried back along the dual walk the same way, each
  moved signature returns to the committed one, byte for byte; those
  are images of signed signatures, not forgeries.
- No signer has produced or used a derived key.
- Neither implementation is constant-time, and no fixed-work walk
  exists.
