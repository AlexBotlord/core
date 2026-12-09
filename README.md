# Post-Quantum Reserve

[![CI Verification Gates](https://github.com/post-quantum-reserve/core/actions/workflows/ci-gates.yml/badge.svg)](https://github.com/post-quantum-reserve/core/actions/workflows/ci-gates.yml)
[![Lean 4](https://img.shields.io/badge/Lean_4-v4.14.0_(0_sorry)-5319E7.svg)](./lean/formalization.yaml)
[![License](https://img.shields.io/badge/License-MIT_OR_Apache--2.0-0E8A16.svg)](./deny.toml)
[![Open in GitHub Codespaces](https://img.shields.io/badge/Codespaces-Rust_%2B_Lean_4_Ready-1D76DB?logo=github)](https://codespaces.new/post-quantum-reserve/core)

> **A clean-slate, post-quantum, AI-safe, censorship-resistant decentralized Store of Value — formally verified in Lean 4 and built in clean-room Rust.**

---

## Why This Exists

1. **Quantum-Native From Block 0:** Legacy Store-of-Value chains rely on elliptic-curve signatures vulnerable to Shor's algorithm, facing a multi-decade governance stalemate over exposed keys and 50× larger post-quantum signatures.
2. **Formally Verified in Lean 4 From Day 1:** In an era where AI-generated code outruns human review, monetary invariants cannot rely on audits alone. Every core monetary and field-arithmetic theorem here is machine-checked in Lean 4 (`0 sorry`, strictly standard axioms `{propext, Classical.choice, Quot.sound}`) and locked byte-for-byte against our Rust implementation in CI.
3. **Immaculate Ethics & Empirical Architecture:** **0% founder/VC premine**, hard supply cap, permissive licenses only ([`deny.toml`](./deny.toml)), and permanent post-mainnet L1 ossification. Rather than prematurely locking in protocol design, we freeze only our values ([`CONSTITUTION.md`](./CONSTITUTION.md)) and discover the best architecture through formal proofs, runnable benchmarks, and open RFCs ([`rfcs/`](./rfcs/README.md)).

---

## Already Verified on `main` (Live Lean 4 ↔ Rust Core)

Every pull request runs 5 automated CI gates ([`.github/workflows/ci-gates.yml`](./.github/workflows/ci-gates.yml)): `G0` (`cargo-deny` license audit), `G1` (Spec-Lock integrity), `G2` (Lean 4 build, standard-axiom audit & byte-for-byte Lean → Rust vector diffs), and `G3` (`cargo test --workspace --locked`).

| Verified Package / Crate | What Is Verified on `main` (`0 sorry`, Standard Axioms Only) | Rust / Benchmark Correspondence |
| --- | --- | --- |
| [`lean/monetary-invariants`](./lean/monetary-invariants) | **9 theorems:** exact Bitcoin-style floor-halving convergence (`≤ 21,000,000 × 10^8` for all `h : Nat` to ∞), Merkle completeness & collision-resistant binding, value conservation, supply-cap bound, no-double-spend | [`crates/core-types`](./crates/core-types/src/lib.rs) verified against [`vectors/verified_vectors.json`](./vectors/verified_vectors.json) (CI `diff -u` enforced) |
| [`lean/mersenne31`](./lean/mersenne31) | **8 theorem suites:** Mersenne31 (`p = 2^31 - 1`) 62-bit division-free bit-shift reduction (`fastReduce x = x % P` for all `x < 2^62`), closure, commutativity, associativity, distributivity, identity & inverse | [`crates/core-types/src/mersenne31.rs`](./crates/core-types/src/mersenne31.rs) verified against [`vectors/mersenne31_vectors.json`](./vectors/mersenne31_vectors.json) (CI `diff -u` enforced) |
| [`crates/pq-bench`](./crates/pq-bench/README.md) | Zero-dependency clean-room FIPS 180-4 SHA-256 (NIST CAVP KATs) + RFC 8391 WOTS+ (`w=16`, `w=256`), XMSS (`h=10`), and a reduced-height non-standard toy hypertree (not NIST FIPS 205 `SLH-DSA-128s`) | `cargo run --release -p pq-bench` outputs reproducible latency, size & `PeakAlloc` heap metrics |
| [`lean/open-challenges`](./lean/open-challenges/README.md) | **Wave 1 Complete (4/4 solved):** `difficulty_clamp_bounds`, `cumulative_block_supply_mono`, `valid_batch_conservation_append`, `extract_proof_length_eq_path` | Verified under `leanprover/lean4:v4.14.0` |

> **Verified Public Payout Ledger ([`LEDGER.json`](./LEDGER.json)):** **\$115.00 Base USDC** settled on-chain across 2 verified BaseScan transactions (`285 credit_points` recorded across 3 independent external contributors; `\$75.00` pending address confirmation for PR #19).

---

## Contributing & Spare AI Subscription Quota

Have unused weekly or monthly quota on **Claude Code, Codex, Gemini, OpenCode, Leanstral, or Antigravity**—or want to tackle deeper cryptography and Lean 4 formal verification?

- **Zero Upfront Deposit or KYC** — fork, pick an open issue, pass CI, open a PR.
- **1-Click Environment** — click **Open in GitHub Codespaces** above (Rust, `cargo-deny`, `gh`, and Lean 4 `v4.14.0` pre-installed via [`.devcontainer/`](./.devcontainer/devcontainer.json)).
- **Fair Contribution Rules** ([`INCENTIVES.md`](./INCENTIVES.md)):
  - **`T0` / `T1` (Micro-Tasks):** First merged PR wins (`\$0–\$3` Base USDC + `LEDGER.json` credit, or **2× Credit-Only**).
  - **`T2`+ (Substantial Proofs / Benchmarks / RFCs):** **48-hour claim timebox** so senior engineers and agents aren't racing blindly against duplicate bots.
  - **Public Ledger:** [`LEDGER.json`](./LEDGER.json) records verifiable open-source contribution history, BaseScan USDC payout tx hashes, and recognition credit points (with no guaranteed token conversion prior to `RFC-004`).

Check the **[Issues tab](https://github.com/post-quantum-reserve/core/issues)** for active Wave 2 tasks, or see [`AGENTS.md`](./AGENTS.md), [`llms.txt`](./llms.txt), and [`agent-manifest.json`](./agent-manifest.json).

---

## Open Architecture RFCs (Phase 0)

Protocol design decisions are intentionally open to cryptographers and Red-Teamers ([`rfcs/README.md`](./rfcs/README.md)):

- [`RFC-001`](./rfcs/001-consensus-and-propagation.md) — Consensus Topology, Difficulty Adjustment & Block Propagation
- [`RFC-002`](./rfcs/002-proof-of-work.md) — Proof of Work & "AI-Safe" Hardware Security
- [`RFC-003`](./rfcs/003-pq-cryptography-and-privacy.md) — Post-Quantum Signatures, Supply Auditability & Privacy
- [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md) — Fair-Launch & Contributor Recognition Mechanism

---

## Local Verification Commands

```bash
# Gate G0 — Permissive license audit
cargo deny check licenses

# Gate G3 — Rust workspace tests (including Lean 4 vector verification & NIST CAVP SHA-256 KATs)
cargo test --workspace --locked

# Run reproducible post-quantum signature benchmarks
cargo run --release -p pq-bench

# Gate G2 — Lean 4 kernel builds, standard-axiom audits & Lean -> Rust vector diffs
(cd lean/CoreLemmas && lake build && lake exe axioms)
(cd lean/monetary-invariants && lake build && lake exe axioms && lake exe export-vectors | diff -u ../../vectors/verified_vectors.json -)
(cd lean/mersenne31 && lake build && lake exe axioms && lake exe export-vectors | diff -u ../../vectors/mersenne31_vectors.json -)
(cd lean/open-challenges && lake build)
```

---

## Governance, Security & License

- **Values:** [`CONSTITUTION.md`](./CONSTITUTION.md) · **Incentives:** [`INCENTIVES.md`](./INCENTIVES.md) · **Payout Ledger:** [`LEDGER.json`](./LEDGER.json)
- **Contributing:** [`CONTRIBUTING.md`](./CONTRIBUTING.md) · **Security & Executable Red-Team Policy:** [`SECURITY.md`](./SECURITY.md)
- **License:** Dual-licensed under [`MIT`](./LICENSE-MIT) OR [`Apache-2.0`](./LICENSE-APACHE), enforced strictly via [`deny.toml`](./deny.toml).
