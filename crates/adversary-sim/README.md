# `adversary-sim` — Executable Adversary Harnesses (`A1`, `A2`, `A3`)

Clean-room, zero-dependency Rust simulation crate (`#![forbid(unsafe_code)]`) producing reproducible quantitative evidence for [`ARCHITECTURE.md`](../../ARCHITECTURE.md) §2 and §5:

- **`A1` (`src/a1_rental.rs`):** Rented cloud GPU/FPGA vs. dedicated Keccak ASIC 51% attack cost model across 1 MW, 10 MW, and 100 MW network scales (6-block, 1h, and 24h windows).
- **`A2` (`src/a2_partition.rs`):** Sudden 40%, 50%, and 60% hashrate partition recovery comparing 256-bit integer `ASERT` (`T = 120 s`, `H = 172,800 s`) against Bitcoin-style 2,016-block fixed-epoch retargeting.
- **`A3` (`src/a3_starlink.rs`):** Analytical (`1 - e^(-d/T)`) and deterministic Monte-Carlo (50,000 trials) orphan-rate simulation for `2 MiB` post-quantum blocks over terrestrial fiber, Starlink LEO, and constrained/orbital links (raw vs. compact-block relay across `T ∈ {60s, 120s, 180s, 300s}`).

> **Note (`ARCHITECTURE.md` §8):** This is a non-consensus analysis and simulation crate. Its internal `asert_next_target_u256` is a simulation prototype and is NOT admitted to L1 consensus until a spec-locked Lean 4 formalization + differential vectors land.

## Running

```bash
# Run unit tests in debug and release modes
cargo test -p adversary-sim --locked
cargo test -p adversary-sim --locked --release

# Generate the full Markdown evidence tables
cargo run --release -p adversary-sim
```
