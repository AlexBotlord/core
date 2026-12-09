# `pq-bench` (RFC-003 Hash-Based PQ Signature Benchmark Harness)

Clean-room, zero-dependency Rust crate measuring conservative hash-only post-quantum signature schemes on commodity CPUs to inform [`RFC-003`](../../rfcs/003-pq-cryptography-and-privacy.md).

## Schemes Benchmarked

1. **WOTS+-style (`n=32, w=16`, RFC 8391-inspired; not KAT-conformant)**: Winternitz one-time signature with domain-separated tweakable hash `F(pk_seed, adrs, x)`, bitmask XOR randomization, and 3 checksum chains (`len = 67`, `2,144 B` sig).
2. **WOTS+-style (`n=32, w=256`, RFC 8391-inspired; not KAT-conformant)**: Compact Winternitz parameter set (`len = 34`, `1,088 B` sig) illustrating the size-vs-compute frontier (`~2x` smaller signature, `~6x` higher verification latency).
3. **XMSS-style (`h=10`, 1,024 leaves, RFC 8391-inspired; not KAT-conformant)**: Stateful Merkle-tree signature over WOTS+ (`w=16`) with L-tree public-key compression and 10-node authentication path (`2,500 B` sig). *(Note: `tweakable_f` uses 1-byte `TAG_*` domain prefixes and a 28-byte `Adrs`, whereas RFC 8391 specifies `SHA-256(toByte(0|1|3, 32) || KEY || M)` and a 32-byte `ADRS` with `keyAndMask`.)*
4. **Toy-Hypertree (`FORS k=14, a=6 + d=2, h=12` — Non-Standard, NOT NIST FIPS 205 `SLH-DSA-128s`)**: Reduced-height educational FORS + 2-layer WOTS+ hypertree (`7,840 B` sig). **Warning:** Official NIST FIPS 205 `SLH-DSA-SHA2-128s` uses `h=63, d=7, a=12`, where signing is orders of magnitude slower (`≈10⁸–10⁹` cycles depending on implementation); do not cite this reduced-height toy scheme's timings as production FIPS 205 performance.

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
- **Next benchmark milestones**: Add standards-compliant NIST FIPS 205 `SLH-DSA-SHA2-128s` (`h=63, d=7, a=12`) and RFC 8391 WOTS+/XMSS implementations verified against official KAT vectors for true production numbers.
