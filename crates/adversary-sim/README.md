# `adversary-sim` — Executable Adversary Harnesses (`A1`, `A2`, `A3`)

Clean-room, zero-dependency Rust simulation crate (`#![forbid(unsafe_code)]`) providing reproducible quantitative models for [`ARCHITECTURE.md`](../../ARCHITECTURE.md) §2 and §5:

- **`A1` (`src/a1_rental.rs`):** Hashrate-matched 51% attack cost model separating **Cold-Start** (honest = GPU) and **Mature** (honest = dedicated ASIC) regimes, with spot-market liquidity caps (`INFEASIBLE` when exceeded) and an **algorithm-sharing** borrowed-hashrate scenario.
- **`A2` (`src/a2_partition.rs`):** Single-side liveness under 40%–60% hashrate drops (256-bit `ASERT-2d` vs. 2,016-block epoch best/average/worst phase) **plus** a two-sided partition-and-rejoin simulation reporting cumulative chainwork and minority-fork reorg depth.
- **`A3` (`src/a3_starlink.rs`):** Analytical **differential orphan-rate** model for an uplink-constrained Starlink LEO (`15 Mbps` up / `50 Mbps` down) or orbital (`5 Mbps` up / `10 Mbps` down) miner publishing `2 MiB` PQ blocks against a fiber majority, including a **mempool overlap sensitivity sweep (`90%–99.5%`)**.

> **Status (`ARCHITECTURE.md` §8):** Non-consensus analysis/simulation crate; hardware and link inputs are tagged `[estimate]` pending sourced telemetry. Its internal `asert_next_target_u256` mirrors RFC-001 (#38) and is NOT admitted to L1 consensus until a spec-locked Lean 4 formalization + differential vectors land.

## Running

```bash
# Run invariant unit tests in debug and release modes
cargo test -p adversary-sim --locked
cargo test -p adversary-sim --locked --release

# Generate all A1/A2/A3 Markdown tables
cargo run --release --locked -p adversary-sim
```
