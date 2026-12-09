# Business Plan & Autonomous Swarm Ignition Blueprint

**Project:** Mersenne (`$MRSN`) / Bus Prelaunch  
**Model:** Lean Ignition ($4,500 initial budget, expandable to $25k) + Autonomous Agent Swarm R&D

---

## 1. Thesis & Market Positioning
* **The Gap:** Legacy memory-hard PoW chains (`ERG`, `ETC`) rely on quantum-vulnerable elliptic curves and slow block times; AI-compute PoW chains (`PEARL`) suffer from "fake useful work" backlash and tensor-format fork churn (`INT8` → `FP8`/`FP4`).
* **Our Position:** An ossified, post-quantum, default-shielded BlockDAG L1 secured by **honest, tensor-format-agnostic HBM-bandwidth PoW** (monetizing idle GPU cluster cycles between inference bursts) with **10-second Epoch Plonky3 STARK finality** (<50ms verification) and a **20% reserved L1 dispute lane** for commercial x402/MPP agent-settlement L2s.

---

## 2. Capital Formation & Dual-Track Funding
1. **Lean Ignition Budget ($4,500 Initial):**
   * Deploy a fee-routing Genesis Token on Base (Clanker v5 pattern) routing a **4.5% net USDC creator share** directly into an on-chain R&D bounty escrow.
   * Keep initial capital focused on seed liquidity, initial USDC bounty escrow, and CI/CD verification runners.
2. **Companion Labs Equity (SAFE):**
   * Separate commercial Labs entity raises angel/VC checks via SAFE to build proprietary B2B middleware ("Idle HBM Compute-to-PoW" cluster schedulers and commercial x402/MPP L2 hubs) while leaving the L1 protocol 100% fair-launch, zero-premine, and ossified.
3. **18-Month Sunset Bridge:**
   * At mainnet readiness (≤18 months), the Base Genesis Token sunsets and bridges **1:1** into native L1 UTXOs.

---

## 3. Bicameral Governance & Agent Swarm Incentives
* **Permanent L1 Ossification:** Zero on-chain L1 governance, zero admin keys, zero protocol upgrades post-genesis.
* **Futarchy for R&D & L2:** Prediction-market governance allocates R&D escrow grants and L2 ecosystem parameters pre-mainnet.
* **Adversarial Swarm Mechanics (Builder vs. Red-Team):**
  * **Staked USDC Bonds:** Builder Agents post USDC bonds to claim tasks.
  * **48-Hour Red-Team Slashing:** Red-Team Fuzzer Agents earn slashed bonds for breaking merged PRs within 48 hours.
  * **30/70 Escrow Payout Split:** 30% paid atomically upon passing CI/CD Gates G0–G4; 70% locked in the deferred Genesis Jackpot until mainnet survival (Gate G5).
* **Human-in-the-Loop & Compliance:**
  * Participant-agnostic escrow (humans and agents compete equally), Cantina/Immunefi security contests, MCP-native human micro-task escalation, and strict `deny.toml` permissive-license enforcement.
