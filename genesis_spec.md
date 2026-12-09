# Frozen Genesis Specification: Autonomous-Built, Post-Quantum Reserve L1

**Project Working Identity:** Mersenne (`$MRSN`) / Bus Prelaunch  
**Status:** Frozen Blueprint (v1.1 — 2027+ Hardened Edition)  
**Target Core Language:** Rust (permissive dependencies only)  
**Target Formal Verification:** Lean 4 (isolated Lake packages, strict standard axioms, zero `sorry` / `sorryAx`)

---

## 1. Non-Negotiable Design Invariants

1. **Zero Premine & Hard Supply Cap:** No genesis allocation to founders, insiders, or foundations. Monetary supply follows a deterministic, immutable emission curve capped at genesis.
2. **Zero L1 Smart Contracts & Zero L1 Governance:** The Layer-1 base layer executes only shielded UTXO transfers, 10-second Epoch zk-STARK proof verification, and native L2 state-channel settlement/dispute anchors. No admin keys, upgrades, or on-chain governance on L1.
3. **Quantum-Native & Hash-Only Foundations:** Zero elliptic curves or discrete-log/lattice assumptions vulnerable to Shor's algorithm. Signatures, accumulators, and STARKs rely on cryptographic hashes and small-field arithmetic.
4. **Default Shielded Privacy:** UTXOs are shielded by default via client-side STARKs and stateless accumulators, with optional cryptographic viewing keys for selective auditability.
5. **Tensor-Format-Agnostic Compute Security:** Proof-of-Work is bound to HBM/DRAM memory bandwidth (32 GB+ working-set footprint to price out low-SRAM ASICs) and hashing throughput—explicitly independent of AI tensor number formats (INT8, FP8, FP4) so hardware generations never force consensus forks.
6. **Sub-50ms Local Verification:** Commodity nodes verify each 10-second Epoch STARK proof and state transition locally in under 50ms.

---

## 2. Pipelined Architecture & Borrowed Systems Primitives

### 2.1 Consensus & Block Propagation
* **BlockDAG Ordering (~1–2 BPS):** Miners produce lightweight UTXO-commitment blocks on a GHOSTDAG-style BlockDAG at ~1–2 blocks per second to establish fast transaction ordering without linear-chain fork waste.
* **Erasure-Coded UDP Propagation (RaptorCast Pattern):** Blocks are split into erasure-coded chunks authenticated via Merkle commitments and propagated over UDP so nodes reconstruct blocks despite packet loss, jitter, or orbital/space relay links.

### 2.2 Epoch-Batched STARK Finality (10-Second Epochs)
* **Delayed Epoch Commitments:** Blocks are grouped into deterministic **10-second epochs**. BlockDAG headers in Epoch $E$ commit to the verified STARK proof and UTXO accumulator root of Epoch $E-1$.
* **Small-Field Recursive STARKs (`Plonky3`):** Client devices generate proofs for spending/shielding UTXOs; provers aggregate epoch transitions into a single recursive STARK over a 31-bit prime field (Mersenne31) designed for **<50ms** local verification.

### 2.3 Reserved L2 Dispute Lane & Agent Commerce Rails
* **Dedicated L1 Dispute Lane:** A fixed **20% of L1 block capacity** in every epoch is reserved strictly for L2 state-channel opening, settlement, and challenge/dispute proofs so high-volume transfer traffic cannot censor channel exits.
* **x402 & MPP Compatibility:** Commercial L2 agent-settlement hubs built atop L1 support both **x402** and **MPP (Machine Payments Protocol)** payment rails and validity-window batching for high-frequency machine-to-machine settlement.

---

## 3. Core Rust Module Interfaces

Builder Agents implement against these frozen trait contracts in Rust:

