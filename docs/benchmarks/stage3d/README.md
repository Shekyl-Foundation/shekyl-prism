# Stage 3 part 3d: the measurements of the norm equation (F10)

**Counts, not times.** Every figure here is a count over public fixtures. The streams are SHAKE256 of fixed labels and no key is made, so the files do not depend on the machine, its load or the number of threads. Nothing here is a bound on a rate, and nothing here is a statement about timing.

## What the files are

`<set>.tsv` is what the ignored test `measure::tests::<set>` of `prism-norm-equation` printed, its tab-separated lines and nothing else:

```text
cargo test --release --locked -p prism-norm-equation --lib -- --ignored --nocapture --exact measure::tests::p248 | grep -P '\t' > docs/benchmarks/stage3d/p248.tsv
```

They were made at commit `901d22b`. The module's documentation (`prism-norm-equation/src/measure.rs`) says what each line is. The inputs are the 512 keys and 4,096 signing intersections a set that part 3c measured F9 on (`docs/lab/NOTEBOOK.md`, 2026-12-25); a run fails before its first call of F10 unless it counts two of that entry's figures again.

**Three checks that the files are what the command gives.**

- Two machines give the same file: `p324` at `901d22b`, and `p248` at the earlier commit `05aa26f` at 8 and at 12 threads.
- The harness at `05aa26f` had four arms and no split by the parity of `n`, and all five sets were run there. With the lines of the fifth arm, of the split, of the witnesses against the plain arm's and of the third condition's count taken out, each file here is the output of `05aa26f` at its set, byte for byte. So the third switch and the search as pull request 97 restructured it (`fc72657`) change no count of the arms that were there before, at any set.
- `p248` was run again at three other commits, and each output is the `p248.tsv` here, byte for byte: `0603412`, before the search was restructured; `ec19608`, where the harness gained its check of each kind of discard; and `b228447`, where a generator's cap became a type that has no zero.

## The tables

```text
python3 -B -S scripts/stage3d_tables.py
```

prints the tables from these files, and `TABLES.md` here is that output, committed. With `--check`, which CI runs, it holds `TABLES.md` to what it prints and holds the identities the counts satisfy: every pass ends in exactly one way, and every generator in exactly one way unless the cap `passes` of its call stopped it, a witness is one of step 7's three acceptances, an arm's split by the parity of `n` adds up to the arm, and where `n` is odd the arm `derived` is the arm `sum`. The notebook's entry is `docs/lab/NOTEBOOK.md`, 2027-01-01, "Stage 3 part 3d, second pull request".

## What is measured

`docs/SIGNER_SPEC.md` 3.10, the three rows of part 3d: F10 as 3.6 has it, on each key and each signing intersection at `t = e` and `t = e − 2`; the discard rate of a signing draw for each of 32 keys on 256 further challenge ideals; and the same calls with two conditions of the reference switched on (O-3.3), and with the refusal 3.6 derives from the sum modulo 8 (the arm `derived`; 3.6 does not take it). The switches are reachable only from the crate's own tests.

**What the harness is held to.** Two ignored tests of the same module, which CI runs in release by name: on a set's first key and first intersection the plain arm counts what the public function counts (`measure::tests::public_path_at_every_set`), and each kind of discarded draw is made to happen and is counted under its own name, the kinds in unequal numbers (`measure::tests::each_kind_of_discard_is_counted_at_every_set`), so the zeros in the files are counts and not a counter that cannot move.
