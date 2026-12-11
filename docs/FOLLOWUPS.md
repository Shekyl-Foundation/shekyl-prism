# Follow-ups

Open residue only. Per `.cursor/rules/95-documentation-lifecycle.mdc` and
`.cursor/rules/15-deletion-and-debt.mdc` (estate rules, copied verbatim
from shekyl-core), every item has a `Target:` of **pre-genesis**,
**post-genesis** or **V4**, and an owner. Resolved items are removed; git
history is the archive.

## Pre-genesis

- **The verifier's and the signer's integer arithmetic uses `as` on values input reaches.** Rule 44 says a value from the input converts with `from` where the conversion cannot fail and `try_from` or a `checked_*` method where it can, never `as`. The decoders themselves follow it: each turns input bytes into a wider integer with `u64::from` or `from_le_bytes`. About 50 `as` casts sit in the arithmetic past them, on values a key, a signature or a challenge reaches: the limb and carry splits in `prism-isogeny/src/modular.rs` and `pairing.rs`, `prism-prime/src/lib.rs`, `prism-int/src/{limbs,division,secret_steps,secret,public}.rs`, and `prism-verify/src/accept.rs` and `prism-signer/src/backend.rs`. None loses a value the arithmetic needs: each keeps the low part on purpose, or a bound holds it lossless. A low-part split has no `try_from` form that keeps its meaning, so each takes either a per-site allow with its reason or a split helper that holds the cast once. The workspace does not deny the cast lints. Surveyed for the rule 44/45 copy (shekyl-core #1799; Rick, 2026-12-11).
  - Owner: the prism lane — [`VERIFIER_SPEC.md`](VERIFIER_SPEC.md) (the verifier's arithmetic)
  - Target: pre-genesis
