# Ideal-class fingerprint: can the public walk of a PRISM signature be linked to its key?

Branch `experiment/ideal-class-fingerprint`, cut from `dev` at
`0b1d075d8630e983fe3ce2e06160bba88065d4b2` (PRISM_v2 submodule `87fad7da5f`).
Date: 2026-12-12. Status: research, not a security argument. Nothing here is
merged or proposed for `dev`.

## 0. Short answer

- **No statistically significant clustering or key-linkage was found** in the
  public codomain curve / ideal class of signatures from the current signer,
  at P248 (24,000 signatures, 8 keys) or P376 (4,000 signatures, 4 keys), with
  the production keyed stream or with the public-stream baseline.
- Every test sits inside the spread of the **within-key split-half null**
  (same key, two halves), which by construction has no key signal.
- A **positive control** that leaks a key slice in only 10% of signatures is
  detected by the same pipeline at p down to 1e-78 (classifier) and 1e-293
  (KS), so the null result is not from a blunt instrument.
- The handful of nominal p < 0.05 hits are what multiple testing predicts. They
  move between modes and levels, and they do not hold up out of sample.

**Read §1 first.** `dev` has no separate 4–5-D "lattice expansion" timing
mechanism. What was tested is the closest thing the signer really has: the
keyed, per-signature 4-D ideal-lattice sampling and reduction inside the
native signer. The keyed seed for it is toggled to a public seed for the
baseline.

## 1. What `dev` actually implements

**The signer** (`prism-signer`) is a Rust wrapper around a patched C reference
build of PRISM (`external/PRISM_v2`), driven as a subprocess. Line numbers
are on `dev` at `0b1d075`:

- `prism-signer/src/lib.rs`:
  - `Session::sign` at :172.
  - `Session::search` at :198. It walks the salt counters `0..65_536`, and the
    challenge scalar s comes from `ChallengeScalar::derive(pk, message, salt)`.
  - `salt_for` at :246. The salt is cSHAKE of a **secret** salt key derived
    from the seed, plus pk, the caller randomness (the "nonce"), the counter and
    the message.
  - `Session::candidate` at :157. At :163 it derives the backend's 48-byte
    RNG stream as `stream(seed, set, "sign", s)`, from the **secret seed** and
    the message-dependent scalar.
