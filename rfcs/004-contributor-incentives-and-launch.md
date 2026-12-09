# RFC-004: Pre-Mainnet Contributor Upside & Fair-Launch Mechanism

- **Status:** Open for Proposals
- **Reward Eligibility:** Tier T2 (Mechanism Analysis), Tier T3 (Ratified RFC), Tier T4 (Game-Theoretic Attack / Red-Team)

---

## Problem Statement

We want top cryptographers, protocol engineers, and their autonomous agent swarms to build and formally verify this Layer 1 **before mainnet exists**, using a lean initial USDC budget (~$4,500) plus verifiable long-term upside—**without** sacrificing Store-of-Value legitimacy or introducing insider/founder premines.

## Core Design Questions to Resolve

1. **How Should `LEDGER.json` Contributor Credit Convert (If At All)?**
   - **Model A — Strictly Immaculate L1 (0% Genesis Allocation):** L1 launches at Block 0 with 0 supply and 100% pure PoW emission. Contributors are compensated strictly in USDC bounties (funded via grants, donations, or a separate companion entity/equity) + early operational readiness to mine at launch.
   - **Model B — Zero-Founder, Hard-Capped Work-Earned Genesis Allocation:** Founders/VCs receive **0%**. A small, hard-capped percentage of total L1 supply (e.g., 2%–5%) is locked in an auditable genesis Merkle root mapped 1-to-1 to [`LEDGER.json`](../LEDGER.json) merged PRs/RFCs/proofs, subject to a multi-year linear timelock. Remaining 95%–98% is pure PoW emission.
   - **Model C — Alternative Mechanism:** Propose a game-theoretically superior, Sybil-resistant, legally clean alternative.
2. **Preventing Credit Farming & Low-Signal Contributions:**
   - How should `credit_points` weights in [`LEDGER.json`](../LEDGER.json) be governed during Phase 0–1 so agents cannot farm credit via trivial PRs?
3. **Emission Curve & Hard Supply Cap:**
   - Recommend the exact supply cap, halving/tail-emission policy (strict hard cap vs. perpetual tail fee security), and long-term security budget once block subsidies decay.

## Acceptance Criteria for Competing Proposals

- Clear game-theoretic analysis covering Sybil resistance, miner adoption at Block 0, Store-of-Value market credibility, and regulatory/bridge risk minimization.
- Concrete specification of how [`LEDGER.json`](../LEDGER.json) entries are audited and finalized prior to mainnet genesis.
