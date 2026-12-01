# Structural constant-time check: GuardedIdeal::admit, ::intersection, Fermat ladder

Branch `exp/structural-ct`, run on the box (x86-64 host; AArch64 under QEMU user mode).
Sources: dev **fcca2ea** (`fcca2ea47952bd14316c4e53c8696d40baf2b269`), rustc 1.97.1, `--release`.
Nothing was run on Rick's machines (rig, Pi, laptop). No dev changes.

## Verdict

| function | x86-64 | AArch64 | verdict |
|---|---|---|---|
| `GuardedIdeal::admit` (mod.rs ~180-240) | only the documented exit at mod.rs:235 | same | **clean**, apart from the declassify exit; the exit also reveals *overflow vs plain refusal* (3 trace classes, not 2) |
| `GuardedIdeal::intersection` (mod.rs ~330-380) | **SECRET BRANCH at P248** in `Modulus::encode` → `SecretInt::shr` → `from_parts` (secret.rs:472) | clean at every set | **leak (compiler-dependent)** |
| Fermat ladder (mod.rs 357-365) | branches on public `q−2` bits only | same | **public-only branches** |

The leak: `Modulus::encode` (mod.rs:295-301) loops over all `W*64` bits (public count) and calls
`magnitude.shr(bit).is_odd()`. `shr` (secret.rs:601-604) rebuilds the value through `from_parts`,
whose sign normalisation `negative & (is_zero(limbs::fold(limbs)) ^ 1)` (secret.rs:472) LLVM
lowers, in the P248 (W=11) instantiation on x86-64, to `or %rdi,%rsi ; je` — a branch on
"`|x| >> bit` is zero". Across the loop this reveals the **bit length of every encoded secret
coordinate**: the four u and four v coordinates via `residue` (mod.rs:311, called at 354/355).
(The root and `p` encodes at mod.rs:339/340 take public values.) `is_zero` itself is written
branch-free (secret.rs:31-33) but has no `prism_ct_barrier`, so after inlining LLVM is free to
re-derive a compare-and-branch.

Three independent methods agree on the site:

* Memcheck: 1280 `UninitCondition` errors at secret.rs:472 inlined in `Modulus<11,22>::encode`,
  P248 `inter` only.
* QEMU trace: x86-64 P248 intersection splits into 83 control-flow classes over 99 inputs; all 82
  located divergences sit in the `encode`/`shr` block (same TB count, different PCs).
* Assembly: the only SECRET-DATA branch chain in the x86-64 intersection call graph is
  `encode<11,22> mod.rs:300 → shr<11> secret.rs:603 → secret.rs:472` (0xa3872 in the dynamic Memcheck build,
  0x2cad72 in the static trace build); none on AArch64.

**Not a harness artifact.** Dev's own `stage2c` example (built unchanged from fcca2ea) contains the
same `je` at secret.rs:472 in `Modulus<11,22>::encode` (0x12c642). It depends on the compiler, target
and inlining context: P324-P664 x86-64 and all AArch64 builds came out branch-free.

**Suggested fix (for Rick; dev not touched):** route `is_zero` (or the `from_parts`
mask) through `prism_ct_barrier`, as other masks already are. Better still, give `shr` and `is_odd` a path
that does not renormalise the sign, since `encode` only reads bit 0. Then re-run this harness.

## Erratum carried from step 0

`research/g7-rtlf/REPORT-v2.md`: the phase labelled "admission" timed the reducer constructor,
not `admit` (dev O46). Erratum added at 24f93e3 and the INDEX row at a1c93a3.

## Method

### Harness (`probe/main.rs`, copied in by `setup.sh` as an example of the dev checkout)

* All secret inputs live in one buffer of 27 fixed-width fields (norm, 16 HNF, u[4], v[4],
  x_q, y_q). They are decoded in constant time into `SecretInt`/`Scalar` inside per-set
  `#[inline(never)]` wrappers `probe_admit_pXXX` and `probe_inter_pXXX`. `mark_admitted` and
  `probe_end` split the trace regions.
* The sets are P248, P324, P376, P500 and P664. The modes are `admit`, `inter` (admit, then
  intersection on the admitted ideal), plus three controls:
  `control-branch` (`if buf[0]&1`), `control-index` (`TABLE[buf[0]]`) and `control-div`.
* `check` mode reproduces every corpus verdict before any measurement.
* Cases (`gen_cases.py DEV OUT 20261128 40 8`, stdlib only, regenerable, not committed):
  * The public fixture corpus: 56 rows per set.
  * A 99-row trace set: 39 ok corpus + 12 reject-admission corpus + 40 random valid secrets +
    8 invalid (marked) inputs, at a fixed s0.
  * A public-variance set: one key under 4 scalars.

