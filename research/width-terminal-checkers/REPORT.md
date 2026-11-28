# Width checker (D16 / O39) and terminal-state test (O47)

Branch `exp/width-terminal-checkers` off `research` at `1cc5d26`. Rick's t61u,
direction 2 of the t60u survey. Everything here reads `dev` at `fcca2ea` and
changes nothing on it. Research only: no constant-time or security claim.

## 1. Results in one place

**D16 / O39. No violation at any set.** Every ordinary (non-modular) value
that `GuardedIdeal::admit` or `::intersection` computes on an admitted input
has a proven bound below its container at all five sets. An adversarial
boundary search reaches that bound, or comes within one bit, for every site
but two. Those two are bounded loosely on purpose: the HNF-column membership
dividend (proven for any normal form, attained only on the generic shape) and
`det(u, v)`.

The tight places are not the `2W`-limb products the ledger worries about. They
are the **`W`-limb values of the intersection**: the carried norm `T = N·q`
and the output coordinates.

| Set | `admit`: largest value (the guard's comparison), attained / proven / `128·W` | `admit` margin | `intersection`, `2W` (Montgomery `q·lo`) | `intersection`, `W`: `T = N·q` | `W`: coordinate of `first` / `second` | Tightest margin |
|---|---|---:|---|---|---|---:|
| P248 | 587 / 587 / 1,408 | 821 | 1,195 / 1,408 | 649 / 704 | 638 / 638 of 704 | **55** (`T`) |
| P324 | 736 / 736 / 1,792 | 1,056 | 1,539 / 1,792 | 838 / 896 | 827 / 827 of 896 | **58** |
| P376 | 851 / 851 / 2,048 | 1,197 | 1,771 / 2,048 | 971 / 1,024 | 960 / 960 of 1,024 | **53** |
| P500 | 1,095 / 1,095 / 2,688 | 1,593 | 2,339 / 2,688 | 1,280 / 1,344 | 1,269 / 1,269 of 1,344 | **64** |
| P664 | 1,423 / 1,423 / 3,456 | 2,033 | 3,051 / 3,456 | 1,690 / 1,728 | 1,679 / 1,679 of 1,728 | **38** |

All figures are bits. The margins are structural: `T` has `64·W − (B + 2e − 5)` spare
bits, so a change to `Q4_SLACK_BITS` (A2) or to the limb width moves them
one for one. The tightest margin is **38 bits at P664**. Not violated, but it
is the place to look first if `B` grows.

**Against dev's unproved derivation (SIGNER_SPEC 2.2.4, 2.4.1; LEDGER O39):**

- **The spec's rows are right.** Each row it gives is reproduced, and the
  derivation's ranking is confirmed: A11's comparison `p·(1024·N)²` is
  admission's largest product. The rows are:
  - A4 dividend: 452 / 563 / 650 / 833 / 1,079, attained.
  - A8 dividend on the generic shape: 340 / 414 / 472 / 594 / 758, attained.
  - Guard: 587 / 736 / 851 / 1,095 / 1,423, attained.
  - `q·c`: 638 / 827 / 960 / 1,269 / 1,679, attained.
  - `T`: 649 / 838 / 971 / 1,280 / 1,690.
  - Montgomery `q·R`: 1,195 / 1,539 / 1,771 / 2,339 / 3,051, attained.
- **"Largest product near `2.5·L + 79` bits" (ledger O39) is a loose
  over-bound for admission, and it does not hold for the intersection.**
  - *Admission.* Its largest value is the guard, at about `2·L + 85`. That is
    1,095 bits at P500, against `2.5·L + 79` = 1,341. The membership
    dividends are at most `1.5·L + 74` bits.
  - *Intersection.* Its largest ordinary product is the Montgomery `q·lo`,
    `t − q·lo`, at about `(2e − 5) + 64·W` bits: 2,339 at P500. That is above
    `2.5·L + 79` at every set. It still fits `2W` with 213 to 405 bits spare.
  - The sentence should name the intersection's Montgomery row, and its `W`-limb
    rows, separately.
- **The spec treats modular values as their own category, and the mirror
  agrees.** These are `inverse_odd`'s Newton steps, `x·N⁻² mod 2^(128W)` and
  REDC's `lo`. The one non-`mul_low` operation inside `inverse_odd`,
  `max − |diff| + 1`, fits for every odd input: the low product is odd, so
  `|diff| ≥ 1`. The mirror asserts this on every call.
- **The research report `q5-width-proof` does not cover these bounds**, as dev
  already says. It bounds the reducer's widths, not `admit` or `intersection`.
  This experiment is the first checker for them, and it is on `research`, not
  `dev`. That makes it **Checked on research** in 2.2's terms. Moving it to
  `dev` is D16 and is for Rick.

**O47. Two variants of a fixed-time terminal test, prototyped and measured.**
Both are branch-free on secrets. Each gives one `SecretBit`, folded into the
existing mark. The only public outcome is pass or refuse at the existing exits.

| Variant | What it tests | Cost at P500, box x86 (guarded / generic) | Relative to the whole reduction |
|---|---|---|---|
| `Gram` | `A ≤ C`, and `−A ≤ 2·hⱼ < A` for both components (2.3's fixed point) | 267 ns / 265 ns | **0.011 %** of 2.43 / 2.38 ms |
| `Full` | `Gram`, plus the carried Gram equals the vectors' own (`N4(U) = 2T·A`, `D(V,U) = 2T·h`, `N4(V) = 2T·C`, at `2W` limbs) | 51.5 µs / 51.2 µs | **2.1 %** |

Correctness, at all five sets:

- **No false refusals.** Every fixture of the corpus gives the same outputs as
  `reduce`, unmarked, at its full schedule. That is 11 fixtures a set.
- **Every prefix of every schedule.** 50,370 tests over both variants.
  - At every prefix, the test passes exactly when that prefix's output already
    equals the full schedule's. A fixed point cannot move, so this is the only
    correct answer.
  - When the test fails, every output is marked.
  - 21,980 prefixes were flagged.
- **Corruptions of a reduced basis**, 11 fixtures a set:

  | Corruption | `Gram` | `Full` |
  |---|---|---|
  | One projection out of range, or exactly at `2h = A` | caught | caught |
  | `A` and `C` exchanged | caught | caught |
  | A consistent but unreduced basis (`V + U`, with its Gram updated) | caught | caught |
  | A vector changed while the Gram was not (`U₀ += 2`; `V ← V − U`) | **missed** | caught |

  `Gram` misses the last case by construction. That is what `Full` adds.

**By-product (Measured, the corpus only).** On every fixture the exact fixed
point is reached well inside the schedule:

| Set | Guarded fixtures reach it by step | Generic fixtures reach it by step | Generic rows that finish in 10–19 steps |
|---|---|---|---|
| P500 | 310–331 of 533 | 324–326 of 546 | 3 of 5 |
| P664 | 411–431 of 706 | 425–427 of 719 | 3 of 5 |

This says nothing about the worst case, which is the certificate's job. But it
means a terminal test would not fire on today's corpus. A `Gram` test that ever
fires in the field means a wrong certificate or an input outside its class.

**Recommendation for Rick's part C (O47). It needs his design round and is not
implemented on `dev`.**

- Adopt `Gram` folded into `reduce_steps`' mark. It costs nothing measurable
  and closes the silent-failure path O47 names.
- `Full` costs 2 % and guards against a Gram/vector desynchronisation. That
  would be a code bug, not a schedule shortfall. It is worth it in debug and
  test builds; for release it is Rick's call.
- Rename `Schedule::Reviewed` at the same time, as O47 also asks. This patch
  does not.

## 2. D16: what is computed and how

`mirror.py` is an integer mirror of `shekyl-prism/src/ideal/{mod,geometry}.rs`
at `fcca2ea`. It follows the code's operation order, including both arms of
every `select`. Each value is recorded under a site name with its container
(`W` or `2W` limbs) and its category (ordinary or modular). An ordinary value at
or above `2^(64·limbs)` is an overflow, which is what prism-int's mark tests.

**Validating the mirror against dev's committed data (`widths.py`,
`validate`).** At each set:

- **Admission verdicts.** The 6 committed ideals
  (`shekyl-prism/examples/stage2c/ideals/`) are admitted.
- **Intersection outputs.** Their intersections equal, value for value, the 6
  guarded fixture rows (`vectors/pX.txt`): all nine values.
- **Refusal controls.** Five are refused:
  - `(3u, 3v)`
  - a wrong normal-form entry
  - `(u, u)`
  - `−N`
  - a zero root
- **The guard boundary.** `admission-boundaries.txt`'s shear behaves as
  committed: the last shear inside the guard is admitted and the next is
  refused.

**Proven bounds (`widths.py`, `proven`).** These are for an admitted input,
which satisfies A1 to A11. Write:

- `Nmax = 2^B − 1`;
- `G = ⌊√(p·(1024·Nmax)²)⌋`, so that `N4(u) ≤ N4(v) ≤ G` by A10 and A11;
- for a numerator vector `x`, `z₁ = x₀ + x₁i` and `z₂ = x₂ + x₃i`, so that
  `|z₁|² + p·|z₂|² = N4(x)`.

| Site | Bound and why |
|---|---|
| Pair coordinates | `|x₀|, |x₁| ≤ √G`; `|x₂|, |x₃| ≤ √(G/p)` |
| `det(u, v)`, every partial product | `|z₁(X)||z₂(Y)| + |z₁(Y)||z₂(X)| ≤ √(N4X·N4Y/p)`. Write `|z₁| = √N4·cos θ` and `√p|z₂| = √N4·sin θ`; the sum is `√(N4X·N4Y/p)·sin(θ+φ)`. |
| Normal-form entries, pivots, `hnf_index` partial products | Pivots divide `2N`, entries are below their pivot, and the pivot product is `4N²` (the normal-form theorem of 2.2.2). The partial products are at most `4N²`. **Fallback without that theorem:** pivots at most `4N²`. The A8 dividend is then at most 625 / 773 / 889 / 1,133 / 1,461 bits, which still fits. |
| A8 cross and dividend | `|z₁(w)|, |z₂(w)| ≤ 2√2·N` for any normal-form column, so cross `≤ 2√2·N·(√G + √(G/p))`, and the dividend is that times `|det| = 2N`. This holds for any normal-form shape. The attained value is the generic shape's, which is the spec's 340 … 758 row. |
| `H` action | `N4(H·x) = (p+1)/4·N4(x)`. The partial values are `m·x₂ ≤ m·√(G/p)` and `x₀ − x₃ ≤ √G + √(G/p)`. |
| A4 cross and dividend | `√(N4(Hx)·G/p)`, then times `2N`. That is the spec's `1024·√(p+1)·N²`. |
| `N4` and its partial sums | `≤ G` |
| Guard | `p·(1024·Nmax)²`. `lhs = N4(v)²` is at most this by A11. |
| Montgomery | The ring holds residues in `[0, q)`. Then `t < q²`, `q·lo < q·R` and `|t − q·lo| < q·R`; the reduced value is in `(−q, q)`, and adding `q` gives less than `2q`. |
| `γ` | `≤ (q−1)/2` per component (centered) |
| `γ·coordinate`, partial sum | `(q−1)/2·√G`, and `√G·(1 + (q−1)/2)` |
| `second` | `|z₁(u)| + |γ|·|z₁(v)| ≤ √G·(1 + (q−1)/√2)` |
| `first`, `T` | `q·√G`, `Nmax·q` |

The verdict fails, with exit status 1, if any of the following holds:

- a proven bound reaches its container;
- an attained value exceeds its proven bound, which would mean a wrong
  derivation;
- an ordinary site has no bound.

**Sensitivity control.** Run with `--slack 39` (require 39 spare bits); P664's
`T` then fails, as it should (`results/slack39-p664.txt`).

**Adversarial boundary search (`widths.py`, `search`).** At each set:

- **Norms.** The two largest primes below `2^B`.
- **Roots.** Twelve for each norm: six with `x` near `2N`, which pushes the
  normal-form entries up, and six at random.
- **Bases of the reduced basis `(u₀, v₀)`.** 14 of them:
  - `(u₀, v₀)` and `(v₀, u₀)`;
  - `u₀ + k·v₀` and `v₀ + k·u₀` for small Gaussian `k`.
- **Pairs at the guard.** For each basis `(b₁, b₂)` and 12 random directions,
  the largest Gaussian `κ` with `v = b₂ + κ·b₁` still inside the guard, found by
  bisection. Each gives the pair `(b₁, v)`, and also the four pairs
  `(v − ε·b₁, v)` for the units `ε`, which put both vectors at the boundary.
- **Admitted inputs.** About 11,850 a set, every one admitted by the mirror.
- **Intersections.**
  - *Keys.* The six widest pairs.
  - *Degrees.* The two largest prime degrees `q = 2^(2e−5) − s²`, at
    `s = 1, 3, …`.
  - *Roots.* 4,000 roots `r` with `r·r̄ ≡ −p (mod q)`, sampled for each key and
    degree.
  - *Kept.* The roots that maximize `|γ₀|`, `|γ₁|` and the largest coordinate of
    `second`.
  - *Total.* 36 full mirrored intersections a set.

The per-site table is `results/widths.tsv`. It has 275 rows and these columns:

- container
- corpus maximum
- attained maximum
- proven bound
- margin
- where the maximum was attained

**Not covered here.** The reducer constructor's widths (`Basis::from_intersection`,
2.3 W1 to W5, O33) are in `q5-width-proof` and `normalized-gram`. The mirror
also does not replace a proof on `dev`. The derivations in the table above are
the argument. The script checks their arithmetic and that nothing reached
exceeds them.

