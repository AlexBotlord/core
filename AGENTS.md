# AGENTS.md — Multi-Account & Autonomous Agent Workspace Rules

**Repository:** `richardmentormatch/bus_prelaunch`  
**Project Identity:** Mersenne (`$MRSN`) / Bus Prelaunch  
**Canonical Specification:** [`genesis_spec.md`](./genesis_spec.md) (Frozen Blueprint v1.1)

All autonomous coding agents (Google Antigravity, Builder Agents, Red-Team Fuzzer Agents) and human contributors operating in this repository MUST follow these rules strictly.

---

## 1. Branching & Pull Request Workflow (No Direct Pushes to `main`)

1. **Never push directly to `main`.** All changes must go through a Pull Request and pass CI gates (`G0`–`G4`) plus review sign-off.
2. **Branch Naming Convention:**
   * `feat/<crate>` — Rust feature or clean-room protocol implementation (e.g., `feat/accumulator`, `feat/erasure-gossip`).
   * `proof/<module>` — Lean 4 proof terms and lemmas in `*Proofs.lean` or `CoreLemmas/` (e.g., `proof/utxo-accumulator-spec`).
   * `fix/<scope>` — Bug fixes, benchmark regressions, or Red-Team counter-patches.
   * `docs/<topic>` — Documentation, agent discovery manifests, or business plan updates.
   * `chore/<scope>` — CI/CD workflows, tooling, or workspace configuration.
3. **Conventional Commits Required:**
   * Prefix every commit message with one of: `feat:`, `fix:`, `proof:`, `docs:`, `chore:` (optional scope allowed, e.g., `feat(pow): ...`, `proof(dispute-lane): ...`).

---

## 2. Pre-PR Local Verification Mandate

Before opening a Pull Request or marking a draft PR ready for review, agents MUST execute and verify:

1. **Gate G0 — Permissive License Audit:**
   ```bash
   cargo deny check licenses
   ```
   Only licenses explicitly listed in [`deny.toml`](./deny.toml) (`MIT`, `Apache-2.0`, `ISC`, `BSD-2-Clause`, `BSD-3-Clause`, `Zlib`, `Unicode-3.0`) are permitted. Copyleft patterns must be clean-room re-implemented from behavioral specs.
2. **Gate G3 — Rust Workspace Tests:**
   ```bash
   cargo test --workspace
   ```
   100% pass rate with zero panics, arithmetic overflows, or trait contract violations.
3. **Gate G2 — Lean 4 Kernel Build & Axiom Verification:**
   For every modified or affected Lake package under `lean/`:
   ```bash
   lake build && lake exe axioms
   ```
   Every verified theorem must compile cleanly with **zero** `sorry` / `sorryAx`, **zero** custom `axiom` declarations, and transitive axioms strictly within `{propext, Classical.choice, Quot.sound}`.

---

## 3. Immutable Spec-Lock & Governance Constraints

1. **Frozen `*Spec.lean` Files:** Never modify, weaken, or delete theorem signatures, structures, or definitions in `*Spec.lean` files without explicit human maintainer approval. Agents may only supply proof terms and tactics in `*Proofs.lean` or helper lemmas in `lean/CoreLemmas/`.
2. **Frozen Rust Trait Contracts:** Do not alter the frozen trait signatures defined in [`genesis_spec.md`](./genesis_spec.md) Section 3 (`ShieldedAccumulator`, `EpochStarkVerifier`, `MemoryBoundPow`, `ErasureGossip`) without explicit human maintainer approval.
3. **Frozen `deny.toml`:** Never weaken [`deny.toml`](./deny.toml) or add license exceptions without explicit human maintainer approval.
4. **Zero Secrets / Credentials:** Never commit API keys, private keys, seed phrases, RPC tokens, or environment credentials to any branch.

---

## 4. Multi-Account Review & Adversarial Swarm Protocol

* Pull Requests remain subject to multi-account human maintainer review during prelaunch scaffolding and the **48-hour Red-Team Challenge Window (Gate G5)** for bounty-eligible protocol submissions.
* When asked to iterate on PR feedback, read all inline review comments on the target PR, apply minimal targeted commits on the existing PR branch, re-run verification gates, and push cleanly.
