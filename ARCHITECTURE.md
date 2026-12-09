# ARCHITECTURE.md — Minimalist Store-of-Value Stack (Testnet v0 Draft)

- **Status:** Non-Binding Testnet v0 Working Baseline (for Adversarial Review; does **not** formally ratify `RFC-001`–`RFC-004` until each RFC completes review)
- **Governance Anchor:** [`CONSTITUTION.md`](./CONSTITUTION.md) (0% premine, hard supply cap fixed at genesis — 21M schedule modeled in [`lean/monetary-invariants`](./lean/monetary-invariants), hash-only PQ, Lean 4 formal verification, permanent post-mainnet L1 ossification)
- **Purpose:** Lock a minimal, attack-hardened working baseline for **Testnet v0 (`crates/node`)** and surface the remaining open PoW / hardware-security trade-offs for review before writing node consensus code.

---

## 1. Macro Threat Model (2026–2050)

This protocol is explicitly engineered against four structural forces:

1. **US AI CAPEX Surplus (HBM / GPU / TPU Clusters):** Hyperscalers operate vast fleets of HBM GPUs and matrix-multiply accelerators (NVIDIA Blackwell/Rubin, Google TPUs, AWS Trainium) with periodic off-peak troughs. Any PoW that relies on HBM bandwidth or matrix math without anti-reorg finality can be 51%-attacked at **zero sunk capital loss** (attackers return to serving inference afterward).
2. **Chinese Domestic AI Clusters & Geopolitical Partitions:**
   - China's domestic AI buildout (Huawei Ascend 910B/910C, Cambricon MLU, Hygon DCU) creates the same zero-CAPEX 51% risk if PoW targets AI matrix/HBM chips.
   - Bitcoin's `SHA-256d` faces >800 EH/s of legacy ASIC overhang.
   - Regional power grids or submarine cables can partition 40–60% of global hashrate overnight; Bitcoin's 2,016-block retarget freezes for weeks under sudden partitions.
3. **Starlink & Orbital Compute Constraints:**
   - LEO satellite relays and future orbital solar compute clusters introduce 50–300 ms propagation latency, strict downlink bandwidth caps, and radiative-cooling power constraints.
   - Sub-second block times or BlockDAGs centralize around terrestrial fiber datacenters; longer block intervals (`T ≥ 120s`), tiny `O(1)`-verifiable headers, and witness-separated compact-block relay equalize terrestrial and orbital participation.
4. **AI-Accelerated Breakthroughs in Math & Cryptography:**
   - Beyond Shor's algorithm (quantum), AI-assisted cryptanalysis accelerates attacks on *structured* mathematical assumptions (elliptic curves, lattices such as `ML-DSA`/Falcon, and exotic algebraic ZK/STARK primitives) as well as edge-case implementation bugs.
   - **Defense:** Hash-only L1 cryptography (`SLH-DSA`, NIST FIPS 205) + machine-checked Lean 4 proofs (`0 sorry`, standard axioms `{propext, Classical.choice, Quot.sound}`).

---

## 2. Production & Red-Team Lessons Incorporated

