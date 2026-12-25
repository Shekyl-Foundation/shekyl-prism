# Rerandomizable keys (research line)

Research line for Shekyl PRISM. PRISM is the scheme of ePrint 2026/443
(Basso, Borin, Castryck, Corte-Real Santos, Invernizzi, Leroux, Maino,
Vercauteren, Wesolowski); `shekyl-prism` implements it. This folder does
not change the verifier, the signer, the signature format or any
parameter set, and nothing in it is on `dev`.

Status: **in progress.** Part 1 of 5, the research specification, is
here, amended on 2026-12-24 (its "Amendments" list). No code of the walk
exists yet.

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
| 2 | The public walk in Sage and in Rust, agreeing byte for byte | in progress |
| 3 | The positive control: a signature moved across the walk | not started |
| 4 | The fixed-work walk | not started |
| 5 | The floor-device run | not started; on Rick's word |

## Files

| File | What |
| --- | --- |
| [`SPEC.md`](SPEC.md) | The specification: `check_public` and `rerandomize_public` to the byte; the mixing bound; what `rerandomize_secret` asks of the Rust signer; the security statement and the status of each step of its proof; the positive control as a procedure; the named tests for parts 2 and 3; corrections to the Round 0 note. |
| [`mixing_table.py`](mixing_table.py) | Prints the tables of `SPEC.md` section C from Theorem 1 of ePrint 2026/1169, with exact integers. Standard library only. |

## Running the script

```
python3 mixing_table.py
```

It takes no arguments, runs in under a second and prints four Markdown
tables. `SPEC.md` section C quotes them as printed.

## What part 1 establishes, and what it does not

- The function from `(set, key bytes, tweak)` to derived key bytes is
  defined. It is not implemented, so no two implementations have yet
  agreed on it.
- Theorem 1's own formula gives 115, 153, 177, 239 and 321 bits of
  statistical distance at the five sets for two hops. The figures on
  `dev` (118, 157, 180, 243, 325) are a rounded condition and are 2.5 to
  3.2 bits too high.
- In the verifier's canonical basis `(P, Q)` of a key, `Q` is the point
  above `(0,0)`. This was derived and checked on the 113 distinct
  committed keys with a throwaway test; part 2 commits the test.
- Unforgeability under derived keys is **not proved**, here or anywhere.
  `SPEC.md` section E lists the six steps and where each stands.
- The positive control is a derived procedure. It has **not been run**.
- No timing is measured.