## 3. O47: the patch

`o47-terminal.patch` applies to `dev` at `fcca2ea`, to
`shekyl-prism/examples/stage2c/{reducer,driver}.rs`, and nothing else. It
adds:

- `Terminal::{Off, Gram, Full}`;
- `Basis::terminal_bit`: the test, as one `SecretBit`. It uses `ct_lt`,
  `ct_eq`, `shl` and `neg` on the carried Gram, and for `Full` three
  `geometry::hermitian` calls and four products at `2W` limbs. No branch
  depends on a secret, and the variant is a public enum.
- `Basis::finish`: today's ending of `reduce_steps`, with the test `and`-ed into
  `ok` before the existing `mark_if` loop. A non-terminal basis therefore
  refuses at the existing exits and adds none.
- `Basis::{run_steps, corrupt, step_count}`, `Clone`, and `Bounds::prime`, for
  the experiment.
- A driver mode, `terminal SAMPLES`. It asserts everything listed in section 1
  and prints the `o47,…` rows (`results/o47-box-x86.txt`).

The existing `stage2c` check mode still passes with the patch applied.

**Cost method.** Each sample is the whole reduction (constructor, the schedule,
the ending) with each of the three endings. The three are interleaved in a
rotating order, 201 samples, and the median is taken. The test alone is timed as
the median of 201 batches of 1,000 calls. Box: 8-vCPU Intel Xeon, kernel 6.12.
The whole-reduction difference between `Off` and `Gram` is below run-to-run
noise (±0.5 %). The isolated test gives the figure.