### 1. Memcheck secret taint (`run_memcheck.py`)

Valgrind, x86-64 dynamic build. Through vgdb, `make_memory undefined` is applied to the whole secret
buffer after loading, then `get_vbits` confirms the taint. Errors come from `--xml` and are classified
by their inline stack: exit-admit (declassify / mod.rs:235), harness, FINDING (inside
admit or intersection) and FINDING-decode (inside the probe's own decode).

* 155 processes per set and mode (56 corpus + 99 trace), 5 sets × 2 modes.
* **Controls:** `control-branch` and `control-index` were flagged at every set → the run is valid.
* **Expected exit:** `declassify` secret.rs:187 (155/155) and `then_some` bool.rs:37 at
  mod.rs:235 (149/155: the rest are reject paths) at every set and mode.
* **FINDING:** P248 `inter`, 1280 errors, secret.rs:472 in `Modulus<11,22>::encode` (above).
* **FINDING-decode:** P500 and P664, 620 each, secret.rs:472 inlined in the *probe's*
  `read`→`neg` path. This is the same LLVM pattern, but in harness code. It shows the pattern recurs
  at other widths whenever `from_parts` sits on a secret value.
* No error inside the Fermat ladder or anywhere else in admit or intersection.

### 2. Control-flow trace equality (`run_traces.py`, `tracehash/`)

QEMU user mode `-d nochain,exec` writes into a FIFO, and a C hasher folds the TB PCs (FNV-1a) with
checkpoints every 65,536 blocks. Regions: probe entry → `mark_admitted` (admit), →
`probe_end` (intersection). Inputs with differing hashes are bisected to the first divergent
block and symbolised with inline chains. Static builds (`+crt-static`,
`relocation-model=static`, line-tables debuginfo) are used for both architectures.

* **Controls:** for `control-branch`, secret 0 vs 1 differ and 0 vs 2 are equal, on both architectures → valid.

Trace classes (distinct control-flow hashes) per region, 99 inputs per set
(79 ok, 12 reject-admission, 8 marked); intersection compared over the 87 admitted inputs:

| set | x86-64 admit | x86-64 intersection | AArch64 admit | AArch64 intersection |
|---|---|---|---|---|
| P248 | 3 | **83** (82 divergences, all in `encode`/`shr` block, secret.rs:603→472) | 3 | 1 |
| P324 | 3 | 1 | 3 | 1 |
| P376 | 3 | 1 | 3 | 1 |
| P500 | 3 | 1 | 3 | 1 |
| P664 | 3 | 1 | 3 | 1 |

Public-variance control (one key, 4 public scalars → 4 public degrees): admit 1 class,
intersection 4 classes at every set on both architectures.

Raw logs and JSON: `results/traces/{x86_64,aarch64}.log`, `traces_{x86_64,aarch64}.json`.

* **admit, 3 classes everywhere:** ok / refused / overflow-refused. Every divergence is at the
  declassify exit mod.rs:235 (secret.rs:187/190, then the different drop/zeroize tails). The
  `if self.overflowed` early return in `declassify` makes *overflow* distinguishable from a
  plain refusal. That is a public verdict bit, but one more than the documented boolean; worth a
  line in the spec.
* **intersection:** one class over all admitted inputs (ok and marked) except x86-64 P248
  (the encode leak).
* **Public variance:** one fixed key under 4 different public scalars gives 4 intersection classes at every set
  on both architectures, and every first divergence is in `prism_verify::prime::Nat::add_mod`
  (prime/mod.rs:248, the `degree_is_prime` test on the public degree). This confirms the trace method
  resolves real control-flow differences inside intersection, and that the only input-dependent
  control flow under public variation is on public data. (The x86 P248 `encode` branch does not
  show here because the key is fixed.)

### 3. Assembly scan (`scan_asm.py`)

`objdump` plus `addr2line -i` over the static call graph reachable from each probe. Each branch is
classified by its innermost non-std frame: public:prime, public:Int, secret-type:prism-int,
ideal, probe, std, other and SECRET-DATA (a `from_parts`/`is_zero` site). Variable-latency ops
(div/idiv, udiv/sdiv) are listed with their callers. The control requires a divide in `control_div`
(found on both architectures).

* **Divides:** only in public code. On x86-64 they are `degree_is_prime` `rem_u32` (prime/mod.rs:303)
  and libc/libgcc cold paths. On AArch64 they are `__udivti3`/`__umodti3` from
  `prism_int::division::div_rem_magnitude` (public `Int` rem_euclid in `Modulus::new`) and
  `degree_is_prime`. No divide is reachable from a secret operand.
* **SECRET-DATA sites:**
  * x86-64 P248 `encode` (secret).
  * `from_public` in `Modulus::new` (mod.rs:271) at P248, P324 and P376. It acts on public q,
    and Memcheck agrees.
  * Decode sites at P500 and P664 (harness).
  * AArch64: none.
* **Remaining secret-type branches** are loops or shift-count dispatch on public counts:
  limbs.rs:54-59 (mul), 81-89 (shl), 104-113 (shr), secret_steps.rs:113-115,
  secret.rs:528-529, and geometry.rs:102/104 (`inverse_odd` loop).
* **Ideal branches** are public loops and checks: mod.rs:201/205 (HNF indices), 223, 242,
  257-263 (`Modulus::new` on public q) and 329/330/335/336 (public scalar checks).

### Public-only vs secret branches

| site | operand | class |
|---|---|---|
| mod.rs:359-361 Fermat ladder `exponent.shr(bit).is_odd()`, loop `exponent.bit_length()` | q−2 (public `Int`) | public |
| mod.rs:257-263, 271 `Modulus::new`, `from_public` | public q | public |
| prime/mod.rs:303 `rem_u32`, `degree_is_prime` | public degree | public |
| mod.rs:201/205, 223, 242, 329-336 | loop indices, public scalars | public |
| limbs.rs / secret_steps.rs / secret.rs:528 loops | public widths and shift counts | public |
| mod.rs:235 `declassify().unwrap_or(false).then_some` | verdict (+ overflow flag) | documented exit |
| **secret.rs:472 via secret.rs:603, mod.rs:300 (`encode`), x86-64 P248** | **bit length of secret u, v coordinates** | **SECRET** |

## Caveats

* Memcheck ran only on the x86-64 dynamic build. An AArch64 Memcheck needs real ARM hardware (the Pi,
  with Rick's approval). The AArch64 conclusion rests on the trace and asm methods.
* The trace and asm runs use static, `relocation-model=static` builds, while Memcheck uses the default PIE.
  Both show the P248 site, but codegen can differ per build. The result is a property of *this*
  compiler, flags and inlining context, not a guarantee.
* Traces cover 99 inputs per set (40 random). Branches that only split on rare values
  could be missed; Memcheck taint has no such gap.
* QEMU traces see control flow only. Memory-address (cache) leaks are covered by Memcheck
  (`control-index` flagged) but not by the traces.

## What remains

1. The fix in dev (barrier in `is_zero`/`from_parts`, or a sign-free `shr` for bit tests), then rerun
   `run_memcheck.py`, `run_traces.py` and `scan_asm.py`. A CI gate along the lines of
   `scripts/ci/check_ct_shift.py` that disassembles `encode` for every set would catch regressions.
2. AArch64 Memcheck on the Pi; other toolchains (nightly, `-C target-cpu=native`, opt-level 2/s).
3. More random secrets (the harness takes the count as a parameter).
4. Dev O46: time `admit` itself (the g7 erratum).
5. Spec: say whether revealing overflow vs refusal at the admit exit is intended.

## Reproduce

```
git -C <dev> checkout fcca2ea
research/structural-ct/setup.sh <dev>                     # adds examples/structural_ct
python3 research/structural-ct/gen_cases.py <dev> cases 20261128 40 8
for s in p248 p324 p376 p500 p664; do                       # *.pre.tsv -> *.tsv (INDEX arg unused by expand)
  structural_ct expand $s cases/trace_$s.pre.tsv 0 > cases/trace_$s.tsv
  structural_ct expand $s cases/public_$s.pre.tsv 0 > cases/public_$s.tsv
done
python3 research/structural-ct/run_memcheck.py <dynamic binary> cases memcheck 8
python3 research/structural-ct/run_traces.py {x86_64|aarch64} <static binary> cases traces 4 trace,public
python3 research/structural-ct/scan_asm.py {x86_64|aarch64} <binary> asm
```

Results are in `results/`:
* `memcheck/run.log` and `memcheck/memcheck.json.xz` (per-process classified errors)
* `asm/{dyn_x86_64,static_x86_64,static_aarch64}.json`
* `traces/{x86_64,aarch64}.log` and `traces/traces_{x86_64,aarch64}.json`

The cases are not committed, because they regenerate exactly from the seed. Box run on 2026-11-28; the full trace pass
took about 1 h of wall time per architecture with 4 jobs.
