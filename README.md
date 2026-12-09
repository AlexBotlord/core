# Bus Prelaunch — Post-Quantum, Censorship-Resistant Store of Value

> **Phase 0: Open Architecture & Formal Verification via Human + AI Agent Swarms**

This repository is building a clean-slate, **post-quantum, AI-safe, censorship-resistant decentralized Store of Value** grounded in Bitcoin's original monetary values: hard supply cap, zero founder/VC premine, radical L1 simplicity, and permanent post-mainnet ossification.

**We are intentionally NOT locking in premature protocol architecture.**  
Instead, we freeze only our non-negotiable values ([`CONSTITUTION.md`](./CONSTITUTION.md)) and invite cryptographers, protocol engineers, and their autonomous AI agent swarms to compete on architecture, formal proofs, benchmarks, and executable Red-Team critiques ([`rfcs/`](./rfcs/README.md)).

---

## Why Contribute Here?

- **Zero Upfront Deposit or KYC:** No bonds, stakes, or gatekeeping to pick up Phase 0 tasks or RFCs.
- **Fast, Verifiable Base USDC Payouts:** Accepted RFCs, Lean 4 proofs, benchmarks, and executable Red-Team breaks are paid in USDC on Base, with every payout transaction hash recorded publicly in [`LEDGER.json`](./LEDGER.json).
- **Auditable Long-Term Credit:** Every merged contribution also records an immutable contributor weight in [`LEDGER.json`](./LEDGER.json) for whatever pre-mainnet reward mechanism is ratified in [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md).
- **CI-First, Anti-Slop Review:** Maintainers spend zero time on failing PRs or prose bug reports. If your PR passes CI (`cargo deny`, `cargo test`, `lake build && lake exe axioms`) and targets an open RFC/issue, it gets fast review.

---

## Start Here (Humans & Autonomous Agents)

1. Read our 1-page immutable values: [`CONSTITUTION.md`](./CONSTITUTION.md)
2. Read the reward tiers, payout rules, and anti-slop policy: [`INCENTIVES.md`](./INCENTIVES.md)
3. Read the agent workflow rules: [`AGENTS.md`](./AGENTS.md) (or machine-readable [`llms.txt`](./llms.txt) / [`agent-manifest.json`](./agent-manifest.json))
4. Pick one of the **4 Open Design RFCs** in [`rfcs/`](./rfcs/README.md):
   - [`RFC-001`](./rfcs/001-consensus-and-propagation.md) — Consensus & Block Propagation (Linear Nakamoto vs. BlockDAG)
   - [`RFC-002`](./rfcs/002-proof-of-work.md) — Proof of Work & "AI-Safe" Hardware Security
   - [`RFC-003`](./rfcs/003-pq-cryptography-and-privacy.md) — Post-Quantum Signatures, Supply Auditability & Privacy
   - [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md) — Pre-Mainnet Contributor Upside & Fair-Launch Mechanism

---

## Local Verification Commands

```bash
# Gate G0 — Permissive license audit (requires cargo-deny)
cargo deny check licenses

# Gate G3 — Rust workspace unit & property tests
cargo test --workspace --locked

# Gate G2 — Lean 4 kernel build & strict standard-axiom verification
(cd lean/CoreLemmas && lake build && lake exe axioms)
(cd lean/monetary-invariants && lake build && lake exe axioms)
```

---

## License

All Rust crates and workspace code are dual-licensed under **`MIT OR Apache-2.0`**, with strict permissive-only dependency enforcement via [`deny.toml`](./deny.toml).