The test was not run on the Pi. The x86 ratio is 0.011 %, so the Pi would add
nothing to the decision. It can be run there with the same command if Rick
wants it.

**Not done.** This patch has no structural constant-time evidence
(trace/asm/Memcheck) for the new test; that is the other executor's lane and
G7's. `Schedule::Reviewed` is not renamed.

## 4. Reproduce

The box was used throughout. The gaming rig and the Pi were not used.

```sh
# dev, read only, at the pinned commit
git -C shekyl-prism worktree add --detach ../wt-dev-ro fcca2ea
cd research/width-terminal-checkers

# D16: full run (about 31 min on one core), writes results/
python3 -B widths.py --dev ../../../wt-dev-ro --out results
#   --seed 20261128 --roots 4000 are the defaults used for results/
# quick smoke (seconds per set)
python3 -B widths.py --dev ../../../wt-dev-ro --quick --roots 200
# sensitivity control: must FAIL at P664 isect.norm
python3 -B widths.py --dev ../../../wt-dev-ro --quick --roots 200 --sets p664 --slack 39

# O47: patch a scratch dev checkout, build, run (about 95 s)
git -C shekyl-prism worktree add --detach ../wt-o47 fcca2ea
cd ../wt-o47 && git apply ../wt-research/research/width-terminal-checkers/o47-terminal.patch
PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/workspace/o47-target \
  cargo build --release --example stage2c -p shekyl-prism --features signer   # toolchain 1.97.1
/workspace/o47-target/release/examples/stage2c            # existing checks still pass
/workspace/o47-target/release/examples/stage2c terminal 201
```

Python 3, standard library only.

## 5. Files

| File | What it is |
|---|---|
| `mirror.py` | The instrumented mirror of `admit` and `intersection` |
| `widths.py` | Validation, proven bounds, adversarial search and verdict |
| `o47-terminal.patch` | The O47 prototype and its driver mode, against `fcca2ea` |
| `results/widths.tsv`, `summary.json`, `widths.log`, `stdout.txt` | The full D16 run |
| `results/slack39-p664.txt` | The sensitivity control |
| `results/o47-box-x86.txt` | The O47 run on the box |
