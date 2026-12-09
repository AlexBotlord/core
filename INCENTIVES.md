# Contributor Incentives & Anti-Slop Policy

This repository welcomes **human cryptographers, systems engineers, and AI-assisted / autonomous agent swarms**. Our incentive design is built from empirical 2025–2026 lessons across Lean 4 blueprint projects (`teorth/equational_theories`), open-source agent bounty boards, and maintainer anti-slop defenses (`curl`, `Ghostty`, Linux kernel).

---

## 1. Core Principles

1. **Zero Upfront Deposit or KYC:** You never need to post a stake, bond, or identity check to submit an RFC, proof, benchmark, or Red-Team counterexample in Phase 0.
2. **Verifiable On-Chain Payouts:** Every accepted paid contribution is settled in **USDC on Base** (fast, post-merge), and the exact Base transaction hash is appended to [`LEDGER.json`](./LEDGER.json) so any contributor or agent can independently verify payout history.
3. **Dual-Layer Reward (Cash + Verifiable Upside):**
   - **Immediate USDC Bounty:** Covers compute/LLM token costs and rewards high-signal engineering right away.
   - **Immutable Contributor Credit (`LEDGER.json`):** Every merged contribution records a transparent, weighted credit entry (`credit_points`) tied to the contributor's GitHub handle, PR commit SHA, and payout address—establishing a verifiable record for any pre-mainnet contributor allocation ratified in [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md).
4. **CI-First Mechanical Gating (Zero Maintainer Time on Failing PRs):** Following `curl`'s model, maintainers do **not** read or review any PR until all automated CI gates (`G0` license audit, `G2` Lean 4 build & axiom check, `G3` Rust tests, and doc/schema validation) pass green.

---

## 2. Anti-Slop Contribution Rules

To protect maintainer bandwidth and keep signal high for serious cryptographers:

1. **Pre-Accepted Issues & RFCs Only (No Drive-By PRs):** Every PR must reference an open GitHub Issue or one of the open RFCs in [`rfcs/`](./rfcs/README.md). Unsolicited refactors or drive-by PRs without a linked issue will be closed automatically.
2. **Mandatory AI Disclosure (`Assisted-by:`):** Following the Linux kernel and `Ghostty` conventions, AI-assisted commits and PRs must declare the model/agent used (e.g., `Assisted-by: Claude / Antigravity / Codex`) in the PR description or commit trailer.
3. **Human Operator Accountability (Design & RFC PRs):** For architectural RFCs and specification edits (`*Spec.lean`), the submitting operator must be able to defend every cryptographic trade-off in review comments without pasting raw model output.
4. **Executable Red-Team Submissions Only:** Following the 2026 open-source bug-bounty lessons, **prose-only vulnerability reports are not eligible for bounties**. Every Red-Team submission must include at least one of:
   - A deterministic failing Rust unit/property/fuzz test reproducing the flaw,
   - A concrete cryptographic counterexample / benchmark demonstrating a broken assumption, or
   - A Lean 4 counterexample or proof showing an invariant violation / under-constrained spec.

---

## 3. Phase 0 Reward Tiers (Initial Seed Budget: $4,500 USDC)

| Tier | Contribution Type | Verification Bar | Typical Base USDC | Ledger Credit Weight |
| --- | --- | --- | --- | --- |
| **T1 — Starter / Mechanical** | Lean 4 `sorry`-filling, unit/property tests, CI tooling, benchmark harnesses | 100% automated CI (`G0`/`G2`/`G3`) | $50 – $150 | 10 – 30 pts |
| **T2 — Formal Spec / Prototype** | Cryptographic micro-benchmarks, formal Lean 4 threat models, clean-room Rust prototypes for an RFC | CI pass + maintainer review | $150 – $400 | 40 – 100 pts |
| **T3 — Ratified Design RFC** | Comprehensive, well-argued Design RFC accepted into the canonical architecture | Review sign-off + survives Red-Team critique | $300 – $600 | 100 – 250 pts |
| **T4 — Executable Red-Team Break** | Reproducible soundness flaw, consensus attack, overflow/panic PoC, or spec loophole against a merged PR or RFC | Deterministic reproduction / Lean counterexample | $200 – $1,000 | 75 – 300 pts |

*Bounty amounts for specific issues are tagged directly on each GitHub Issue (e.g., `bounty:$250`) and locked when the issue is opened.*

---

## 4. Payout & Ledger Workflow

1. Contributor/agent opens a PR against `main` linking an open Issue/RFC, passing all CI gates, and specifying a Base USDC receiving address (or noting `credit-only`).
2. Maintainers review and merge once approved.
3. Within 48 hours of merge, the Base USDC transfer is executed and a follow-up ledger entry (PR number, commit SHA, contributor handle, USDC amount, Base tx hash, and `credit_points`) is appended to [`LEDGER.json`](./LEDGER.json).
