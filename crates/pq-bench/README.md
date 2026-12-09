# `pq-bench` (RFC-003 Hash-Based PQ Signature Benchmark Harness)

Clean-room, zero-dependency Rust crate measuring conservative hash-only post-quantum signature schemes on commodity CPUs to inform [`RFC-003`](../../rfcs/003-pq-cryptography-and-privacy.md).

## Schemes Benchmarked

1. **WOTS+-SHA256 (`n=32, w=16`)**: RFC 8391 Winternitz one-time signature with domain-separated tweakable hash `F(pk_seed, adrs, x)`, bitmask XOR randomization, and 3 checksum chains (`len = 67`, `2,144 B` sig).
2. **WOTS+-SHA256 (`n=32, w=256`)**: Compact Winternitz parameter set (`len = 34`, `1,088 B` sig) illustrating the size-vs-compute frontier (`~2x` smaller signature, `~6x` higher verification latency).
3. **XMSS-SHA2_10_256 (`h=10`, 1,024 leaves)**: RFC 8391 stateful Merkle-tree signature over WOTS+ (`w=16`) with L-tree public-key compression and 10-node authentication path (`2,500 B` sig).
4. **SLH-DSA-Style Stateless Hypertree (`FORS k=14, a=6 + d=2, h=12`)**: FIPS 205-style stateless hash-based construction combining a 14-tree FORS few-time forest with a 2-layer WOTS+ Merkle hypertree (`7,840 B` sig).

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
- **Verification throughput vs signature size**: Stateless hash-based signatures eliminate stateful leaf-index risk at ~122x ECDSA signature size (`7,840 B`), while single-threaded verification stays under `1 ms/sig` (`< 0.9 s` per 1,000 signatures), framing the concrete bandwidth tradeoff for per-block STARK aggregation in RFC-003.
