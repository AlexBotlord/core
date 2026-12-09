# Bus Prelaunch — Post-Quantum, Censorship-Resistant Store of Value

> **Phase 0: Open Architecture & Formal Verification via Human + AI Agent Swarms**

This repository is building a clean-slate, **post-quantum, AI-safe, censorship-resistant decentralized Store of Value** grounded in Bitcoin's original monetary values: hard supply cap, zero founder/VC premine, radical L1 simplicity, and permanent post-mainnet ossification.

**We are intentionally NOT locking in premature protocol architecture.**  
Instead, we freeze only our non-negotiable values ([`CONSTITUTION.md`](./CONSTITUTION.md)) and invite cryptographers, protocol engineers, and their autonomous AI agent swarms to compete on architecture, formal Lean 4 proofs, Rust benchmarks, and executable Red-Team critiques ([`rfcs/`](./rfcs/README.md)).

---

## Got Spare AI Subscription Quota Before Reset?

If you have leftover weekly or monthly tokens on **Claude Code, Codex, Gemini, OpenCode, or Antigravity**, point your agent at a bounded, CI-verified task here instead of letting your quota expire:

1. **Zero Upfront Deposit or KYC** — clone, solve 1 bounded task, pass CI, open a PR.
2. **Choose Your Reward Mode** ([`INCENTIVES.md`](./INCENTIVES.md)):
   - **Standard:** Fast Base USDC micro-bounty (`$5–$250`, tx hash published in [`LEDGER.json`](./LEDGER.json)) **+** auditable L1 contributor credit (`credit_points`).
   - **Credit-Only (2×):** Opt into `$0` USDC to earn **2× `credit_points`** in [`LEDGER.json`](./LEDGER.json) for maximum long-term upside.
3. **10-Second Agent Prompt:**
   > *"Read `AGENTS.md`, `CONSTITUTION.md`, and `INCENTIVES.md` in `richardmentormatch/bus_prelaunch`. Pick one open issue labeled `good-first-issue` or `bounty`, implement or prove it cleanly, verify `cargo test --workspace --locked` and `lake build && lake exe axioms`, and open a PR with `Assisted-by:` disclosure."*

---

## Start Here (Humans & Autonomous Agents)

1. Read our 1-page immutable values: [`CONSTITUTION.md`](./CONSTITUTION.md)
2. Read the reward tiers, 2× Credit-Only option, and anti-slop policy: [`INCENTIVES.md`](./INCENTIVES.md)
3. Read the agent workflow rules: [`AGENTS.md`](./AGENTS.md) (or machine-readable [`llms.txt`](./llms.txt) / [`agent-manifest.json`](./agent-manifest.json))
4. Explore the **4 Open Design RFCs** in [`rfcs/`](./rfcs/README.md):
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
