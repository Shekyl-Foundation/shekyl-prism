# shekyl-prism Research Design Note (Round 0 — Revised): Rerandomizable Keys for Recipient-Only Output Keys

**Status:** Round 0 Design Note (Revised under Rick's 5 ratified rulings of 2026-12-24). **Specification, delta analysis, security model, cost estimates, and literature survey only — no code, no commits, no PRs.**  
**Date:** 2026-12-24  
**Target repository:** `Shekyl-Foundation/shekyl-prism` (inspected at `dev` @ `b75eec1`, PR #79 `docs/research-key-rerandomisation` noted)  
**Primary prior-art baselines:** ECLIPSE (`ePrint 2026/2312`, 37-page revision, §9 + Theorem 3 + Lemmas 1, 4, 5), PRISM-RK (`ePrint 2026/1169` + `giacomoborin/isogeny_swrk`), SoK: Signatures With Randomizable Keys (`ePrint 2023/1524`, Celi et al.)  
**Shekyl-core references:** `docs/design/PQ_OUTPUT_KEY_CUSTODY.md` (PR #2027), `docs/design/FCMP_SPEND_LINKABILITY.md` (§6.2, §7.5, §13), `docs/design/CRYPTO_AUDIT.md` (CA-8), `rust/shekyl-address/src/address.rs` (1,313-byte full address), `rust/shekyl-crypto-pq/src/{derivation.rs,output.rs}`  
**Scope boundary:** Not on any genesis path; nothing here blocks or modifies `shekyl-core` v3 genesis (OKC-Q1).

---

## 1. Executive Verdict & Delta Against Prior Art

**Verdict: FEASIBLE WITH CONDITIONS.**

No hard mathematical or structural stop-condition from §6 of the research brief triggers. Reading the full 37-page revision of **ECLIPSE (`ePrint 2026/2312`)**, **SoK: Signatures With Randomizable Keys (`ePrint 2023/1524`)**, **`giacomoborin/isogeny_swrk`**, and **`Dustin-Ray/eclipse-rs`** confirms that PRISM key rerandomization is already established in the 2026 literature and implemented in both SageMath and Rust. Crucially, reading these sources corrected a major error in the initial Round 0 draft: **PRISM signatures *do* adapt across rerandomization walks** (because the response degree $q$ is odd and coprime to $2^k$), which makes **`A_bytes` in the challenge hash strictly load-bearing** and turns known-tweak strong unforgeability into a **ROM reduction to Problem 4 of `2026/443`** rather than a brand-new assumption (with the derived-key reduction step and Stage 3 sampler uniformity bound as the exact open proof obligations for external cryptographer review).

### 1.1 Ratified Rulings Incorporated (Rick, 2026-12-24)

| Ruling | Decision | Impact in This Note |
| :--- | :--- | :--- |
| **Ruling 1** | **Two full hops ($k = 2e$) at every parameter set** (no per-set trimmed second hop; 1-hop is not a candidate, though its timing falls out of the 2-hop benchmark). | §3 & §6 specify $k = 2e$ everywhere and report exact statistical distance in bits per set against `2026/1169` Prop. 6. |
| **Ruling 2** | **Mandatory constant-rate `H(pk')` verification under CA-8** (precedent: `FCMP_SPEND_LINKABILITY.md §6.2`, ratified 2026-09-14). Never lazy or optional; mismatch is a named wallet state. Working assumption: own constant-rate cadence off per-block hot slots. | §5 removes all "optional/lazy" wording and documents the named wallet state and catch-up unit cost. |
| **Ruling 3** | **Prior-art gate satisfied before Deliverable 3:** ECLIPSE `2026/2312` (37-page rev), SoK `2023/1524`, `isogeny_swrk`, and `eclipse-rs` read in full; note structured as a clean delta against them. | Table 1.2 & §8 record exact read status and every delta (what we take, what we change, and why). |
| **Ruling 4** | **External cryptographer review target:** Base SUF-CMA reduces to Problem 4 of `2026/443` (ECLIPSE Theorem 3); the **derived-key reduction step** and **Stage 3 response-sampler uniformity bound** are the exact open proof items for outside review. | §4 & §9 pin these exact obligations (and replace the earlier coprimality claim). |
| **Ruling 5** | **Deliverable 3 positive control for load-bearing key-in-hash:** Move a signature across the walk, demonstrate it passes the isogeny relation under the derived key with the old digest, and is refused *only* by the hash check on `A_bytes`. | §4.2 & Diagram 3 specify this exact test vector and refusal boundary. |

### 1.2 Delta Summary Table: `2026/1169` (PRISM-RK) vs ECLIPSE §9 vs `shekyl-prism`

| Dimension | `2026/1169` / `isogeny_swrk` (PRISM-RK) | ECLIPSE §9 / `eclipse-rs` (`2026/2312`, 37p) | `shekyl-prism` (This Design) | Rationale for Delta |
| :--- | :--- | :--- | :--- | :--- |
| **Public key wire format** | Curve + $2^a$-torsion basis + pairing (Sage prototype) | Canonical Montgomery $A$ (largest of 6) + **1-byte basis hint** (83 / 129 / 169 B) | **Bare canonical Montgomery $A$ only** (least of 6, **no hint byte**, ledger **D9**; 64 / 82 / 96 / 128 / 168 B; +4 B `SetId`) | Preserves `shekyl-prism` **D9**; closes **O28** by requiring canonical Montgomery model on both `keygen` and `rerandomize_public`. |
| **Walk hops & degree** | $r = \lceil 2\log_2 p / (f-a) \rceil$ hops of degree $2^{f-a}$ | 2 hops of degree $2^{f-2}$ ($k = 2e-4$: 644 / 996 / 1324), no stitch (2-step backtrack allowed) | **2 full hops of degree $2^e$ ($k = 2e$: 496 / 648 / 752 / 1000 / 1328)** with **non-backtracking stitch** (Ruling 1) | Uses full $2^e$-torsion; non-backtracking stitch eliminates the 2-step boundary cancellation and matches `2026/1169` Theorem 1 directly without slack loss. |
| **Tweak / randomizer expansion** | Random scalar list per hop | `SHAKE256("ECLIPSE-rk-path-v1" \|\| A(E_vk) \|\| rho)` with 3/4 rejection sampling | `cSHAKE256("shekyl-prism-rerand-walk-v1"; SetId \|\| A_bytes \|\| tweak \|\| ctr)` with **constant-time** 128-bit mod-3 branch select (no secret-dependent rejection loop) | Required by G7 / beta-gate constant-time rules because `tweak` is secret against chain observers. |
| **Key validation (`check_public`)** | Assumes valid supersingular input | Canonical decode + hint basis at $2^t$ | Canonical decode + reject $A^2=4$ & $j\in\{0,1728\}$ + canonical model + **exact Hasse supersingularity proof** via full $(\mathbb{Z}/2^e\mathbb{Z})^2$ torsion ($2^e > 4f$) + affine-normalized basis (**O21**) | Closes **O21** and prevents invalid-curve / non-supersingular sender attacks deterministically. |
| **Signature adaptation (`Adapt`)** | Implemented (`update_sign.py`, 2-D isogeny on full $2^f$-torsion) | Noted in §9 (sketched for Theorem 3 extension) | **NOT exposed as a public API**; used *only* as an adversarial security analysis tool and **Deliverable 3 positive control** (Ruling 5) | Shekyl binds `A_bytes` in `cSHAKE256`, so legitimate signatures never migrate across keys; adaptation proves why `A_bytes` in hash is load-bearing. |
| **Response primality test** | `is_pseudoprime` (Sage) | Random-base Miller–Rabin ($t = 9/19/28$ + margin; notes $\approx \lambda$ rounds for deterministic consensus) | Deterministic Baillie–PSW (ledger **D7**, open review **O1**) | Preserves `shekyl-prism` consensus determinism; records ECLIPSE's worst-case MR bound as a by-product (§7). |
| **Secret carrying (`RandSK`)** | Generic ideal translation (4.99–7.78 keygens in Sage) | Per-hop pullback + compose + prime-norm equivalent + translate (3 translations = 3.26 keygens = 168.8 Mc at Level I) | Same per-hop ideal composition & odd-prime reduction (claim-time only; Stage 3 `IdealToIsogeny` dependency) | Keeps scan time secret-free; Deliverable 3 uses Sage / C oracle until Stage 3 lands. |

---

## 2. Ideal- and Isogeny-Level Construction

### 2.1 Algebraic Setting & Canonical Key Form (Closing O28 & O21)

Let $p = f \cdot 2^e - 1$ be one of the five ruled `shekyl-prism` primes (`p248`, `p324`, `p376`, `p500`, `p664`). Let $E_0 / \mathbb{F}_{p^2}$ ($A = 0$, $j = 1728$) be the public starting curve with maximal order $\mathcal{O}_0 \cong \mathrm{End}(E_0)$ and canonical basis $(P_0, Q_0)$ of $E_0[2^e]$ (Algorithm B.1 of SQIsign v3.0, ledger **C20**).

- **Public key (`pk`):** Bare canonical Montgomery coefficient $A_B \in \mathbb{F}_{p^2}$ (least of the up to 6 rational Montgomery models `±A`, `±(3α+A)/λ` under little-endian `re || im` order, matching `VERIFIER_SPEC.md` response normalization and **closing ledger O28**). Rejects $A^2 = 4$ (singular) and $j \in \{0, 1728\}$ ($A = 0$, $2A^2 = 9$, $A^2 = 3$). Carries **no hint byte** (ledger **D9**).
- **Canonical basis (closing ledger O21):** Derived deterministically from $A_B$ alone via the bounded basis search (`WIDTH_BITS` bound), with $(P_B, Q_B)$ **affine-normalized ($Z = 1$)** before `torsion::difference` so the square-root parity rule cannot depend on projective scaling.
- **Secret key (`sk`):** $(I_B, M_B, \mathsf{seed}_{\text{salt}})$, where $I_B$ is a primitive left $\mathcal{O}_0$-ideal of odd prime norm $N_B \approx \sqrt{p}$ connecting $E_0 \to E_B$, and $M_B \in \mathrm{GL}_2(\mathbb{Z}/2^e\mathbb{Z})$ satisfies $\binom{P_B}{Q_B} = M_B \cdot \phi_B \binom{P_0}{Q_0}$.

```mermaid
flowchart LR
  subgraph PublicWalk["Public Path: rerandomize_public(pk, tweak) — Sender & Mandatory CA-8 Scan"]
    direction LR
    EB["E_B (pk = A_B)<br/>Canonical model (O28)"]
    E1["E_1<br/>Push dual kernel D_1"]
    EP["E' (pk' = A')<br/>Canonical least model"]
    EB -->|"Hop 1: deg 2^e<br/>K_1 = P_B + [k_1]Q_B<br/>CT 3-pt ladder + 4-isog chain"| E1
    E1 -->|"Hop 2: deg 2^e (non-backtracking)<br/>Exclude [2^(e-1)]D_1 in CT<br/>Total k = 2e"| EP
  end

  subgraph SecretWalk["Secret Path: rerandomize_secret(sk, tweak) — Claim Time Only"]
    direction LR
    IB["I_B (odd prime norm N_B)<br/>M_B on E_B[2^e]"]
    I1["I_1 = I_B ∩ J_1<br/>Reduce → I_1^red (odd prime norm)<br/>Translate → M_1 on E_1[2^e]"]
    IP["I' = I_1^red ∩ J_2<br/>Reduce → I'_red (odd prime norm)<br/>Translate → M' on E'[2^e]"]
    IB -->|"Pull K_1 to E_0[2^e] via M_B<br/>Ideal J_1 of norm 2^e"| I1
    I1 -->|"Pull K_2 to E_0[2^e] via M_1<br/>Ideal J_2 of norm 2^e"| IP
  end

  EP -. "Codomain check:<br/>codomain(I'_red) == E'" .-> IP
```

### 2.2 The Five Operations

1. **`keygen(seed: [u8; 32]) -> (pk, sk)`:** Expand `seed` via `cSHAKE256("shekyl-prism-rerand-keygen-v1"; SetId || seed)`, sample mixing left $\mathcal{O}_0$-ideal of prime norm $> 2^{2\cdot\text{WIDTH\_BITS}}$ (ledger **R1**), reduce to odd-norm $I_B$, compute $\phi_B: E_0 \to E_B$, canonicalize $E_B$ to its least Montgomery coefficient $A_B$ (resampling on $j \in \{0, 1728\}$), and compute $M_B \in \mathrm{GL}_2(\mathbb{Z}/2^e\mathbb{Z})$. Recoverable from the wallet master seed alone.
2. **`check_public(pk) -> Result<CheckedPk, Error>`:** Verify exact byte length, canonical $\mathbb{F}_p$ bounds, $A^2 \ne 4$, $j \notin \{0, 1728\}$, canonical least Montgomery model, affine-normalized canonical basis $(P_B, Q_B)$, and $\mathrm{ord}(P_B) = \mathrm{ord}(Q_B) = \mathrm{ord}(P_B - Q_B) = 2^e$ via $3(e-1)$ doublings. Because $2^e > 4f$ holds for all five primes, $(p+1)^2 = f^2 2^{2e}$ is the *unique* multiple of $2^{2e}$ in the Hasse interval $[p^2+1-2p, p^2+1+2p]$, so this is an **exact, deterministic supersingularity proof**.
3. **`rerandomize_public(pk, tweak: [u8; 32]) -> pk'`:** Expand `tweak` into two full hops of degree $2^e$ ($k = 2e$, **Ruling 1**).
   - **Hop 1 ($\psi_1: E_B \to E_1$, deg $2^e$):** Constant-time 128-bit mod-3 branch selection over the $3 \cdot 2^{e-1}$ cyclic subgroups of $E_B[2^e]$ (conditional swap of $(P_B, Q_B)$), constant-time 3-point Montgomery ladder, optimal-strategy 4-isogeny chain ($e/2$ steps), pushing the complementary basis point to obtain dual-kernel generator $D_1 \in E_1[2^e]$.
   - **Hop 2 ($\psi_2: E_1 \to E'$, deg $2^e$, non-backtracking):** Derive canonical basis $(P_1, Q_1)$ on $E_1$ (fixed-iteration constant-time search bound to prevent curve-dependent timing leaks on intermediate $E_1$). Compare $[2^{e-1}]D_1 \in E_1[2]$ in constant time against the three 2-torsion points of $(P_1, Q_1)$ to select the two non-backtracking directions, pick one with 1 bit from `cSHAKE256`, and run the second optimal-strategy 4-isogeny chain.
   - **Canonicalize $E'$:** Map $E'$ to its least Montgomery coefficient $A'$ (incrementing domain-separated counter and repeating if $j(E') \in \{0, 1728\}$, probability $\approx 24/p$).
4. **`rerandomize_secret(sk, tweak: [u8; 32]) -> sk'` (Claim time only):** Follow the exact same two-hop curve path. Per hop $i \in \{1, 2\}$, pull $K_i$ back to $E_0[2^e]$ via $M_{i-1}$, construct left $\mathcal{O}_0$-ideal $J_i = \mathcal{O}_0 \cdot 2^e + \mathcal{O}_0 \cdot \alpha_i$ of norm $2^e$, intersect $I_i = I_{i-1} \cap J_i$ (coprime norms since $N_{i-1}$ is odd), reduce to an equivalent primitive odd prime-norm ideal $I_i^{\text{red}}$ (Stage 2d + Stage 3), translate via `IdealToIsogeny` to compute $M_i$ on $E_i[2^e]$, and assert codomain equals $E_i$ (matching ECLIPSE §9's three-translation structure). Derive salt-PRF key $\mathsf{seed}'_{\text{salt}} = \text{cSHAKE256}(\text{"shekyl-prism-rerand-salt-v1"}; \mathsf{SetId} \parallel \mathsf{seed}_{\text{salt}} \parallel \mathsf{tweak})$.
5. **`sign(sk', msg)` / `verify(pk', msg, sig)`:** Unchanged `shekyl-prism` signing and verification. Claim transcripts carry domain prefix `"shekyl-claim-prism-v1" || SetId || ...`, restricting rerandomized keys to Shekyl claims only.

### 2.3 Tweak-to-Kernel Expansion & Domain Separation

| Purpose | Mechanism & Domain String | Input | Output |
| :--- | :--- | :--- | :--- |
| Shekyl output tweak | `HKDF-SHA3-256` (`"shekyl-v4-prism-output-tweak-v1"`) | `ikm = combined_ss`, `salt = output_index_le8` | 32-byte `tweak` (0 wire bytes) |
| Keygen PRG | `cSHAKE256` (`"shekyl-prism-rerand-keygen-v1"`) | `SetId \|\| seed` | Ideal sampling stream |
| Walk expansion | `cSHAKE256` (`"shekyl-prism-rerand-walk-v1"`) | `SetId \|\| A_bytes \|\| tweak \|\| ctr_u8` | Uniform $(r_0, k_1, b_2, k_2)$ for $3 \cdot 2^{2e-1}$ non-backtracking walks (bias $< 2^{-128}$) |
| Salt-PRF key | `cSHAKE256` (`"shekyl-prism-rerand-salt-v1"`) | `SetId \|\| sk_salt_key \|\| tweak` | 32-byte salt-PRF key for `sk'` |
| Claim signing | `cSHAKE256` (`"shekyl-claim-prism-v1"`) | `SetId \|\| claim_transcript` | Claim message passed to `sign`/`verify` |

---

## 3. Unlinkability, Walk Length & Ratified Ruling 1

By **`2026/1169` Theorem 1 / Proposition 6** (quoted and empirically verified in **ECLIPSE `2026/2312` §9**, using the Ramanujan spectral gap of the 3-regular supersingular 2-isogeny graph $\mathcal{G}_2(p)$), a uniform non-backtracking walk of length $k$ reaches statistical distance $\le 2^{-\lambda}$ from the stationary distribution once:
$$k \ge k_{\min}(\lambda) = \lceil \log_2(p) + 2\lambda + \log_2(k) \rceil.$$

Under **Ratified Ruling 1**, `shekyl-prism` fixes **two full hops ($k = 2e$) at every parameter set** (with a non-backtracking stitch between hops, no per-set trimmed second hop; 1-hop is excluded as a candidate). The effective statistical distance achieved at $k = 2e$ is $\lambda_{\text{stat}} \approx \frac{1}{2}(2e - \log_2 p - \log_2(2e))$ bits:

| Parameter Set | Prime $p$ | $\log_2 p$ | Nominal $\lambda$ | `2026/1169` Prop. 6 $k_{\min}(\lambda)$ | **Ratified $k = 2e$** | **Statistical Distance (bits)** | Meets Nominal $\lambda$? |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| **`p248`** (Round 2) | $5\cdot 2^{248}-1$ | 250.32 | 128 | 516 | **496** | **118 bits** | **No** (−10 bits; Round-2 comparison row) |
| **`p324`** (Round 3) | $3\cdot 2^{324}-1$ | 325.58 | 128 | 591 | **648** | **157 bits** | **Yes** (+29 bits margin) |
| **`p376`** (Round 2) | $65\cdot 2^{376}-1$ | 382.02 | 192 | 776 | **752** | **180 bits** | **No** (−12 bits; Round-2 comparison row) |
| **`p500` ★** (Target) | $27\cdot 2^{500}-1$ | 504.75 | 192 | **899** | **1,000** | **243 bits** | **Yes** (+51 bits margin) |
| **`p664`** (Round 3) | $17\cdot 2^{664}-1$ | 668.09 | 256 | 1,191 | **1,328** | **325 bits** | **Yes** (+69 bits margin) |

*Note on unlinkability wording:* At the **isogeny layer**, $k = 2e$ at all three Round-3 primes (`p324`, `p500`, `p664`) achieves statistical unlinkability with **no added isogeny assumption** (defeating classical MITM and Tani quantum claw-finding without a Decisional Isogeny-Path assumption). At the **Shekyl system level**, unlinkability remains **computational on the hybrid KEM + hash** because the KEM ciphertext is on chain and `OKC-F2` lists other holders of `combined_ss`.

---

## 4. Security Analysis in SoK (`2023/1524`) Terms & Corrected §5.2

### 4.1 Formal Security Targets (SoK `2023/1524`)

Following **Celi, Griffy, Hanzlik, Perez-Kempner, and Slamanig (`ePrint 2023/1524`)**:
- **Unforgeability:** **SoK Definition 15 with $\alpha = 1$ (`1-UNF`)**, where the adversary chooses the randomizer `tweak` (known-tweak sender adversary), strengthened to the **strong unforgeability form** recording `(randomizer / derived key, message, signature)` tuples (as in Eaton–Lepoint–Wood / **SoK Definition 13** and **ECLIPSE §9**), rather than only Fleischhacker et al.'s weaker Definition 9.
- **Unlinkability:** **SoK Definition 16**, targeting at least **`(0, 0, 3)-UNL`** alongside `1-UNF` — the exact combination required for stealth addresses in **SoK §5.4** (adversary sees signatures under both original and randomized keys, without knowing the randomizer).
- **Unextractability (SoK Definition 17):** Explicitly **not required**, because Shekyl addresses (`pk`) are public (unlike Tor v3 onion services, which require `(0, 1)-UNE` / key-blinding without unblinding).

### 4.2 Corrected §5.2: Signature Adaptation, ROM Reduction to Problem 4, and Load-Bearing Key-in-Hash

**Correction of initial draft:** The first Round 0 draft erroneously claimed that because $\deg(\psi) = 2^k$ is not coprime to $2^e$, signatures cannot be adapted across $\psi$ and known-tweak unforgeability cannot reduce to plain PRISM. **That claim was wrong.**

In fact, **PRISM signatures *do* adapt across rerandomization walks**:
1. **Why adaptation works (`2026/1169` `Adapt` / `update_sign.py`; ECLIPSE §9):** The signature isogeny $\sigma : E_B \to E_{\text{sig}}$ has **odd prime degree $q = 2^{2e-5} - s^2$**, which *is* coprime to $\deg(\psi) = 2^k$! Anyone holding a valid signature $(E_{\text{sig}}, P_{\text{sig}}, Q_{\text{sig}}, \text{salt})$ can rebuild the 2-D isogeny $\Phi$ from $(P_B, P_{\text{sig}}), (Q_B, Q_{\text{sig}})$ and evaluate $\sigma$ on the full $2^e$-torsion (as `isogeny_swrk/update_sign.py` `evaluate_basis` does directly).
2. **With `shekyl-prism`'s 2 bits of torsion slack ($e' = e - 2$):** Stepwise pushforward along each 2-isogeny step of $\psi$ resolves the 2-bit ambiguity via the Weil pairing (2 candidate lifts per 2-isogeny step) + the verifier check (**ECLIPSE Lemma 4** / `ACCEPTANCE_ARGUMENT.md`: two degree-$q$ isogenies agreeing on $> 4q$ points are equal). Over $2e = 1{,}000$ steps at `p500`, stepwise adaptation takes at most $\approx 2{,}000$ verifier evaluations — **minutes on a desktop**.

```mermaid
flowchart TD
  SIG["Valid Signature σ on E_B<br/>deg(σ) = q (odd, gcd(q, 2^k) = 1)<br/>digest s = cSHAKE256(A_B || salt || msg)"]
  WALK["Known Walk ψ: E_B → E'<br/>deg(ψ) = 2^(2e)"]
  ADAPT["Public Adapt(σ, ψ)<br/>Rebuild 2-D isogeny (update_sign.py)<br/>or stepwise Weil pairing + verifier check<br/>(≤ 2,000 verify runs at p500)"]
  SIGP["Adapted Isogeny σ': E' → E'_sig<br/>EXACT degree q = 2^(2e-5) − s^2"]
  REL["Isogeny Relation Check under E'<br/>(with old digest s)"]
  HASH["Challenge Hash Check under E'<br/>s' = cSHAKE256(A' || salt || msg)"]

  SIG --> ADAPT
  WALK --> ADAPT
  ADAPT --> SIGP
  SIGP --> REL
  REL -->|"PASSES! (ECLIPSE Lemma 4)<br/>Proves adaptation works"| HASH
  HASH -->|"REFUSED! (s' ≠ s because A' ≠ A_B)<br/>Load-bearing security barrier<br/>& Deliverable 3 Positive Control (Ruling 5)"| OUT["Forgery Blocked"]
```

**Four Mandatory Consequences of Signature Adaptation:**
1. **ROM reduction to Problem 4 of `2026/443` (Ruling 4):** Known-tweak strong unforgeability reduces in the ROM to **Problem 4 of `2026/443`** (the chosen-degree `SPEDIO_2` oracle assumption of `SECURITY_ARGUMENT.md §6` — *not* Problem 5, which does not cover reusing a previously signed digest). The base-scheme SUF-CMA theorem is proved in **ECLIPSE Theorem 3** (using Lemmas 1, 4, and 5). Extending Theorem 3 to **derived keys** (pushing the oracle's isogeny forward along $\psi$ and pulling a forgery back along $\hat{\psi}$, exact because $\gcd(q, 2^k) = 1$) is sketched in ECLIPSE §9 and is the **exact open proof obligation** for independent isogeny-cryptographer review — not a new hardness assumption unless the sampler condition below fails.
2. **`A_bytes` in the challenge hash is strictly load-bearing (Ruling 5):** Without `A_bytes` inside `cSHAKE256("shekyl-prism-challenge-v2"; A_bytes || salt || message)`, an attacker holding *any* signature on $E_B$ could adapt it across $\psi$ into a valid forgery on $E'$ in minutes. **Deliverable 3 positive control (Ruling 5):** Implement the adaptation move, confirm the adapted signature **passes** the isogeny check under $E'$ with the old digest $s$, and is **refused solely by the challenge hash check** on `A_bytes`.
3. **Ledger O28 is now decided:** Both `keygen` and `rerandomize_public` must emit keys in the **exact same canonical Montgomery model** (least of 6) so `A_bytes` uniquely identifies the isomorphism class and cannot leak walk history.
4. **New Stage 3 requirement — proved response-sampler uniformity bound:** ECLIPSE Theorem 3 relies on proving its response sampler is within statistical distance **$2/(d+1) < 2^{-(2e'-3)}$** of uniform over the $d+1$ cyclic isogenies of degree $d$ (`2026/2312` lines 1343–1348). `SECURITY_ARGUMENT.md §6` currently leaves `shekyl-prism`'s sampler uniformity open; that gap does **not** carry safely across derived keys and must be closed in Stage 3 before any derived-key SUF-CMA claim.

### 4.3 Security Property Matrix & 2025–2026 Cryptanalysis Evaluation

| Property / Paper | Adversary / Attack Class | Status / Gains from Known $\psi$? | Notes & Mitigations |
| :--- | :--- | :--- | :--- |
| **Strong `1-UNF` (SoK Def. 15 + 13)** | Sender knowing $E_B$, all $t_i, \psi_i$, adaptive oracle on $E'_i$ | **OPEN (Proof obligation)** | Reduces in ROM to **Problem 4 of `2026/443`** via adaptation (ECLIPSE Thm 3 base proved; derived-key extension + Stage 3 sampler uniformity open for external review). |
| **`(0, 0, 3)-UNL` (SoK Def. 16)** | Chain observer without `tweak` | **PROVED (Isogeny)** / **Comp. (System)** | **No added isogeny assumption** at Round-3 primes ($k=2e > k_{\min}$); system-level unlinkability is computational on hybrid KEM + hash. |
| **Weak keys & sender grinding** | Malicious recipient / grinding sender | **PARTIAL / PROVED** | `check_public` proves exact supersingularity ($2^e > 4f$) and rejects $j \in \{0, 1728\}$; grinding hits weak set $S$ at cost $\Omega(p / 12|S|)$. |
| **Wesolowski (`2026/1486`) & Mamah (`2026/1821`)** | $p^{1/3+o(1)}$ EndRing & quantum claw-finding | **No gain** | Priced into `p500` target; 2-hop mixing ($k=2e$) defeats claw-finding without extra assumptions. |
| **Nakagawa & Onuki (`2025/1602`)** | Small-extension $q$-torsion on PRISM-id | **No gain** | $q$-torsion extension degree depends only on $(p, q)$, not on $E'$; PRISM-sig unaffected. |
| **Cottaar et al. (`2026/906`, Weakened PRISM)** | Weak primality tests | **No gain** | Orthogonal to rerandomization; see §7 by-product on ECLIPSE's worst-case Miller–Rabin bound. |
| **Gilchrist, Lai, Meyer (`2026/1944`)** | 1–2 first-order fault injections on masking matrix $M$ | **YES (Amplified)** | Compromising *any* `sk'` with known $\psi$ pulls back to master $\mathrm{End}(E_B)$. **Mandatory:** verify-before-release on claim signing. |
| **Kim et al. (`2026/2508`)** | Quaternion side-channel ideal reconstruction | **YES (Amplified)** | Same master-key amplification; reinforces **G7 / G4** constant-time hardening for `rerandomize_secret` and `sign`. |
| **Corte-Real Santos et al. (`CiC 2026`)** | Orientation-based isogeny solvers | **No gain** | $\psi: E_B \to E'$ does not orient $E_B$ or $E'$. |
| **SPRITZ (`2026/945`) & SPIDER (`2026/2701`)** | Constructive (threshold PRISM; sigma-protocol PoK / IBS) | N/A | SPIDER informs §6.3 stretch privacy analysis (128–192 rounds, tens of KB, does not hide $E'$). |

---

## 5. Mandatory Constant-Rate Scan Policy (Ratified Ruling 2)

```mermaid
sequenceDiagram
  autonumber
  participant S as Sender
  participant C as Chain (Output Record)
  participant W as Recipient Wallet (CA-8)
  participant V as Verifier (Claim Time)

  Note over S: Address carries master pk (+128 B at p500)
  S->>S: check_public(pk) [cached per address]
  S->>S: tweak = HKDF(combined_ss, idx)<br/>pk' = rerandomize_public(pk, tweak) [k = 2e]
  S->>C: Publish output with 32-byte H(pk')

  Note over W: Hot per-block CA-8 sync detects ownership<br/>(view tag + ML-KEM + Ed25519)
  C->>W: Owned output queued for mandatory H(pk') check
  rect rgba(120, 120, 120, 0.12)
    Note over W: Dedicated Constant-Rate CA-8 Cadence<br/>(off per-block hot slots; NEVER lazy)
    W->>W: pk'_local = rerandomize_public(pk, tweak)
    alt H(pk'_local) == H(pk')
      W->>W: State: Claim-Safe (PQ output key verified)
    else H(pk'_local) != H(pk')
      W->>W: Named Wallet State: Not Claim-Safe<br/>(spendable today via v3; user can sweep to self)
    end
  end

  Note over W,V: Rare Claim Event (seconds acceptable)
  W->>W: sk' = rerandomize_secret(sk, tweak)
  W->>W: sig = sign(sk', "shekyl-claim-prism-v1" || tx) [verify-before-release]
  W->>V: Reveal pk' || sig (832 B bare at p500)
  V->>V: verify(pk', msg, sig) [unchanged PRISM verifier]
```

Per **Ratified Ruling 2** (precedent: `FCMP_SPEND_LINKABILITY.md §6.2`, ratified 2026-09-14):
1. **`H(pk')` verification is mandatory** — never optional, never skipped, and **never run lazily** at claim or user-inspection time.
2. **Named wallet state on mismatch:** If `H(rerandomize_public(pk, tweak)) != H(pk')` in the output record, the wallet marks the output in a **named state surfaced to the user** (spendable today under v3 classical+PQ rules, *not* claim-safe; the user/wallet can sweep to self to restore full claim safety).
3. **Constant-rate CA-8 cadence:** The check runs **only on a constant-rate cadence under CA-8**. Working assumption: it runs on its **own constant-rate cadence off the per-block hot slots** so normal block sync is not stalled. Exact cadence, queue bound, and visibility rules belong to a `shekyl-core` wallet-lane design round *after* Deliverable 4 measures real Pi 4 timings.
4. **Catch-up unit cost (at current `p500` estimate of ~75.8 ms Pi 4 / ~11.0 ms x86 per walk):** At 1 slot per block over 100,000 blocks, catch-up costs **~2.1 hours of Pi 4 CPU** (**~18.3 minutes on x86_64**) — a concrete unit cost that Deliverable 4 will pin on real Pi 4 hardware.

---

## 6. Parameter Sets, Sizes, Floor-Device Costs & PQ Baselines

### 6.1 Five-Set Table (Calibrated Pi 4 & x86_64 Estimates + ECLIPSE Cross-Check Caveat)

Calibrated from `shekyl-prism`'s measured $\mathbb{F}_{p^2}$ timings (`codomain_refusal_pi4_2026-11-16.txt` and `x86_64`, Rust 1.94.0 scalar, cross-checked within 1% against `op-counts.txt`). Today's full Shekyl address (`rust/shekyl-address/src/address.rs`) is **1,313 bytes** (129 B classical bound segment + 1,184 B ML-KEM-768 encap key). Because the sender needs the recipient's master curve `pk` to walk from, **address size grows by `|pk|`** (+128 B at `p500`, vs OKC-Q1(a)'s +32 B).

| Set | Prime $p$ | Bare `pk'` / `sig` (+4B tag) | Address Growth (vs 1,313 B) | `check_public` (Pi4 / x86) | 1-Hop Ref. (Pi4 / x86) | **Ratified 2-Hop $k=2e$ (Pi4 / x86)** | Measured Verify (Pi4 / x86) |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| **`p248`** | $5\cdot 2^{248}-1$ | 64 B / 352 B | +64 B (+4.9%) | 2.0 / 0.27 ms | 6.0 / 0.79 ms | **11.0 / 1.45 ms** | 89.1 / 11.4 ms |
| **`p324`** | $3\cdot 2^{324}-1$ | 82 B / 458 B | +82 B (+6.2%) | 4.8 / 0.65 ms | 14.8 / 1.98 ms | **27.1 / 3.63 ms** | 192.1 / 25.0 ms |
| **`p376`** | $65\cdot 2^{376}-1$ | 96 B / 528 B | +96 B (+7.3%) | 5.5 / 0.81 ms | 17.2 / 2.49 ms | **31.6 / 4.58 ms** | 231.7 / 32.5 ms |
| **`p500` ★** | $27\cdot 2^{500}-1$ | **128 B / 704 B** | **+128 B (+9.7%)** | **12.9 / 1.87 ms** | **41.1 / 5.95 ms** | **75.8 / 10.97 ms** | **521.1 / 73.9 ms** |
| **`p664`** | $17\cdot 2^{664}-1$ | 168 B / 936 B | +168 B (+12.8%) | 29.8 / 4.10 ms | 98.0 / 13.40 ms | **181.0 / 24.76 ms** | 1171.3 / 165.0 ms |

```mermaid
xychart-beta
  title "Estimated Pi 4 Cost by Parameter Set (ms) — check_public vs 1-Hop Ref vs Ratified 2-Hop k=2e"
  x-axis ["p248", "p324", "p376", "p500 (Target)", "p664"]
  y-axis "Estimated Time on Pi 4 (ms)" 0 --> 200
  bar [2.0, 4.8, 5.5, 12.9, 29.8]
  bar [6.0, 14.8, 17.2, 41.1, 98.0]
  bar [11.0, 27.1, 31.6, 75.8, 181.0]
```
*(Series order: 1st bar = `check_public`, 2nd bar = 1-hop reference, 3rd bar = ratified 2-hop $k=2e$.)*

**Important Calibration & Implementation Caveats:**
1. **ECLIPSE cross-check caveat (~2× pessimism risk):** In **ECLIPSE (`2026/2312` §9)**, measured Level I (`p324`) x86 costs are `RandPK = 11.35 Mc` (**~0.5×** ECLIPSE's verify), `RandSK = 168.8 Mc` (**3.26 keygens**), and `VerKey ≈ 40 Mc`. Our op-count estimate above is **~1/6×** our verify — meaning our Pi 4 estimate (~75.8 ms at `p500`) may be **~2× optimistic** (real Pi 4 `p500` 2-hop cost could land near **~120–150 ms**). **Deliverable 4 on actual Pi 4 hardware decides.**
2. **Missing 1-D chain & Stage 3 dependency:** `prism-isogeny` currently implements only 2-D `DualChain` / `chain`, not a 1-D Montgomery 4-isogeny chain; and `rerandomize_secret` requires Stage 3 ideal-to-isogeny translation (`IdealToIsogeny`). Deliverable 3's secret side therefore uses SageMath or the C oracle until Stage 3 lands.

### 6.2 Post-Quantum Key-Blinding Baseline Comparison (SoK `2023/1524` Table 1)

*Correction of brief phrasing:* **ML-DSA as standardised** has no key blinding, rather than "no lattice scheme has one" — Eaton, Stebila, and Stracovsky (`ePrint 2021/963`) construct a blinded Dilithium variant (and Pu et al., CCS 2023 study PQ stealth signatures; Alkeilani Alkadri et al., CCS 2020, Hu `2023/062`, and Das et al., AsiaCCS 2024 study PQ deterministic wallets). Below is the direct size and security comparison from **SoK `2023/1524` Table 1**:

| Scheme | Assumption | SoK Unforgeability | SoK Unlinkability | Public Key (`pk`) | Signature (`σ`) | Claim Total (`pk + σ`) | Notes |
| :--- | :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| **ESS (Dilithium)** (`2021/963`) | MLWE | `1-UNF` | `(1, 0, 3)-UNL` | 7.70 kB | 5.70 kB | **13.40 kB** | Non-standardised blinded lattice variant |
| **ESS (LegRoast)** (`2021/963`) | PRF | `1-UNF` | `(1, 0, 3)-UNL` | 0.50 kB | 7.94 kB | **8.44 kB** | Symmetric / MPC-in-the-head |
| **ESS (Picnic)** (`2021/963`) | MPC-in-the-head | `1-UNF` | `(1, 0, 3)-UNL` | 0.03 kB (32 B) | ~75.00 kB (est.) | **~75.03 kB** | Very large signatures |
| **ESS (CSI-FiSh)** (`2021/963`) | CSIDH | `1-UNF` | `(1, 0, 3)-UNL` | 0.03 kB (32 B) | 1.80–2.10 kB | **1.83–2.13 kB** | Subexponential quantum attack (Kuperberg) |
| **`shekyl-prism` (`p500` ★)** | PRISM Problem 4 | Strong `1-UNF` (open ext.) | `(0, 0, 3)-UNL` (stat. isog.) | **0.13 kB (128 B)** | **0.70 kB (704 B)** | **0.83 kB (832 B)** | **16× smaller** than blinded Dilithium; +128 B address growth |

```mermaid
xychart-beta
  title "Post-Quantum Rerandomizable-Key Claim Size Comparison (pk + sig, KB)"
  x-axis ["PRISM p500", "CSI-FiSh (2021/963)", "LegRoast (2021/963)", "Dilithium (2021/963)"]
  y-axis "Total Claim Payload (KB)" 0 --> 15
  bar [0.83, 2.13, 8.44, 13.40]
```
*(Picnic `~75.03 kB` omitted from chart scale to keep the 0–15 kB band readable.)*

### 6.3 Scope Boundaries & Stretch Privacy Question (§5)

- **Not solved:** Sender-to-claim privacy (sender knows `pk'` and recognizes the claim, matching `FCMP_SPEND_LINKABILITY.md §13`); multisig / threshold isogeny signing; v3 genesis or replacing ML-DSA / SLH-DSA.
- **Stretch privacy question:** Recipient second rerandomization $\psi_{\text{rec}}: E' \to E''$ + ZK proof of relation. **SPIDER (`ePrint 2026/2701`)** gives a 2-special-sound sigma protocol for knowledge of a prime-degree isogeny from a *public* curve $E'$, requiring 128–192 parallel rounds (tens of KB, seconds to verify) and *not* hiding $E'$ inside an anonymity set. Hiding $E'$ remains open research (PQ-SNARK over isogeny verification or isogeny accumulator).

---

## 7. By-Products Noted for `shekyl-prism` (Outside Rerandomizable Keys)

Reading the 37-page revision of **ECLIPSE (`ePrint 2026/2312`)** surfaced two items that bear directly on `shekyl-prism`'s main verifier and ledger (recorded here so they are not lost):
1. **ECLIPSE Lemma 1 Step 2 (p. 7–8):** Argues `ACCEPTANCE_ARGUMENT.md`'s premise **A1** (level-2 theta null-point soundness) by invoking `[DMPR24, Section 2.1]` and `[Dar24, Theorem 12]` — note that ECLIPSE uses the theta-group automorphism result as stated without reproving it.
2. **ECLIPSE Miller–Rabin worst-case bound (§5, p. 12–13):** Under deterministic consensus verification (bases derived from `pk` and digest), a salt-grinding forger knows the bases before choosing $d$, so only the worst-case $4^{-t}$ per verification survives, requiring **$\approx \lambda$ Miller–Rabin rounds** rather than the random-base Damgård–Landrock–Pomerance count ($t = 9/19/28$). This bears directly on ledger **D7** and **O1** (adversarial adequacy of deterministic Baillie–PSW). Additionally, `SECURITY_REVIEW.md` item 7 and ledger **C12**, **O9**, **O13** still reflect the earlier revision of `2026/2312` and should be refreshed in a separate housekeeping PR.

---

## 8. Literature Survey (Honest Read-Status Audit)

| # | Work / Spec / Codebase | Authors & Year | Relevance to This Design | Read Status |
| :--- | :--- | :--- | :--- | :--- |
| 1 | *ECLIPSE: Strongly Unforgeable Isogeny Signatures from the Prime-Degree Variant of PRISM* (`ePrint 2026/2312`, 37-page rev) | Dustin Ray, Anchorage Digital (Nov 2026) | Primary prior art: Lemma 1, Theorem 3 (SUF-CMA under Problem 4), Lemmas 4–5, sampler uniformity $2/(d+1)$, §9 `RandPK`/`RandSK`/`VerKey`, Level I benchmarks, MR worst-case bound. | **Read in full** (37p PDF) |
| 2 | `Dustin-Ray/eclipse-rs` (public GitHub repo) | Dustin Ray (2026) | Public Rust implementation of ECLIPSE including `eclipse-verify/src/rk.rs`, `hd.rs`, and `eclipse-rs/src/rk.rs`. | **Read in full** (`rk.rs`, `hd.rs`, `README.md`) |
| 3 | *SoK: Signatures With Randomizable Keys* (`ePrint 2023/1524`, 25p, FC'24) | Celi, Griffy, Hanzlik, Perez-Kempner, Slamanig (2023/2024) | Formal SWRK taxonomy: Defs. 9, 13, 15 (`1-UNF`), 16 (`(0,0,3)-UNL`), 17 (UNE), §5.4 stealth addresses, Table 1 (`2021/963` PQ baselines). | **Read in full** (25p PDF) |
| 4 | *Isogeny-based Signatures with Randomizable Keys* (`ePrint 2026/1169`) & `giacomoborin/isogeny_swrk` | Basso, Borin, Corte-Real Santos, Dartois, Invernizzi, Maino, Pedersen, Seck (June 2026) | Defines PRISM-RK, SQIsign-RK, DeuringVUF-RK; Theorem 1 / Prop. 6 mixing bound; `Adapt` (`update_sign.py`). | **Sage code (`isogeny_swrk`) & ePrint abstract read in full** (PDF not bundled; ePrint 403) |
| 5 | *Tor Rendezvous Specification v3 — Appendix A [KEYBLIND]* | Tor Project (`rend-spec-v3`) | Classical Ed25519 key-blinding model ($A'=hA$, $a'=ha\bmod\ell$). | **Read in full** |
| 6 | *PRISM: Simple And Compact Identification and Signatures* (`2025/135`) & *PRISM with a pinch of salt* (`2026/443`) | Basso et al. (2025, 2026) | Base PRISM framework, §5 prime-degree variant, Problems 4 & 5, §6 salted PRISM. | **Read in full** (bundled PDFs) |
| 7 | *Attacks on PRISM-id via Torsion over Small Extension Fields* (`2025/1602`) | Nakagawa, Onuki (2025) | Small-extension $q$-torsion attack on PRISM-id; PRISM-sig unaffected; known $\psi$ gives zero leverage. | **Read in full** (bundled PDF) |
| 8 | *Fault Injection Attacks on Torsion Masking* (`2026/1944`) | Gilchrist, Lai, Meyer (2026) | 1–2 first-order faults on masking matrix $M$ break PRISM; amplified under known $\psi$. | **Read in full** (bundled PDF) |
| 9 | *Power Analysis on SQIsign via Ideal Reconstruction from Quaternion Leakages* (`2026/2508`) | Kim, Jeon, Lee, Lee, Kim, Lee (2026) | Quaternion side-channel ideal reconstruction; reinforces G7/G4 hardening. | **Read in full** (bundled PDF) |
| 10 | *Supersingular Isogeny Problem in $p^{1/3+o(1)}$* (`2026/1486`) & *Complexity Analysis* (`2026/1821`) | Wesolowski (2026); Mamah (2026) | $p^{1/3+o(1)}$ EndRing & quantum claw-finding (Tani vs Jaques–Schanck). | **Read in full** (bundled PDFs) |
| 11 | *SPRITZ* (`2026/945`), *SPIDER* (`2026/2701`), & *Solving Isogenies Using Orientations* (`CiC 2026`) | Kim et al. (2026); Fouotsa & Tchoffo Saah (2026); Corte-Real Santos et al. (2026) | Constructive threshold PRISM, sigma-protocol PoK / IBS (stretch privacy), and orientation solvers. | **Read in full** (bundled PDFs) |
| 12 | *Efficient Unlinkable Sanitizable Signatures from Signatures with Re-Randomizable Keys* (PKC 2016, `2015/395`) | Fleischhacker et al. (2016) | Original rerandomizable-key signature model (superseded here by SoK `2023/1524` Defs. 13/15/16). | **Abstract & metadata only** (covered via SoK `2023/1524`) |
| 13 | *An analysis of a weakened version of PRISM* (CIC 2026, `2026/906`) | Cottaar, Galbraith, Maino, Trimoska (2026) | Primality-test strength in PRISM (cited and re-run in ECLIPSE §5). | **Abstract & metadata only** (model detailed via ECLIPSE §5) |
| 14 | *Post-Quantum Key Blinding* (`2021/963`), *CSI-FiSh* (`2019/498`), *CSI-Otter* (`2023/1239`), PQ stealth/wallets (Pu et al. CCS'23; Alkadri et al. CCS'20; Hu `2023/062`; Das et al. AsiaCCS'24), Gilchrist SQIsign adaptor | Eaton et al. (2021); Beullens et al. (2019); Katsumata et al. (2023); et al. | PQ key-blinding size/security baselines (Table 1 of SoK `2023/1524`) and stealth/wallet literature. | **Abstract / SoK Table 1 / snippet only** |

---

## 9. Readiness Gate for Deliverable 3 (Feasibility Model)

All 5 Round 0 rulings are ratified. Deliverable 3 (research-feature Sage/Rust feasibility model) may proceed once Rick gives the go-ahead, with these exact acceptance criteria pinned:
1. **Round-trip:** `keygen(seed)`, `check_public`, `rerandomize_public` (2 full non-backtracking hops, $k=2e$, canonical least Montgomery model **O28**, affine-normalized basis **O21**), `rerandomize_secret` (via Sage / C oracle pending Stage 3), `sign`, and `verify` round-trip at all supported sets.
2. **Sender failure:** A sender holding $\mathsf{pk}$, `tweak`, and $\psi$ fails to forge under $\mathsf{pk}'$.
3. **Ruling 5 positive control:** Adapt a valid signature $\sigma$ on $E_B$ across $\psi$ to $E'$, verify it **passes** the isogeny relation under $E'$ with the old digest $s$, and confirm it is **refused solely by the challenge hash check** on `A_bytes`.
4. **Deliverable 4 handoff:** Benchmark 2-hop (and 1-hop fallback timing) on Raspberry Pi 4 (8 GB, 1.8 GHz) and x86_64 across all five sets to resolve the ECLIPSE ~2× calibration caveat and feed real numbers into `shekyl-core`'s CA-8 wallet-lane cadence round.