### Real-World 2025–2026 Lessons & Design Rationale
- **No Custom STARK VM in Genesis (Neptune Cash lesson):** Shipping a complex custom L1 STARK VM (Triton VM) at genesis carries high soundness and implementation risk: Neptune Cash experienced a July 2025 inflation bug requiring a chain restart from a UTXO snapshot at block 21,310 ([`neptune.cash/articles/inflation-bug-discovered`](https://neptune.cash/articles/inflation-bug-discovered)), followed by a January 2026 Triton VM vulnerability reported by OtterSec that required a hard fork at block 55,000 (a subsequent report found no inflation). STARK signature aggregation therefore remains strictly a post-testnet research track, **not** a genesis dependency.
- **Minimal Assumption Set — Hash-Only Over Lattices:** Newer PQ PoW chains such as Quantus (mainnet Sept 2026) selected lattice signatures (`ML-DSA-87`). While no practical break of `ML-DSA-87` has occurred, hash-only NIST FIPS 205 `SLH-DSA` strictly minimizes mathematical assumptions (relying only on hash preimage/second-preimage resistance), making it the most conservative choice for an ossified multi-decade Store of Value.

### Executable Red-Team Lessons Already Harvested (PRs #38–#50)
Before writing `crates/node`, Testnet v0 incorporates five concrete findings from external contributors (with design baseline informed by Draft RFCs `#38`/`#39` by `@Seraphimchyk` and `#35`/`#48` by `@khanglvm` and `@moxingddyp`):
1. **Merkle domain separation & depth-checked proofs (`crates/core-types/src/merkle.rs`, `@lihaoxi` in PR #46):** Because `merkle.rs` mirrors the spec-locked `MerkleSpec.lean` (`Fn(u64, u64) -> u64`), fixing this properly requires a new `spec-lock-approved` Lean spec adding `0x00` leaf / `0x01` internal-node domain separation **plus** proof-length validation against a committed leaf count (preserving valid single-leaf trees while blocking both internal-node forgery and CVE-2012-2459 duplicate-leaf attacks). *(Note: PR #46 targets code already merged on `main` and is eligible for `T4` `LEDGER.json` credit upon merge/resolution.)*
2. **Release-mode consensus bounds (`crates/core-types/src/mersenne31.rs`, `@lihaoxi` in PR #46):** Never rely on `debug_assert!` for consensus invariants (7 `debug_assert!` sites currently exist in `mersenne31.rs` on `main`); enforce checked bounds in both debug and `--release` builds.
3. **Nonce-first header layout & canonical `n_bits` (`@moxingddyp` in PR #43):** Place the 32-byte `nonce` at **bytes `0..32`** of the 144-byte header (not bytes `112..144`) so SHA3's 136-byte first rate block always absorbs the nonce—eliminating the 33.3% Keccak midstate shortcut—and enforce 1-to-1 canonical compact target encoding `compress(expand(n_bits)) == n_bits`.
4. **256-bit `ASERT-2d` DAA arithmetic (`@moxingddyp` in PR #41):** Use full 256-bit target arithmetic with safe signed drift handling so `u128` overflow cannot invert monotonicity or cause an instamine consensus split.
5. **Minimal spend templates (`@khanglvm` in PR #50):** Ship Testnet v0 with **single-sig P2PKH (`SLH-DSA-SHA2-128s`) only**—no complex HTLCs or multisig scripts until formally specified and audited.

---

## 3. Minimalist Store-of-Value Stack (Testnet v0 Working Baseline)

| Layer | Testnet v0 Working Baseline | Rationale |
| --- | --- | --- |
| **Consensus Topology** | Linear Nakamoto Heaviest-Work (`T = 120s`, `B_max = 2 MiB`) | Neutralizes Starlink/orbital latency *(estimated `< 1.5%` stale rate, pending executable network benchmark)*; avoids BlockDAG `k`-cluster complexity and redundant ~8 KB witness bloat. |
| **Difficulty Adjustment** | 256-bit Integer Fixed-Point `ASERT-2d` (`H = 172,800s`) + `MTP-11` | Path-independent, zero floating-point, smooth recovery from geopolitical power/cable partitions. |
| **Proof of Work** | **Choice #1 (Recommended Baseline):** Dedicated-ASIC Hash PoW (`SHA3-256d` or dual-hash `SHA3-256(BLAKE3(H))`) | `~4.7 µs` / `200 B` sponge RAM verification measured in PR #39 (`crates/pow-bench`); leaves AI Tensor Cores & HBM idle; forces sunk silicon CAPEX. *(See Section 4 for open Choice #1 vs. Choice #2 decision.)* |
| **Block Header (`144 B`)** | `nonce[0..32]` \| `prev_hash[32..64]` \| `tx_merkle_root[64..96]` \| `witness_commitment_root[96..128]` \| `timestamp_u64[128..136]` \| `n_bits_u32[136..140]` \| `version_u32[140..144]` | Nonce-first eliminates Keccak midstate shortcuts; `witness_commitment_root` enables compact-block relay over satellite links; `u64` timestamp avoids Year-2106 rollover. |
| **Signatures & Replay Protection** | NIST FIPS 205 `SLH-DSA-SHA2-128s` (`32 B` PK, `7,856 B` sig) via RustCrypto `slh-dsa` *(unaudited; pinned + cross-checked against NIST ACVP KATs)* or an ACVP-verified clean-room crate; **sighash bound to `genesis_hash` (network magic)** | Stateless, hash-only, zero elliptic curves, zero lattices, zero trusted setup; binding sighash to `genesis_hash` prevents Testnet v0 spends from replaying on Mainnet. |
| **State & Scripts** | Plain UTXO model, single-sig P2PKH only | Minimal attack surface; prevents custom-VM soundness flaws and PR #50-style HTLC fee-siphoning bugs. |
| **Formal Verification** | Lean 4 (`0 sorry`, standard axioms) for emission/21M cap, domain-separated Merkle binding, canonical serialization, 256-bit DAA bounds, and chain-level supply soundness | Machine-checked monetary invariants enforced in CI (`G2`, currently hardcoded to `CoreLemmas`, `monetary-invariants`, `mersenne31`, and `open-challenges`; auto-discovery across all `lean/` packages is a planned follow-up). |

---

## 4. Open Architectural Decision: Which Hardware Should Mine?

Before ratifying `RFC-002` for Mainnet, we explicitly compare the two viable hardware-security postures (and document why "free" AI-training PoW is rejected). Note that per `CONSTITUTION.md` §2.2, hardware efficiency ratios below are **architectural estimates pending executable benchmarks**, not proven bounds.

### Hardware Posture Matrix

| Hardware Class | Choice #1: Pure ASIC-Aligned Hash PoW *(Recommended Baseline)* | Choice #2: Hybrid AI-GPU PoW (`HBM + bit-exact INT8 GEMM`) + Bonded Finality |
| --- | --- | --- |
| **Consumer CPUs / GPUs** | Mines Testnet & Year-0 fair launch; displaced by ASICs at scale. | Mines alongside datacenter GPUs; still outscaled by clusters. |
| **US AI Hyperscalers (NVIDIA Blackwell/Rubin, TPU)** | **Disadvantaged** *(estimate: Tensor Cores & HBM largely idle on bitwise Keccak)*. Zero-CAPEX 51% attack infeasible once dedicated ASICs mature. | **Can mine** idle off-peak troughs; 1-hour rental reorgs blocked **only** by bonded PoS finality / slashing. |
| **Chinese AI Clusters (Huawei Ascend, Cambricon MLU, Hygon DCU)** | **Disadvantaged** *(estimate: Ascend/Cambricon matrix units idle; Hygon DCU significantly behind dedicated ASICs in perf/watt)*. | **Can mine** alongside Western GPUs (global counterweight), protected by bonded finality / slashing. |
| **Dedicated Single-Purpose Hash ASICs** | **Optimal.** Sunk silicon CAPEX aligns incentives; simple non-EUV logic can be fabbed globally (TSMC, Samsung, SMIC, Intel); ideal for stranded hydro/nuclear/orbital solar. | No advantage over GPUs (still requires expensive HBM stacks). |
| **Light-Client / Starlink Verify** | **`~4.7 µs`, `200 B` RAM** (measured in PR #39). | **Estimate: `~2–10 ms`, `16–64 MB` light cache** + finality signature checks (pending benchmark). |
| **Constitutional Alignment & Audit Surface** | **Fully aligned with `CONSTITUTION.md`** (pure PoW, minimal Bitcoin-simple consensus, permanent ossification). | **Requires a `CONSTITUTION.md` amendment** (§2.2 specifies PoW against Sybil/governance capture; §1.3 forbids on-chain governance). Adds validator set, slashing, weak subjectivity, and memory-hard PoW spec. |

### Explicitly Rejected Approaches
- **Pure GPU / HBM PoW without Bonded Finality:** Historically 51%-attacked on small/mid-cap chains (ETC, BTG, VTC) via 1-hour cloud GPU rentals at zero sunk CAPEX.
- **"Free" Piggybacked AI Training / Inference PoW:** Violates the No-Free-Lunch consensus law (if honest block stamping is free, forging a competing 51% fork is also free), fails bit-exact determinism across GPU floating-point units, cannot be verified in `O(1)` by Starlink/edge nodes, or requires centralized NVIDIA TEE trust.

---

## 5. Specific Questions for Reviewer Critique

Before we open the `crates/node` Testnet v0 implementation PR, we invite adversarial review on four concrete questions:

1. **Cold-Start PoW Choice (`SHA3-256d` vs. `SHA3-256(BLAKE3(H))`):** Does `SHA3-256d` already face meaningful existing Keccak/SHA-3 FPGA or ASIC overhang, making a clean dual-hash (`SHA3-256(BLAKE3(H))`) strictly safer for cold-start security at negligible verification cost?
2. **Starlink / PQ Throughput Envelope:** With `7,856 B` `SLH-DSA-SHA2-128s` signatures, `B_max = 2 MiB` at `T = 120s` yields ~250 1-in/1-out transactions or **~2.0 tx/s** for typical 1-in/2-out change payments. Is `T = 120s` / `B_max = 2 MiB` the right conservative Store-of-Value envelope, or should `T` be `180s–300s`?
3. **Choice #1 vs. Choice #2:** Given that Choice #2 (Hybrid GPU + Bonded Finality) would require amending `CONSTITUTION.md` §1.3/§2.2 and introduces weak subjectivity, is there any compelling reason to keep it open—or should we formally close it out in favor of Choice #1?
4. **Minimum Lean 4 Proof Bar:** Which theorems must be machine-checked before **Testnet v0** (e.g., domain-separated `merkle.rs` + checked `mersenne31.rs`, canonical header/tx round-trip, 256-bit `ASERT-2d` bounds) vs. before **Mainnet** (full chain-level UTXO 21M supply-cap soundness)?
