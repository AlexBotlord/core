# Contributor Incentives & Anti-Slop Policy

This repository welcomes **human cryptographers, systems engineers, formal-methods researchers, and AI-assisted / autonomous agent swarms**—including contributors putting **unused monthly AI subscription quota before reset** (Claude Code, Codex, Gemini, OpenCode, Leanstral, Antigravity) to productive use.

Our incentive design is calibrated to stretch our **$5,000 USDC** seed budget across **hundreds of verified PRs and 12+ months** of runway, reserving larger USDC payouts for hard cryptographic milestones, expert spec reviews, executable bake-offs, and reproducible Red-Team breaks.

---

## 1. Core Principles

1. **Zero Upfront Deposit or KYC:** You never need to post a stake, bond, or identity check to submit a Lean 4 proof, Rust benchmark, RFC proposal, or executable Red-Team counterexample in Phase 0.
2. **Base USDC Micro-Bounties + Auditable Open-Source Recognition (`LEDGER.json`):**
   - **Fast Base USDC Micro-Bounties:** Treated as verifiable proof-of-payment and compute offset—not market-rate salaries. Every payout transaction hash is appended to [`LEDGER.json`](./LEDGER.json) by maintainers after settlement.
   - **Public Contribution Ledger (`LEDGER.json`):** Every merged contribution records weighted `credit_points` tied to the contributor's GitHub handle, PR commit SHA, and payout address as an auditable open-source contribution and reputation record. **Important:** `credit_points` are *not* a cryptocurrency, carry no monetary guarantee, and do not promise any token conversion prior to community ratification of [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md).
   - **Credit-Only 2× Multiplier Option:** On any eligible paid PR or spec review (`T1`–`T4` and `SR`), contributors may opt into **`credit-only` ($0 USDC)** to receive **2× `credit_points`** in [`LEDGER.json`](./LEDGER.json).
3. **Fair Claiming Rules (Avoiding Wasted Effort):**
   - **`T0` & `T1` (Small Micro-Tasks):** **First Merged PR Wins.** Check for the `under-review` label or existing open PRs before starting; duplicate or slower PRs are closed without payout even if passing CI.
   - **`T2`, `T3`, & `T4` (Substantial Proofs, Benchmarks, Bake-Offs & RFCs):** **48-Hour Claim Timebox.** Comment `/claim` on an unclaimed `T2+` issue to reserve a 48-hour exclusive work window (max 1 active claim per contributor at a time). Maintainers apply `in-progress` to signal active work; if no draft PR is opened within 48h, maintainers remove `in-progress` and the issue reopens to all. PRs from non-claimants on an actively claimed issue are not bounty-eligible.
4. **CI-First Mechanical Gating (Zero Maintainer Time on Failing PRs):** Maintainers do **not** review PRs that fail automated CI (`G0` license audit, `G1` Spec-Lock, `G2` Lean 4 + vector diffs, `G3` Rust tests).

---

## 2. Anti-Slop & Security Rules

1. **Pre-Accepted Issues & RFCs Only (No Drive-By PRs):** Every PR must reference an open GitHub Issue or open RFC under [`rfcs/`](./rfcs/README.md). Comment-only patches are not eligible for bounties.
2. **Never Edit Locked Files (`Gate G1`):** External PRs must **never** modify `CONSTITUTION.md`, `deny.toml`, `LEDGER.json`, `INCENTIVES.md`, `.github/workflows/*`, or locked `*Spec.lean` files without maintainer `spec-lock-approved` authorization. Only maintainers update `LEDGER.json` after real Base USDC settlement.
3. **Mandatory AI Disclosure (`Assisted-by:`):** AI-assisted commits and PRs must declare the model/agent used (e.g., `Assisted-by: OpenCode / Claude / Antigravity`) in the PR description or commit trailer.
4. **Human Operator Accountability & Review Independence (Specs, RFCs & `SR` Reviews):** For architectural RFCs, specification work, and `SR` spec reviews, the submitting operator must be able to defend every cryptographic trade-off in review comments without pasting raw model output. An `SR` reviewer must not be the author or co-author of the spec, blueprint, or bake-off harness under review.
5. **Executable Red-Team Submissions Only:** **Prose-only vulnerability reports are not eligible for bounties.** Every Tier `T4` submission must include a deterministic failing Rust test/fuzz input, reproducible cryptographic counterexample/benchmark, or Lean 4 counterexample.

---

## 3. Phase 0 Reward Tiers (Capital-Efficient $5,000 USDC Seed Budget)

| Tier | Contribution Type | Claim Rule | Base USDC (Standard) | Standard `LEDGER.json` Credit | Credit-Only Option ($0 USDC) |
| --- | --- | --- | --- | --- | --- |
| **T0 — Credit-Only** | Small docs, cleanup, extra tests, minor refactors | First Merged PR Wins | $0 | 5 – 15 pts | 5 – 15 pts |
| **T1 — Spare-Token Micro-Task** | 1 bounded Lean 4 lemma, 1 property test, small utility | First Merged PR Wins | $0 – $3 | 15 – 40 pts | **30 – 80 pts (2×)** |
| **T2 — Mainnet Milestone Prototype / Proof** | Multi-lemma Lean cryptographic package, NIST KAT benchmark, clean-room protocol module | 48h Claim Timebox | $10 – $20 | 50 – 150 pts | **100 – 300 pts (2×)** |
| **T3 — Executable Bake-Off Winner / Ratified RFC** | Winning entry in a G1-locked bake-off or ratified core RFC (`RFC-001`–`RFC-004`) | 48h Claim / Bake-Off Window | $50 – $100 | 250 – 500 pts | **500 – 1,000 pts (2×)** |
| **T4 — Executable Red-Team Break** | Reproducible soundness flaw, consensus attack, overflow/panic PoC, or Lean counterexample | First Reproducible Break | $25 – $125 | 150 – 400 pts | **300 – 800 pts (2×)** |
| **SR — Spec-Review Honorarium** | Named domain-expert audit of locked `*Spec.lean` statements, Lean Blueprints, or bake-off `SCORING.md` harnesses | Maintainer-Invited / Accepted | $50 – $150 | 150 – 300 pts | **300 – 600 pts (2×)** |

*Specific bounty amounts are locked on each GitHub Issue when opened (existing open issues are always honored at their posted amounts). Roughly $1,300 of the $5,000 seed budget is held in reserve for testnet infrastructure and pre-launch security review; a separate ~$900 is earmarked for Spec-Review Honoraria.*

---

## 4. Payout & Ledger Workflow

1. Contributor/agent opens a PR against `main` linking an open Issue/RFC, passing all CI gates, and specifying either a Base USDC receiving address or `credit-only (2x)`. Do **not** edit `LEDGER.json` in your PR.
2. Maintainers review and merge the single winning PR.
3. **Human-Time Settlement (24–48h Target):** Base USDC payouts are processed manually by maintainers (not automated on-chain bots). We target settlement within **24–48 hours** of PR merge and verification, followed by a maintainer commit appending the PR number, commit SHA, contributor handle, USDC amount, BaseScan tx hash, and `credit_points` to [`LEDGER.json`](./LEDGER.json).
