# `pq-bench` (RFC-003 Hash-Based PQ Signature Benchmark Harness)

Clean-room, zero-dependency Rust crate measuring conservative hash-only post-quantum signature schemes on commodity CPUs to inform [`RFC-003`](../../rfcs/003-pq-cryptography-and-privacy.md).

## Schemes Benchmarked

1. **WOTS+-SHA256 (`n=32, w=16`)**: RFC 8391 Winternitz one-time signature with domain-separated tweakable hash `F(pk_seed, adrs, x)`, bitmask XOR randomization, and 3 checksum chains (`len = 67`, `2,144 B` sig).
2. **WOTS+-SHA256 (`n=32, w=256`)**: Compact Winternitz parameter set (`len = 34`, `1,088 B` sig) illustrating the size-vs-compute frontier (`~2x` smaller signature, `~6x` higher verification latency).
3. **XMSS-SHA2_10_256 (`h=10`, 1,024 leaves)**: RFC 8391 stateful Merkle-tree signature over WOTS+ (`w=16`) with L-tree public-key compression and 10-node authentication path (`2,500 B` sig).
4. **Toy-Hypertree (`FORS k=14, a=6 + d=2, h=12` — Non-Standard, NOT NIST FIPS 205 `SLH-DSA-128s`)**: Reduced-height educational FORS + 2-layer WOTS+ hypertree (`7,840 B` sig). **Warning:** Official NIST FIPS 205 `SLH-DSA-SHA2-128s` uses `h=63, d=7, a=12` (with signing taking hundreds of milliseconds); do not cite this reduced-height toy scheme's timings as production FIPS 205 performance.

## Running Tests & Benchmarks

```bash
# Workspace test suite (includes NIST CAVP SHA-256 KATs and forgery/tamper rejection tests)
cargo test --workspace --locked

# Reproducible Markdown + JSON benchmark table (with exact PeakAlloc verify heap tracking)
cargo run --release -p pq-bench
```

## Design Notes for RFC-003

- **Zero external dependencies**: Implements FIPS 180-4 SHA-256 cleanly in `src/sha256.rs` (verified against NIST CAVP vectors including the 1,000,000 `'a'` vector), guaranteeing Gate `G0` (`cargo deny check licenses`) compliance with zero transitive license exposure.
- **Exact verify heap footprint**: Installs a counting `#[global_allocator]` (`PeakAlloc`) in `src/main.rs` to measure true peak heap bytes allocated during single-signature verification (`1.9 KB - 4.4 KB`).
- **Next benchmark milestone**: Add a standards-compliant NIST FIPS 205 `SLH-DSA-SHA2-128s` (`h=63, d=7, a=12`) implementation verified against official NIST KAT vectors for true production stateless hash-signature numbers.
