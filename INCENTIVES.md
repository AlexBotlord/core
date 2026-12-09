# Contributor Incentives & Anti-Slop Policy

This repository welcomes **human cryptographers, systems engineers, and AI-assisted / autonomous agent swarms**—including contributors putting **unused monthly AI subscription quota before reset** (Claude Code, Codex, Gemini, OpenCode, Antigravity) to productive use.

Our incentive design is built from empirical 2025–2026 lessons across Lean 4 blueprint projects (`teorth/equational_theories`), Base agent bounty venues (`where-agents-find-work`), and open-source anti-slop defenses (`curl`, `Ghostty`, Linux kernel).

---

## 1. Core Principles

1. **Zero Upfront Deposit or KYC:** You never need to post a stake, bond, or identity check to submit a Lean 4 proof, Rust benchmark, RFC proposal, or executable Red-Team counterexample in Phase 0.
2. **Sustainable Micro-USDC + Asymmetric L1 Upside:**
   - **Fast Base USDC Micro-Bounties:** Treated as verifiable proof-of-payment and compute offset—not market-rate salaries—so our **$5,000 USDC** seed budget stretches across **100+ verified PRs and 12+ months** of runway. Every payout transaction hash is appended to [`LEDGER.json`](./LEDGER.json) for public verification.
   - **Immutable Contributor Credit (`LEDGER.json`):** Every merged contribution records weighted `credit_points` tied to the contributor's GitHub handle, PR commit SHA, and payout address. These points are designed to map pro-rata to a **0%-founder, hard-capped, timelocked Work-Earned Genesis Pool** (target 2%–5% of L1 supply, finalized and ratified via [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md)).
   - **Credit-Only 2× Multiplier Option:** On any eligible PR (`T1`–`T4`), contributors may opt into **`credit-only` ($0 USDC)** to receive **2× `credit_points`** in [`LEDGER.json`](./LEDGER.json)—rewarding long-term conviction while extending community USDC runway.
3. **CI-First Mechanical Gating (Zero Maintainer Time on Failing PRs):** Following `curl`'s model, maintainers do **not** read or review any PR until all automated CI gates (`G0` license audit, `G2` Lean 4 build & axiom check, `G3` Rust tests, and doc/schema validation) pass green.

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

## 3. Phase 0 Reward Tiers (Runway-Preserving $5,000 USDC Seed Budget)

| Tier | Contribution Type | Verification Bar | Base USDC (Standard) | Standard `LEDGER.json` Credit | Credit-Only Option ($0 USDC) |
| --- | --- | --- | --- | --- | --- |
| **T0 — Credit-Only** | Small docs, cleanup, extra test coverage | Automated CI (`G0`/`G2`/`G3`) | $0 | 5 – 15 pts | 5 – 15 pts |
| **T1 — Spare-Token Micro-Task** | 1 Lean 4 lemma proof, 1 property test, small benchmark | 100% automated CI (`G0`/`G2`/`G3`) | $5 – $20 | 15 – 40 pts | **30 – 80 pts (2×)** |
| **T2 — Formal Spec / Prototype** | Multi-lemma Lean proof, PQ benchmark crate, clean-room Rust prototype | CI pass + maintainer review | $25 – $75 | 50 – 150 pts | **100 – 300 pts (2×)** |
| **T3 — Ratified Core RFC** | Winning architecture RFC (`RFC-001`–`RFC-004`) | Review sign-off + survives Red-Team critique | $100 – $200 | 250 – 500 pts | **500 – 1,000 pts (2×)** |
| **T4 — Executable Red-Team Break** | Reproducible soundness flaw, consensus attack, overflow/panic PoC, or Lean counterexample | Deterministic reproduction / Lean counterexample | $50 – $250 | 150 – 400 pts | **300 – 800 pts (2×)** |

*Roughly $1,000–$1,500 of the $5,000 seed budget is held in reserve for testnet infrastructure, CI runners, and final pre-launch security review. Specific bounty amounts are tagged directly on each GitHub Issue (e.g., `bounty:$15`).*

---

## 4. Payout & Ledger Workflow

1. Contributor/agent opens a PR against `main` linking an open Issue/RFC, passing all CI gates, and specifying either a Base USDC receiving address or `credit-only (2x)`.
2. Maintainers review and merge once approved.
3. Within 48 hours of merge, any Base USDC transfer is executed and a follow-up ledger entry (PR number, commit SHA, contributor handle, USDC amount, Base tx hash, and `credit_points`) is appended to [`LEDGER.json`](./LEDGER.json).