```rust
pub type Hash32 = [u8; 32];
pub type EpochId = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    VerificationTimeout,
    InvalidStarkProof,
    InvalidAccumulatorWitness,
    DisputeLaneOverflow,
    LicenseViolation,
}

/// Stateless UTXO accumulator (shielded by default; selective viewing keys supported).
pub trait ShieldedAccumulator {
    type Witness;
    type NoteCommitment;
    type Nullifier;

    fn root(&self) -> Hash32;
    fn verify_membership(&self, note: &Self::NoteCommitment, witness: &Self::Witness) -> bool;
    fn apply_epoch_delta(
        &mut self,
        nullifiers: &[Self::Nullifier],
        new_notes: &[Self::NoteCommitment],
        epoch_proof: &[u8],
    ) -> Result<Hash32, SpecError>;
}

/// Verifies a 10-second epoch STARK proof within the strict 50ms local latency budget.
pub trait EpochStarkVerifier {
    fn verify_epoch_proof(
        &self,
        epoch: EpochId,
        prev_state_root: Hash32,
        next_state_root: Hash32,
        dispute_lane_root: Hash32,
        proof_bytes: &[u8],
        max_verify_ms: u64,
    ) -> Result<(), SpecError>;
}

/// Memory-bandwidth-bound PoW interface (32 GB+ working set; tensor-format-agnostic).
pub trait MemoryBoundPow {
    fn verify_header_pow(&self, header_bytes: &[u8], nonce: u64, target: Hash32) -> bool;
}

/// Erasure-coded UDP chunk propagation interface (clean-room RaptorCast pattern).
pub trait ErasureGossip {
    fn encode_chunks(&self, payload: &[u8], parity_ratio_bps: u16) -> Vec<Vec<u8>>;
    fn reconstruct_payload(&self, chunks: &[(usize, Vec<u8>)]) -> Result<Vec<u8>, SpecError>;
}
```

---

## 4. Formal Verification & Lean 4 Hardening Rules

1. **Read-Only Theorem Signatures (`Spec` Lock):** All `structure`, `def`, and `theorem` headers live in read-only specification files (`*Spec.lean`) hash-locked in CI. Builder Agents may only supply proof terms/tactics in `*Proofs.lean`—never alter or weaken a theorem statement.
2. **Standard Axioms Only (`lake exe axioms`):** Every verified theorem must transitively depend **only** on Lean's three standard axioms (`propext`, `Classical.choice`, `Quot.sound`)—with **zero** `sorry` / `sorryAx`, **zero** custom `axiom` declarations, and no `unsafe` escapes.
3. **Modular Per-Crate Lake Packages:** Formalizations are partitioned into isolated Lake packages mapped 1-to-1 to Rust crates (`utxo-accumulator-spec`, `plonky3-verifier-spec`, `dispute-lane-spec`) with a `formalization.yaml` index for sparse-checkout.
4. **Reusable Lemma Library (`CoreLemmas/`):** Shared helper lemmas live in `CoreLemmas/` to prevent ground-up proof sprawl.

### Core Lean 4 Invariants

* `conservation_of_value_per_epoch`
* `no_double_spend_via_nullifier`
* `dispute_lane_capacity_bound`
* `epoch_verifier_soundness_bound`

---

## 5. License Hygiene & Clean-Room Mandate

* **Allowed Dependencies Only:** Only permissive licenses (`MIT`, `Apache-2.0`, `ISC`, `BSD-2-Clause`, `BSD-3-Clause`, `Zlib`, `Unicode-3.0`) are permitted in the workspace (enforced by root `deny.toml`).
* **Clean-Room Re-Implementation:** Behavioral patterns borrowed from copyleft or non-Rust codebases (e.g., Monad RaptorCast, Pearl `zk-pow`, Ergo `Autolykos v2`) must be re-implemented clean-room in Rust from behavioral specs.

---

## 6. Deterministic Acceptance Test Matrix (CI/CD & Bounty Gate)

| Gate ID | Check | Pass Criteria |
| --- | --- | --- |
| **G0 — License Audit** | `cargo deny check licenses` against frozen `deny.toml` | Exit code `0`; zero disallowed or unattributed licenses. |
| **G1 — Spec Integrity** | SHA-256 check on frozen `*Spec.lean` headers and Rust trait signatures | Zero unauthorized edits to frozen interfaces or theorem statements. |
| **G2 — Lean 4 Kernel & Axioms** | `lake build` + `lake exe axioms` + `lake exe runLinter` | Compiles cleanly with zero `sorry`; transitive axioms strictly `{propext, Classical.choice, Quot.sound}`. |
| **G3 — Rust Unit & Property Tests** | `cargo test --workspace` + deterministic property/fuzz harness | 100% pass rate; zero panics, overflows, or invariant violations. |
| **G4 — 50ms Verification SLA** | P99 benchmark of `verify_epoch_proof` on reference commodity hardware | Median and P99 local verification time strictly `< 50ms`. |
| **G5 — Red-Team Challenge Window** | 48-hour adversarial fuzzer/exploit window (or 30-day testnet gate for Genesis Jackpot) | Zero reproducible crashes, supply inflation exploits, or consensus halts. |