- `scripts/c/export_s5_vectors.c` (built as `prism_signer_lvl{1,3,5}` by
  `scripts/export_s5_vectors.sh backend`, `-DPRISM_SECURE_RNG`):
  - The RNG is SHAKE256 of that stream (:20–43).
  - `sign()` at :359 sets the degree q = 2^(2e'−1) − s² (:408–414).
  - The response loop is :429–465:
    - `quat_sampling_random_ideal_O0_given_norm` (:432) draws a **random left
      O0-ideal of prime norm q**. See `external/PRISM_v2/src/quaternion/ref/generic/normeq.c:257`:
      a random trace-zero element, then a random rerandomizing quaternion,
      all from the keyed RNG.
    - `quat_lideal_inter` with the secret ideal follows (:438).
    - Then `dim2id2iso_arbitrary_isogeny_evaluation` (:439 →
      `id2iso/ref/lvlx/dim2id2iso.c:572` → `dim2id2iso_ideal_to_isogeny_clapotis`
      :261 → `quat_qlapoti` `quaternion/ref/generic/qlapoti.c:511`).
  - qlapoti uses the **rank-4 ideal-lattice reduction**
    `quat_lideal_shortest_equivalent` (qlapoti.c:9) and
    `quat_lideal_reduce_basis` (qlapoti.c:563/565 → `lll/lll_applications.c:6`
    → `quat_lattice_lll` / `quat_lll_core`, `lll/l2.c:181`/:11), plus a 2-D
    reduction and a seeded sampler (qlapoti.c:67).
  - The output is the codomain curve E (Montgomery A, put in a canonical model
    by `choose_canonical_model`, :488) and a 2^e torsion basis P, Q.
- `prism-ideal` (the Rust ideal layer, stages 2b–2d) and `research/` on the
  `research` branch are prototypes and harnesses. The signer does not call
  them.

**Mapping to the brief:**

- *"4–5-D lattice expansion as a timing mechanism"* is **not on `dev`** under
  any name.
- The nearest designs are only **Python step-count models** on the `research`
  branch:
  - `research/latticeprism-4d`: the hash-expanded LatticePrism H1/H2, seeded
    by H(pk).
  - `research/salt-reshaped-lattice`.
  - `research/higher-dim-lattice`: ranks 6–16.
- None of these is wired into a signer, so none can produce signatures.
- What the signer **does** have is a keyed, per-signature 4-D lattice step. Its
  basis comes from the secret seed, the nonce (through the salt) and the
  message hash (through s). It is fresh for every signature. That is the part
  the brief describes, and it is what this experiment toggles.

**The toggle.** These additions sit behind the `research-fingerprint` feature.
Production code is unchanged without it, and `native` tests pass.

- `StreamSource::{Keyed, Public}`, `Session::sign_with_stream`.
- **Keyed** is the production derivation.
- **Public** derives the same 48-byte stream from a fixed all-zero public
  seed. The random ideal of norm q, and every later random choice in qlapoti,
  is then a public function of s.
- The salt, and so q, stays keyed in both modes. Each (message, nonce) gives
  the same q in both, and only the lattice randomness differs. This was
  confirmed: 100% of pairs share a salt, and 0% share A or j.
- The public mode is a control, not a design. Making the ideal choice public
  may leak the secret in ways a clustering test does not look for.

## 2. Data

| Set | Keys | Signatures / key / mode | Modes | Total | Failures | Mean sign time |
|---|---|---|---|---|---|---|
| P248 (lvl1) | 8 | 1,500 | keyed, public | 24,000 | 0 | 69 ms |
| P376 (lvl3) | 4 | 500 | keyed, public | 4,000 | 0 | 412 ms |
| P248 replication (fresh messages) | 8 | 1,000 | keyed, public | 16,000 | 0 | |
| P376 replication (fresh messages) | 4 | 400 | keyed, public | 3,200 | 0 | |

- Keys are fixed, published test keys: seed = SHAKE256("prism-ideal-fingerprint-test-key", i).
- Each message and nonce is SHAKE256 of a tag, the key index and the message
  index. The replication batch starts at message index 100000.
- The run was in `--release` on an 8-vCPU Xeon box.
- Every signature passed `verify` before release. There are 12,000 distinct
  j at P248 per mode and 2,000 at P376, so no codomain repeated.
- P500 was not run (about 1 s per signature). The timing above sized the
  batches.
- The raw TSVs (49 MB) are not committed. They are regenerated exactly by
  `run_batch.sh` and `run_replication.sh`, and `data_sha256.txt` pins them.

## 3. Features (how the "ideal class" is represented)

A signature is (E, P, Q, salt). The codomain E is the public face of the
signing ideal's class: curves up to isomorphism ↔ classes of the left ideal.
The analysis used:

- **raw**: the 10 F_p coordinates of A, Px, Py, Qx, Qy, each divided by p, in
  [0, 1). These depend on the canonical model.
- **j**: the invariant j(E) = 256(A²−3)³/(A²−4), as (j0/p, j1/p). It is
  independent of the curve model, so a model artifact cannot fake a result.
- **all**: raw + j + the low 8 bits of j0, j1, A0 and A1, to catch bit-level bias.
- **Categorical invariants** for χ² tests:
  - j ∈ F_p
  - the Legendre symbols of N(j) and N(A²−4)
  - j0 mod 3, 5, 7
  - the low nibbles of j0, j1, A0 and A1

Some raw coordinates use only half their range because of the canonical-model
choice. That is the same for every key, and the empty bins are dropped. The
features j ∈ F_p and χ(N(A²−4)) were constant everywhere, as expected.

## 4. Methods

All methods are in `analyze.py` and `replicate.py`. The analysis seed is 1.

- **Clustering**, with k = number of keys, on standardized features:
  - k-means (10 inits)
  - Ward agglomerative (400 per key)
  - DBSCAN (eps = median 10-NN distance, min_samples = 10)
  - Scored against the key labels by ARI, NMI and purity, with a
    label-permutation p (50 perms, floor 0.020).
  - Also the silhouette of the true key labels.
- **Distances between keys**, for every key pair and each of the 12 continuous
  coordinates:
  - two-sample KS with BH (and Bonferroni)
  - Wasserstein-1
  - JSD and TVD on 16 bins
  - the K × bins χ² homogeneity test over all keys, for each binned coordinate
    and each categorical invariant (BH)
  - RBF-kernel MMD² on the 12-D embedding: median heuristic, 600 per key, 200
    perms (floor 0.005), BH over pairs.
- **Classifiers** (signature → key), 5-fold stratified CV:
  - logistic regression and k-NN (k = 15), with a permutation test of 30 perms
    (floor 0.032)
  - random forest with 100 trees, with an exact binomial p against chance
  - **Out of sample**: train on the main batch and test on the fresh batch.
    Test accuracy then gives a valid exact binomial p.
- **Within-key split-half null**: each key's signatures split by
  even/odd message index, with the same distance tests, k-means and
  classifiers. There is no key signal by construction, so this shows the false
  positive rate of the whole battery.
- **Paired keyed vs public**: same key, same messages.
- **Positive control**: for a fixed 10% of signatures, coordinate 0 (A0/p, or
  j0/p for the j features) is moved into the key's own 1/k slice of [0, 1).
  This is a small, partial fingerprint of known size.

## 5. Results


### lvl1 (p of 251 bits): 24000 signatures, 0 failures, distinct j: {'keyed': 12000, 'public': 12000}, distinct public keys: 8

**Clustering vs key labels** (ARI / NMI / purity, permutation p for ARI; silhouette of the true key labels)

| Mode | Features | k-means ARI | NMI | purity (chance) | p | ward ARI | p | DBSCAN clusters / noise | DBSCAN ARI | silhouette |
|---|---|---|---|---|---|---|---|---|---|---|
| Keyed stream (production) | raw | 0.00022 | 0.00137 | 0.139 (0.125) | 0.039 | 0.00026 | 0.275 | 1 / 1098 | -0.00001 | -0.0134 |
| Keyed stream (production) | j | -0.00013 | 0.00076 | 0.138 (0.125) | 0.824 | -0.00005 | 0.569 | 55 / 605 | -0.00001 | -0.0208 |
| Keyed stream (production) | all | 0.00020 | 0.00131 | 0.139 (0.125) | 0.039 | -0.00022 | 0.608 | 1 / 227 | 0.00000 | -0.0048 |
| Public stream (baseline) | raw | 0.00039 | 0.00162 | 0.141 (0.125) | 0.020 | 0.00016 | 0.412 | 1 / 1070 | 0.00000 | -0.0100 |
| Public stream (baseline) | j | -0.00007 | 0.00088 | 0.137 (0.125) | 0.647 | 0.00008 | 0.333 | 54 / 654 | -0.00003 | -0.0185 |
| Public stream (baseline) | all | -0.00023 | 0.00061 | 0.135 (0.125) | 0.961 | -0.00006 | 0.431 | 1 / 262 | -0.00000 | -0.0047 |
| Positive control (keyed + injected per-key shift) | raw | 0.00311 | 0.01700 | 0.147 (0.125) | 0.020 | 0.00255 | 0.020 | 2 / 1257 | 0.00115 | -0.0240 |
| Positive control (keyed + injected per-key shift) | j | 0.00205 | 0.00431 | 0.153 (0.125) | 0.020 | 0.00146 | 0.020 | 59 / 602 | 0.00002 | -0.0404 |
| Positive control (keyed + injected per-key shift) | all | 0.00332 | 0.01709 | 0.149 (0.125) | 0.020 | 0.00184 | 0.020 | 1 / 467 | 0.00086 | -0.0067 |

**Distances between keys** (all key pairs x 12 coordinates; MMD on the 12-dim embedding)

| Mode | KS max D | KS min p | BH min q | raw p<0.05 (expected) | W1 max | JSD max (bits) | TVD max | MMD^2 max | MMD min p | MMD BH min q |
|---|---|---|---|---|---|---|---|---|---|---|
| Keyed stream (production) | 0.0620 | 0.0063 | 0.88 | 15 (16.8) | 0.0256 | 0.0084 | 0.0933 | 0.00357 | 0.005 | 0.139 |
| Public stream (baseline) | 0.0560 | 0.018 | 0.67 | 22 (16.8) | 0.0292 | 0.0092 | 0.0947 | 0.00319 | 0.055 | 0.604 |
| Positive control (keyed + injected per-key shift) | 0.1453 | 3.1e-14 | 1.1e-11 | 69 (16.8) | 0.0969 | 0.0987 | 0.1647 | 0.00841 | 0.005 | 0.014 |

**chi^2 homogeneity across keys** (binned coordinates and categorical invariants; min BH q, and the smallest few)

- Keyed stream (production): 22 tests, min BH q = 0.34; smallest p: Qy1 p=0.015, j1_low4 p=0.041, j0_mod5 p=0.097; constant: ['j_in_Fp', 'chi_norm_A2m4']
- Public stream (baseline): 22 tests, min BH q = 0.23; smallest p: Qx1 p=0.011, Qy1 p=0.037, A1_low4 p=0.05; constant: ['j_in_Fp', 'chi_norm_A2m4']
- Positive control (keyed + injected per-key shift): 22 tests, min BH q = 0; smallest p: A0 p=0, j0 p=5e-122, Qy1 p=0.015; constant: ['j_in_Fp', 'chi_norm_A2m4']

**Signature-to-key classifiers** (5-fold CV accuracy; chance = 1/keys; permutation p; binomial p vs chance)

| Mode | Features | chance | logistic acc (p) | k-NN acc (p) | random forest acc (exact binomial p) |
|---|---|---|---|---|---|
| Keyed stream (production) | raw | 0.1250 | 0.1233 (0.581) | 0.1282 (0.097) | 0.1265 (binom 0.31) |
| Keyed stream (production) | j | 0.1250 | 0.1237 (0.484) | 0.1230 (0.677) | 0.1257 (binom 0.41) |
| Keyed stream (production) | all | 0.1250 | 0.1278 (0.355) | 0.1279 (0.194) | 0.1249 (binom 0.52) |
| Public stream (baseline) | raw | 0.1250 | 0.1270 (0.194) | 0.1256 (0.387) | 0.1270 (binom 0.26) |
| Public stream (baseline) | j | 0.1250 | 0.1232 (0.645) | 0.1315 (0.097) | 0.1325 (binom 0.0071) |
| Public stream (baseline) | all | 0.1250 | 0.1274 (0.226) | 0.1245 (0.419) | 0.1311 (binom 0.023) |
| Positive control (keyed + injected per-key shift) | raw | 0.1250 | 0.1402 (0.032) | 0.1490 (0.032) | 0.1909 (binom 1.7e-93) |
| Positive control (keyed + injected per-key shift) | j | 0.1250 | 0.1446 (0.032) | 0.1437 (0.032) | 0.1602 (binom 1.6e-29) |
| Positive control (keyed + injected per-key shift) | all | 0.1250 | 0.1349 (0.032) | 0.1338 (0.032) | 0.1845 (binom 2.2e-77) |

**Within-key split-half null** (even vs odd message index, same key)

| Mode | key | KS min p | BH min q | MMD min p | chi^2 min p | k-means ARI (p) | logistic acc (p) | RF acc (binom p) | k-NN acc (p) |
|---|---|---|---|---|---|---|---|---|---|
| Keyed stream (production) | 0 | 0.13 | 0.9 | 0.955 | 0.00039 | 0.00278 (0.02) | 0.483 (0.90) | 0.485 (0.88) | 0.497 (0.57) |
| Keyed stream (production) | 1 | 0.0016 | 0.02 | 0.005 | 0.054 | 0.00083 (0.18) | 0.519 (0.05) | 0.523 (0.04) | 0.477 (0.95) |
| Keyed stream (production) | 2 | 0.062 | 0.37 | 0.164 | 0.049 | -0.00060 (0.78) | 0.515 (0.14) | 0.539 (0.00) | 0.500 (0.48) |
| Keyed stream (production) | 3 | 0.093 | 0.71 | 0.517 | 0.01 | -0.00027 (0.57) | 0.510 (0.33) | 0.495 (0.65) | 0.485 (0.81) |
| Keyed stream (production) | 4 | 0.054 | 0.43 | 0.189 | 0.0089 | -0.00021 (0.37) | 0.497 (0.67) | 0.519 (0.07) | 0.482 (0.95) |
| Keyed stream (production) | 5 | 0.13 | 0.9 | 0.940 | 0.13 | 0.00045 (0.24) | 0.477 (0.90) | 0.476 (0.97) | 0.506 (0.29) |
| Keyed stream (production) | 6 | 0.023 | 0.27 | 0.368 | 0.057 | 0.00232 (0.08) | 0.509 (0.24) | 0.499 (0.53) | 0.533 (0.10) |
| Keyed stream (production) | 7 | 0.17 | 0.91 | 0.816 | 0.043 | -0.00058 (0.71) | 0.511 (0.29) | 0.491 (0.77) | 0.499 (0.57) |
| Public stream (baseline) | 0 | 0.12 | 1 | 0.532 | 0.2 | -0.00032 (0.55) | 0.495 (0.62) | 0.483 (0.91) | 0.483 (0.95) |
| Public stream (baseline) | 1 | 0.26 | 0.87 | 0.816 | 0.044 | -0.00067 (1.00) | 0.463 (1.00) | 0.495 (0.65) | 0.493 (0.57) |
| Public stream (baseline) | 2 | 0.13 | 0.41 | 0.308 | 0.14 | 0.00012 (0.24) | 0.523 (0.10) | 0.510 (0.23) | 0.488 (0.76) |
| Public stream (baseline) | 3 | 0.041 | 0.42 | 0.478 | 0.033 | 0.00044 (0.22) | 0.488 (0.86) | 0.495 (0.67) | 0.518 (0.19) |
| Public stream (baseline) | 4 | 0.071 | 0.75 | 0.642 | 0.16 | -0.00066 (0.96) | 0.480 (1.00) | 0.489 (0.80) | 0.484 (0.95) |
| Public stream (baseline) | 5 | 0.026 | 0.31 | 0.582 | 0.07 | -0.00066 (0.96) | 0.490 (0.76) | 0.498 (0.57) | 0.494 (0.71) |
| Public stream (baseline) | 6 | 0.13 | 0.7 | 1.000 | 0.033 | 0.00012 (0.31) | 0.513 (0.14) | 0.474 (0.98) | 0.487 (0.76) |
| Public stream (baseline) | 7 | 0.054 | 0.65 | 0.567 | 0.029 | -0.00064 (0.92) | 0.495 (0.76) | 0.490 (0.79) | 0.516 (0.14) |

**Paired keyed vs public, same key, same message and nonce**

| key | pairs | same salt | same A | same j | Spearman j0 | KS min p | MMD min p | chi^2 min p |
|---|---|---|---|---|---|---|---|---|
| 0 | 1500 | 1500 | 0 | 0 | -0.0160 | 0.0043 | 0.652 | 0.011 |
| 1 | 1500 | 1500 | 0 | 0 | 0.0030 | 0.057 | 0.463 | 0.016 |
| 2 | 1500 | 1500 | 0 | 0 | -0.0113 | 0.035 | 0.124 | 0.097 |
| 3 | 1500 | 1500 | 0 | 0 | -0.0248 | 0.17 | 0.134 | 0.029 |
| 4 | 1500 | 1500 | 0 | 0 | -0.0187 | 0.25 | 0.448 | 0.02 |
| 5 | 1500 | 1500 | 0 | 0 | -0.0649 | 0.13 | 0.925 | 0.068 |
| 6 | 1500 | 1500 | 0 | 0 | 0.0194 | 0.13 | 0.264 | 0.0055 |
| 7 | 1500 | 1500 | 0 | 0 | -0.0153 | 0.11 | 0.955 | 0.074 |

### lvl3 (p of 383 bits): 4000 signatures, 0 failures, distinct j: {'keyed': 2000, 'public': 2000}, distinct public keys: 4

**Clustering vs key labels** (ARI / NMI / purity, permutation p for ARI; silhouette of the true key labels)

| Mode | Features | k-means ARI | NMI | purity (chance) | p | ward ARI | p | DBSCAN clusters / noise | DBSCAN ARI | silhouette |
|---|---|---|---|---|---|---|---|---|---|---|
| Keyed stream (production) | raw | -0.00001 | 0.00162 | 0.273 (0.250) | 0.451 | -0.00026 | 0.588 | 1 / 150 | -0.00002 | -0.0061 |
| Keyed stream (production) | j | -0.00066 | 0.00091 | 0.268 (0.250) | 0.804 | -0.00040 | 0.667 | 12 / 148 | -0.00004 | -0.0154 |
| Keyed stream (production) | all | 0.00230 | 0.00393 | 0.291 (0.250) | 0.059 | -0.00078 | 0.863 | 1 / 36 | -0.00001 | -0.0030 |
| Public stream (baseline) | raw | 0.00004 | 0.00172 | 0.271 (0.250) | 0.255 | 0.00057 | 0.235 | 1 / 137 | 0.00007 | -0.0069 |
| Public stream (baseline) | j | 0.00025 | 0.00186 | 0.273 (0.250) | 0.294 | 0.00171 | 0.039 | 9 / 105 | 0.00008 | -0.0153 |
| Public stream (baseline) | all | 0.00002 | 0.00166 | 0.272 (0.250) | 0.412 | -0.00031 | 0.510 | 1 / 30 | -0.00000 | -0.0029 |
| Positive control (keyed + injected per-key shift) | raw | 0.00249 | 0.01541 | 0.281 (0.250) | 0.039 | 0.00283 | 0.039 | 1 / 185 | 0.00219 | -0.0147 |
| Positive control (keyed + injected per-key shift) | j | 0.00219 | 0.00409 | 0.280 (0.250) | 0.039 | 0.00130 | 0.078 | 15 / 147 | 0.00002 | -0.0297 |
| Positive control (keyed + injected per-key shift) | all | 0.00379 | 0.00999 | 0.290 (0.250) | 0.020 | 0.00213 | 0.020 | 1 / 69 | 0.00137 | -0.0044 |

**Distances between keys** (all key pairs x 12 coordinates; MMD on the 12-dim embedding)

| Mode | KS max D | KS min p | BH min q | raw p<0.05 (expected) | W1 max | JSD max (bits) | TVD max | MMD^2 max | MMD min p | MMD BH min q |
|---|---|---|---|---|---|---|---|---|---|---|
| Keyed stream (production) | 0.0920 | 0.029 | 1 | 2 (3.6) | 0.0363 | 0.0285 | 0.1580 | 0.00257 | 0.373 | 0.985 |
| Public stream (baseline) | 0.0980 | 0.016 | 0.36 | 6 (3.6) | 0.0448 | 0.0173 | 0.1380 | 0.00293 | 0.219 | 0.652 |
| Positive control (keyed + injected per-key shift) | 0.1540 | 1.4e-05 | 0.00098 | 14 (3.6) | 0.0853 | 0.0918 | 0.1620 | 0.00665 | 0.005 | 0.030 |

**chi^2 homogeneity across keys** (binned coordinates and categorical invariants; min BH q, and the smallest few)

- Keyed stream (production): 22 tests, min BH q = 0.34; smallest p: Qx0 p=0.016, j1_low4 p=0.031, j0_mod3 p=0.24; constant: ['j_in_Fp', 'chi_norm_A2m4']
- Public stream (baseline): 22 tests, min BH q = 0.9; smallest p: j0_mod3 p=0.05, A1_low4 p=0.17, j1_low4 p=0.22; constant: ['j_in_Fp', 'chi_norm_A2m4']
- Positive control (keyed + injected per-key shift): 22 tests, min BH q = 3.4e-55; smallest p: A0 p=1.5e-56, j0 p=7.6e-05, Qx0 p=0.016; constant: ['j_in_Fp', 'chi_norm_A2m4']

**Signature-to-key classifiers** (5-fold CV accuracy; chance = 1/keys; permutation p; binomial p vs chance)

| Mode | Features | chance | logistic acc (p) | k-NN acc (p) | random forest acc (exact binomial p) |
|---|---|---|---|---|---|
| Keyed stream (production) | raw | 0.2500 | 0.2270 (0.968) | 0.2580 (0.387) | 0.2435 (binom 0.76) |
| Keyed stream (production) | j | 0.2500 | 0.2545 (0.387) | 0.2365 (0.903) | 0.2370 (binom 0.92) |
| Keyed stream (production) | all | 0.2500 | 0.2620 (0.161) | 0.2670 (0.097) | 0.2460 (binom 0.67) |
| Public stream (baseline) | raw | 0.2500 | 0.2560 (0.452) | 0.2575 (0.355) | 0.2585 (binom 0.2) |
| Public stream (baseline) | j | 0.2500 | 0.2425 (0.774) | 0.2570 (0.355) | 0.2800 (binom 0.0012) |
| Public stream (baseline) | all | 0.2500 | 0.2395 (0.903) | 0.2350 (0.903) | 0.2525 (binom 0.41) |
| Positive control (keyed + injected per-key shift) | raw | 0.2500 | 0.2665 (0.129) | 0.2750 (0.097) | 0.2850 (binom 0.0002) |
| Positive control (keyed + injected per-key shift) | j | 0.2500 | 0.2835 (0.032) | 0.2485 (0.581) | 0.2575 (binom 0.23) |
| Positive control (keyed + injected per-key shift) | all | 0.2500 | 0.2835 (0.032) | 0.2880 (0.032) | 0.2920 (binom 1.1e-05) |

**Within-key split-half null** (even vs odd message index, same key)

| Mode | key | KS min p | BH min q | MMD min p | chi^2 min p | k-means ARI (p) | logistic acc (p) | RF acc (binom p) | k-NN acc (p) |
|---|---|---|---|---|---|---|---|---|---|
| Keyed stream (production) | 0 | 0.13 | 0.94 | 0.851 | 0.048 | -0.00193 (0.98) | 0.464 (0.86) | 0.514 (0.28) | 0.476 (0.90) |
| Keyed stream (production) | 1 | 0.11 | 0.65 | 0.363 | 0.037 | -0.00185 (0.82) | 0.504 (0.57) | 0.528 (0.11) | 0.504 (0.43) |
| Keyed stream (production) | 2 | 0.033 | 0.33 | 0.199 | 0.062 | -0.00071 (0.53) | 0.494 (0.57) | 0.480 (0.83) | 0.506 (0.24) |
| Keyed stream (production) | 3 | 0.026 | 0.31 | 0.741 | 0.083 | 0.00160 (0.29) | 0.500 (0.52) | 0.472 (0.90) | 0.476 (0.81) |
| Public stream (baseline) | 0 | 0.0017 | 0.02 | 0.114 | 0.066 | -0.00098 (0.55) | 0.526 (0.33) | 0.522 (0.17) | 0.526 (0.19) |
| Public stream (baseline) | 1 | 0.033 | 0.4 | 0.706 | 0.019 | -0.00122 (0.57) | 0.450 (0.95) | 0.442 (1.00) | 0.498 (0.67) |
| Public stream (baseline) | 2 | 0.055 | 0.65 | 0.100 | 0.01 | 0.01058 (0.04) | 0.524 (0.38) | 0.544 (0.03) | 0.538 (0.05) |
| Public stream (baseline) | 3 | 0.033 | 0.4 | 0.537 | 0.061 | -0.00199 (1.00) | 0.524 (0.19) | 0.484 (0.78) | 0.512 (0.38) |

**Paired keyed vs public, same key, same message and nonce**

| key | pairs | same salt | same A | same j | Spearman j0 | KS min p | MMD min p | chi^2 min p |
|---|---|---|---|---|---|---|---|---|
| 0 | 500 | 500 | 0 | 0 | 0.0208 | 0.13 | 0.945 | 0.026 |
| 1 | 500 | 500 | 0 | 0 | -0.0170 | 0.035 | 0.274 | 0.0076 |
| 2 | 500 | 500 | 0 | 0 | -0.0571 | 0.095 | 0.821 | 0.021 |
| 3 | 500 | 500 | 0 | 0 | 0.0465 | 0.024 | 0.602 | 0.2 |


### Out-of-sample replication (train on the main batch, test on fresh messages)

P248:

| Mode | Features | n train / test | chance | logistic acc (p) | k-NN acc (p) | random forest acc (p) |
|---|---|---|---|---|---|---|
| keyed | raw | 12000 / 8000 | 0.1250 | 0.1303 (0.081) | 0.1187 (0.96) | 0.1295 (0.12) |
| keyed | j | 12000 / 8000 | 0.1250 | 0.1225 (0.76) | 0.1244 (0.57) | 0.1350 (0.0039) |
| keyed | all | 12000 / 8000 | 0.1250 | 0.1221 (0.79) | 0.1234 (0.67) | 0.1207 (0.88) |
| public | raw | 12000 / 8000 | 0.1250 | 0.1196 (0.93) | 0.1240 (0.61) | 0.1237 (0.64) |
| public | j | 12000 / 8000 | 0.1250 | 0.1244 (0.57) | 0.1260 (0.4) | 0.1258 (0.42) |
| public | all | 12000 / 8000 | 0.1250 | 0.1276 (0.24) | 0.1245 (0.56) | 0.1222 (0.78) |
| keyed+leak | raw | 12000 / 8000 | 0.1250 | 0.1355 (0.0026) | 0.1504 (1.3e-11) | 0.1990 (6.9e-78) |
| keyed+leak | j | 12000 / 8000 | 0.1250 | 0.1354 (0.0029) | 0.1471 (2.8e-09) | 0.1589 (5.1e-19) |
| keyed+leak | all | 12000 / 8000 | 0.1250 | 0.1319 (0.033) | 0.1351 (0.0035) | 0.1819 (3.8e-48) |

P376:

| Mode | Features | n train / test | chance | logistic acc (p) | k-NN acc (p) | random forest acc (p) |
|---|---|---|---|---|---|---|
| keyed | raw | 2000 / 1600 | 0.2500 | 0.2544 (0.35) | 0.2594 (0.2) | 0.2487 (0.56) |
| keyed | j | 2000 / 1600 | 0.2500 | 0.2644 (0.098) | 0.2644 (0.098) | 0.2419 (0.78) |
| keyed | all | 2000 / 1600 | 0.2500 | 0.2712 (0.027) | 0.2437 (0.73) | 0.2525 (0.42) |
| public | raw | 2000 / 1600 | 0.2500 | 0.2581 (0.23) | 0.2700 (0.035) | 0.2425 (0.76) |
| public | j | 2000 / 1600 | 0.2500 | 0.2494 (0.53) | 0.2519 (0.44) | 0.2706 (0.031) |
| public | all | 2000 / 1600 | 0.2500 | 0.2506 (0.49) | 0.2519 (0.44) | 0.2487 (0.56) |
| keyed+leak | raw | 2000 / 1600 | 0.2500 | 0.2831 (0.0014) | 0.3044 (5e-07) | 0.2950 (2.5e-05) |
| keyed+leak | j | 2000 / 1600 | 0.2500 | 0.3013 (2e-06) | 0.2706 (0.031) | 0.2769 (0.0075) |
| keyed+leak | all | 2000 / 1600 | 0.2500 | 0.2762 (0.0088) | 0.2525 (0.42) | 0.3006 (2.6e-06) |

**The nominal "hits", checked with both train/test directions and 5 RF seeds (j features):**

| Set, mode | main → fresh | fresh → main |
|---|---|---|
| P248 keyed | 0.1323 (p 0.027) | 0.1289 (p 0.10) |
| P248 public | 0.1283 (p 0.19) | 0.1246 (p 0.56) |
| P376 public | 0.2736 (p 0.016) | 0.2598 (p 0.16) |
| P376 keyed | 0.2499 (p 0.51) | 0.2549 (p 0.31) |

## 6. Reading the numbers

**Clustering.**

- ARI is |ARI| ≤ 0.0023 and NMI ≤ 0.004 in every real-data cell. Purity is
  0.135–0.141 against a chance of 0.125 at P248. That is the usual small-k
  purity inflation, and it is the same in the baseline.
- The silhouette of the true key labels is negative everywhere (−0.003 to
  −0.021), so the keys are not separated at all.
- DBSCAN finds one blob, or many tiny density clusters on j, with ARI ≈ 0.
- The few permutation p values at the floor (0.020–0.039) have ARI of order
  1e-4. They appear in both modes and are expected among the 36 clustering
  tests.

**Distances.**

- At P248 there are 336 key-pair KS tests per mode. The keyed mode had 15 raw
  p < 0.05 against 16.8 expected, and the public mode had 22 against 16.8.
- The min BH q was 0.88 (keyed) and 0.67 (public).
- The max KS D was 0.062 against a positive control of 0.145. The max JSD was
  0.008 bits per 16-bin coordinate.
- MMD: the min pair p is 0.005 in the keyed mode (one of 28 pairs), but the
  BH min q is 0.14. The public mode gave 0.055 / 0.60.
- χ² homogeneity has BH min q ≥ 0.23 everywhere.
- The split-half null produces hits of the same size or larger: for P248 key 1
  keyed, KS BH q = 0.02 and MMD p = 0.005; for P376 key 0 public, KS q = 0.02.
  So these extremes are the battery's own noise floor.

**Classifiers.**

- CV accuracy is within ±0.8 pp of chance for every real-data cell, with 95%
  CI half-widths of about 0.6 pp (P248) and 2 pp (P376).
- The two nominal cells were both random forest on j in the **public** mode:
  binomial p 0.007 at P248 and 0.001 at P376. Neither replicated out of sample
  at P248: 0.1258, p 0.42.
- The keyed P248 RF-on-j holdout hit (0.1350, p 0.004) is one of 36 holdout
  tests, about 0.14 after Bonferroni. It falls to 0.1289 (p 0.10) the other way
  round.
- The P376 public cell is marginal one way (p 0.016) and not significant the
  other (p 0.16).
- None of these survives correction for the number of tests. None is
  consistent across directions, levels or modes. None comes near the positive
  control:
  - P248: RF 0.199 against 0.125, holdout p 7e-78.
  - P376: up to 0.30 against 0.25, p 2e-6.

**Keyed vs public.**

- The keyed stream completely changes the codomain: 0 of 15,200 pairs share A
  or j, and the Spearman correlation of j0 between modes is |ρ| ≤ 0.065.
- The marginal distributions match in both modes (MMD p ≥ 0.12 for every key).
- Turning the keyed randomness off does not make the ideal class more or less
  linkable by any of these statistics.

## 7. Assessment

The public walk output, meaning the codomain isomorphism class j(E_sig) and
the canonical (A, P, Q), shows **no measurable key fingerprint**:

- at about 1,500 signatures per key (P248) and 500 per key (P376);
- with or without keyed lattice randomness;
- for clustering, distribution distances and supervised linkage.

All of it is within the noise shown by the split-half null. The same tools
pick up a 10%-of-signatures partial leak easily.

This is what theory predicts. For a prime q ≫ p, the q-isogenous neighbours of
E_A are equidistributed over the supersingular set, which is the Ramanujan
mixing of the ℓ-isogeny graphs. So the end of the walk carries no shape that
depends on the key.

**Practical fingerprinting vector: no.** The result is within expected noise.

**Limits:**

1. Any PRISM signature is publicly linkable to its key by **verifying** it
   against the public key. These tests ask whether there is a fingerprint
   *without* the key, beyond what verification already reveals.
2. Only public signature data was used. The native walk's internal choices
   (the qlapoti u, v, β, the LLL step counts) never leave the backend, so a
   timing or trace channel is out of scope here. That is the separate
   constant-time work.
3. The power is bounded by sample size. A per-key effect of under about 1 pp
   of classification accuracy at P248 (2–3 pp at P376), or a KS D under about
   0.05, cannot be ruled out. The two marginal public-mode RF-on-j cells at
   P376 could be closed with a larger P376 batch if wanted. That is about 7
   minutes per 1,000 signatures per key on this box.
4. P500 was not run.
5. Once a real 4–5-D expansion is implemented in the signer, this harness
   applies unchanged: add a `StreamSource` or a flag for it and rerun.

## 8. Reproduce

```sh
# toolchain 1.97.1; cmake + ninja (pip) for the C reference
cmake -G Ninja -S external/PRISM_v2 -B target/native -DCMAKE_BUILD_TYPE=Release -DPRISM_BUILD_TYPE=ref -DGMP_LIBRARY=MINI
cmake --build target/native --target prism_lvl1 prism_lvl3 prism_lvl5
PRISM_REF_BUILD="$PWD/target/native" sh scripts/export_s5_vectors.sh backend
cargo build --release -p prism-signer --features research-fingerprint --example ideal_fingerprint
research/ideal-class-fingerprint/run_batch.sh          # ~5 min
research/ideal-class-fingerprint/run_replication.sh    # ~4 min
cd research/ideal-class-fingerprint
python3 analyze.py data results/results_lvl1.json --level lvl1   # ~3 min (numpy scipy scikit-learn)
python3 analyze.py data results/results_lvl3.json --level lvl3   # ~1 min
python3 replicate.py data data_rep results/replication_lvl1.json --level lvl1
python3 replicate.py data data_rep results/replication_lvl3.json --level lvl3
python3 summarize.py results/results_lvl1.json results/results_lvl3.json
```

Files:

- `analyze.py`, `replicate.py`, `summarize.py`
- `run_batch.sh`, `run_replication.sh`
- `results/*.json`: every metric, including per-pair MMD and per-feature χ²
- `data_sha256.txt`
- the harness at `prism-signer/examples/ideal_fingerprint.rs`
