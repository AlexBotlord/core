//! Reproducible CLI benchmark runner for `crates/pq-bench` (RFC-003).
//! Outputs both a Markdown summary table and a structured JSON payload measuring:
//!   - Public key size (bytes) and signature size (bytes)
//!   - Keygen latency (ms), signing latency (ms), verification latency (ms/sig and ms/1,000 sigs)
//!   - Exact peak heap memory allocated during verification (via counting `PeakAlloc`)

use std::hint::black_box;
use std::time::Instant;

use pq_bench::alloc_tracker::PeakAlloc;
use pq_bench::schemes::{SlhStyleKeypair, WotsKeypair, XmssKeypair};

#[global_allocator]
static ALLOC: PeakAlloc = PeakAlloc;

struct BenchRow {
    scheme: &'static str,
    stateful: bool,
    pk_bytes: usize,
    sig_bytes: usize,
    keygen_ms: f64,
    sign_ms: f64,
    verify_ms: f64,
    verify_1000_ms: f64,
    peak_verify_heap_bytes: usize,
    iterations_sign: usize,
    iterations_verify: usize,
}

fn measure_verify_peak<F: FnMut() -> bool>(mut f: F) -> usize {
    let baseline = PeakAlloc::current_bytes();
    PeakAlloc::reset_peak();
    let ok = black_box(f());
    assert!(ok, "verification must succeed during benchmark");
    PeakAlloc::delta_peak_bytes(baseline)
}

fn bench_wots(name: &'static str, w: usize, sign_iters: usize, verify_iters: usize) -> BenchRow {
    let seed = [0x11u8; 32];
    let msg = b"RFC-003 benchmark transaction digest payload";

    let t0 = Instant::now();
    let kp = WotsKeypair::keygen(&seed, w);
    let keygen_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    let pk = kp.pk_bytes();

    // Warmup
    let sig = kp.sign(msg);
    assert!(WotsKeypair::verify(&pk, msg, &sig, w));

    let t_sign = Instant::now();
    for _ in 0..sign_iters {
        black_box(kp.sign(black_box(msg)));
    }
    let sign_ms = (t_sign.elapsed().as_secs_f64() * 1_000.0) / sign_iters as f64;

    let peak_heap = measure_verify_peak(|| WotsKeypair::verify(&pk, msg, &sig, w));

    let t_ver = Instant::now();
    for _ in 0..verify_iters {
        assert!(black_box(WotsKeypair::verify(black_box(&pk), black_box(msg), black_box(&sig), w)));
    }
    let verify_ms = (t_ver.elapsed().as_secs_f64() * 1_000.0) / verify_iters as f64;

    BenchRow {
        scheme: name,
        stateful: true,
        pk_bytes: pk.len(),
        sig_bytes: sig.len(),
        keygen_ms,
        sign_ms,
        verify_ms,
        verify_1000_ms: verify_ms * 1_000.0,
        peak_verify_heap_bytes: peak_heap,
        iterations_sign: sign_iters,
        iterations_verify: verify_iters,
    }
}

fn bench_xmss(height: usize, sign_iters: usize, verify_iters: usize) -> BenchRow {
    let seed = [0x22u8; 32];
    let msg = b"RFC-003 benchmark transaction digest payload";

    let t0 = Instant::now();
    let kp = XmssKeypair::keygen(&seed, height);
    let keygen_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    let pk = kp.pk_bytes();

    let sig = kp.sign(0, msg);
    assert!(XmssKeypair::verify(&pk, msg, &sig, height));

    let t_sign = Instant::now();
    for i in 0..sign_iters {
        let leaf = (i % (1usize << height)) as u32;
        black_box(kp.sign(leaf, black_box(msg)));
    }
    let sign_ms = (t_sign.elapsed().as_secs_f64() * 1_000.0) / sign_iters as f64;

    let peak_heap = measure_verify_peak(|| XmssKeypair::verify(&pk, msg, &sig, height));

    let t_ver = Instant::now();
    for _ in 0..verify_iters {
        assert!(black_box(XmssKeypair::verify(black_box(&pk), black_box(msg), black_box(&sig), height)));
    }
    let verify_ms = (t_ver.elapsed().as_secs_f64() * 1_000.0) / verify_iters as f64;

    BenchRow {
        scheme: "XMSS-style (h=10, 1024 leaves; RFC 8391-inspired, non-KAT)",
        stateful: true,
        pk_bytes: pk.len(),
        sig_bytes: sig.len(),
        keygen_ms,
        sign_ms,
        verify_ms,
        verify_1000_ms: verify_ms * 1_000.0,
        peak_verify_heap_bytes: peak_heap,
        iterations_sign: sign_iters,
        iterations_verify: verify_iters,
    }
}

