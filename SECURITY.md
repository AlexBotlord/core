# Security & Executable Red-Team Policy

Post-Quantum Reserve takes cryptographic soundness, monetary supply integrity, and formal-verification rigor seriously.

## Executable Submissions Only (Zero Prose-Only Bug Reports)

To prevent AI-generated vulnerability report spam while rewarding genuine security research, **prose-only vulnerability claims are not eligible for review or bounties**.

Every security or Red-Team submission (Tier `T4` in [`INCENTIVES.md`](./INCENTIVES.md)) MUST include a **reproducible, deterministic artifact**, such as:

1. A runnable failing Rust unit test, property test, or fuzz input demonstrating a panic, overflow, conservation failure, or forged proof;
2. A concrete cryptographic counterexample or reproducible benchmark falsifying an RFC's security or performance claim; or
3. A Lean 4 counterexample or proof exposing an under-constrained specification or soundness loophole in `*Spec.lean` / `*Proofs.lean`.

## Reporting

- **Phase 0 (Pre-Mainnet, No Live Funds at Risk):** Open a PR or linked Issue with your executable reproduction harness, tag it for Tier `T4`, and disclose any AI tools used (`Assisted-by:`).
- **Sensitive / Private Disclosure:** If you believe a flaw affects an upstream dependency or requires coordinated disclosure, use GitHub Private Vulnerability Reporting on `post-quantum-reserve/core`.

## Rewards

Accepted executable Red-Team breaks earn Tier `T4` rewards (**$50–$250 Base USDC + 150–400 `LEDGER.json` credit points**, or **300–800 pts** under Credit-Only 2×), with every payout tx hash recorded publicly in [`LEDGER.json`](./LEDGER.json).
