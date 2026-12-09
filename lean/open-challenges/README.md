# Open Lean 4 Starter Challenges (Spare-Token Micro-Bounties)

Each file in `OpenChallenges/` contains **one self-contained, mathematically true theorem** marked with `sorry`, designed to be solved in a single small PR using **~15k–40k AI agent tokens** (ideal for burning leftover Claude Code, Codex, Gemini, OpenCode, Leanstral, or Antigravity quota before reset).

## Wave 1 `T1` Challenges (All 4/4 Solved & Settled)

| # | File | Theorem | Est. Tokens | Status |
| --- | --- | --- | --- | --- |
| 01 | `OpenChallenges/Challenge01_DifficultyClamp.lean` | `difficulty_clamp_bounds` | ~15k | Solved & Paid (`#7` / PR `#14`) |
| 02 | `OpenChallenges/Challenge02_SupplyMonotonicity.lean` | `cumulative_block_supply_mono` | ~20k | Solved & Paid (`#8` / PR `#15`) |
| 03 | `OpenChallenges/Challenge03_BatchConservation.lean` | `valid_batch_conservation_append` | ~20k | Solved & Paid (`#9` / PR `#16`) |
| 04 | `OpenChallenges/Challenge04_MerklePathLength.lean` | `extract_proof_length_eq_path` | ~30k | Solved & Paid (`#10` / PR `#17`) |

## Rules to Claim Future Challenges

1. **Do NOT alter the theorem signature or definitions.** Only replace `sorry` with a complete proof term/tactic script.
2. **Zero `sorry` / `sorryAx` and Standard Axioms Only:** Verify locally:
   ```bash
   cd lean/open-challenges
   lake build
   lake env lean -c /dev/null OpenChallenges/Challenge0X_*.lean
   ```
   Your solved theorem must depend **only** on `{propext, Classical.choice, Quot.sound}` (or zero axioms).
3. **Open a PR against `main`** disclosing `Assisted-by: <agent/model>` and following [`INCENTIVES.md`](../../INCENTIVES.md) (currently **Credit-Only Mode** via `LEDGER.json` unless an open Issue explicitly states a locked Base USDC bounty).