fn bench_slh_style(sign_iters: usize, verify_iters: usize) -> BenchRow {
    let seed = [0x33u8; 32];
    let msg = b"RFC-003 benchmark transaction digest payload";

    let t0 = Instant::now();
    let kp = SlhStyleKeypair::keygen(&seed);
    let keygen_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    let pk = kp.pk_bytes();

    let sig = kp.sign(msg);
    assert!(SlhStyleKeypair::verify(&pk, msg, &sig));

    let t_sign = Instant::now();
    for _ in 0..sign_iters {
        black_box(kp.sign(black_box(msg)));
    }
    let sign_ms = (t_sign.elapsed().as_secs_f64() * 1_000.0) / sign_iters as f64;

    let peak_heap = measure_verify_peak(|| SlhStyleKeypair::verify(&pk, msg, &sig));

    let t_ver = Instant::now();
    for _ in 0..verify_iters {
        assert!(black_box(SlhStyleKeypair::verify(black_box(&pk), black_box(msg), black_box(&sig))));
    }
    let verify_ms = (t_ver.elapsed().as_secs_f64() * 1_000.0) / verify_iters as f64;

    BenchRow {
        scheme: "Toy-Hypertree (FORS k=14,a=6 + HT h=12,d=2; NOT FIPS 205)",
        stateful: false,
        pk_bytes: pk.len(),
        sig_bytes: sig.len(),
        keygen_ms,
        sign_ms,
        verify_ms,
        verify_1000_ms: verify_ms * 1_000.0,
        peak_verify_heap_bytes: peak_heap,
        iterations_sign: sign_iters,
        iterations_verify: verify_iters,
    }
}

fn main() {
    let rows = vec![
        bench_wots("WOTS+-style (n=32, w=16; RFC 8391-inspired, non-KAT)", 16, 40, 80),
        bench_wots("WOTS+-style (n=32, w=256; RFC 8391-inspired, non-KAT)", 256, 10, 20),
        bench_xmss(10, 40, 80),
        bench_slh_style(5, 40),
    ];

    println!("# RFC-003 Hash-Based Post-Quantum Signature Benchmark (`crates/pq-bench`)");
    println!();
    println!("Reference baseline: Bitcoin ECDSA/Schnorr = 32-33 B pubkey, 64 B signature.");
    println!();
    println!("| Scheme | Stateful | PK (B) | Sig (B) | vs 64B ECDSA | Keygen (ms) | Sign (ms) | Verify (ms) | Verify 1,000 (ms) | Peak Verify Heap (B) |");
    println!("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for r in &rows {
        println!(
            "| {} | {} | {} | {} | {:.1}x | {:.2} | {:.3} | {:.3} | {:.1} | {} |",
            r.scheme,
            if r.stateful { "Yes" } else { "No" },
            r.pk_bytes,
            r.sig_bytes,
            r.sig_bytes as f64 / 64.0,
            r.keygen_ms,
            r.sign_ms,
            r.verify_ms,
            r.verify_1000_ms,
            r.peak_verify_heap_bytes
        );
    }

    println!();
    println!("## JSON Output");
    println!("```json");
    println!("{{");
    println!("  \"crate\": \"pq-bench\",");
    println!("  \"hash_primitive\": \"SHA-256 (clean-room FIPS 180-4, zero external deps)\",");
    println!("  \"arch\": \"{}\",", std::env::consts::ARCH);
    println!("  \"os\": \"{}\",", std::env::consts::OS);
    println!("  \"benchmarks\": [");
    for (idx, r) in rows.iter().enumerate() {
        let comma = if idx + 1 < rows.len() { "," } else { "" };
        println!("    {{");
        println!("      \"scheme\": \"{}\",", r.scheme);
        println!("      \"stateful\": {},", r.stateful);
        println!("      \"pk_bytes\": {},", r.pk_bytes);
        println!("      \"sig_bytes\": {},", r.sig_bytes);
        println!("      \"size_vs_ecdsa_64b\": {:.2},", r.sig_bytes as f64 / 64.0);
        println!("      \"keygen_ms\": {:.3},", r.keygen_ms);
        println!("      \"sign_ms\": {:.4},", r.sign_ms);
        println!("      \"verify_ms\": {:.4},", r.verify_ms);
        println!("      \"verify_1000_ms\": {:.2},", r.verify_1000_ms);
        println!("      \"peak_verify_heap_bytes\": {},", r.peak_verify_heap_bytes);
        println!("      \"iterations_sign\": {},", r.iterations_sign);
        println!("      \"iterations_verify\": {}", r.iterations_verify);
        println!("    }}{comma}");
    }
    println!("  ]");
    println!("}}");
    println!("```");
}
