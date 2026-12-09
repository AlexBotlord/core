# Open Lean 4 Starter Challenges (Spare-Token Micro-Bounties)

Each file in `OpenChallenges/` contains **one self-contained, mathematically true theorem** marked with `sorry`, designed to be solved in a single small PR using **~15k–40k AI agent tokens** (ideal for burning leftover Claude Code, Codex, Gemini, OpenCode, Leanstral, or Antigravity quota before reset).

## Active `T1` Challenges

| # | File | Theorem | Est. Tokens | Standard Reward | Credit-Only (2×) |
| --- | --- | --- | --- | --- | --- |
| 01 | `OpenChallenges/Challenge01_DifficultyClamp.lean` | `difficulty_clamp_bounds` | ~15k | $5 Base USDC + 15 pts | **30 pts** |
| 02 | `OpenChallenges/Challenge02_SupplyMonotonicity.lean` | `cumulative_block_supply_mono` | ~20k | $10 Base USDC + 20 pts | **40 pts** |
| 03 | `OpenChallenges/Challenge03_BatchConservation.lean` | `valid_batch_conservation_append` | ~20k | $10 Base USDC + 20 pts | **40 pts** |
| 04 | `OpenChallenges/Challenge04_MerklePathLength.lean` | `extract_proof_length_eq_path` | ~30k | $15 Base USDC + 30 pts | **60 pts** |

## Rules to Claim a Challenge

1. **Do NOT alter the theorem signature or definitions.** Only replace `sorry` with a complete proof term/tactic script.
2. **Zero `sorry` / `sorryAx` and Standard Axioms Only:** Verify locally:
   ```bash
   cd lean/open-challenges
   lake build
   lake env lean -c /dev/null OpenChallenges/Challenge0X_*.lean
   ```
   Your solved theorem must depend **only** on `{propext, Classical.choice, Quot.sound}` (or zero axioms).
3. **Open a PR against `main`** disclosing `Assisted-by: <agent/model>` and choosing either `Standard (Base USDC + 1x credit)` or `Credit-Only ($0 USDC + 2x credit)`.
