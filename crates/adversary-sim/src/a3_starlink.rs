//! Adversary A3: Differential Orphan-Rate Model for Constrained / Starlink / Orbital Miners.
//!
//! Models a small miner with hashrate share `alpha` behind a constrained link `L` competing
//! against a well-connected majority (`1 - alpha`) on terrestrial fiber:
//! - Separates **uplink** (miner publishing a block) from **downlink** (receiving peers' blocks).
//! - Uses realistic `1.5 * RTT` (`inv`/`getdata` + block transfer) for raw `2 MiB` relay and
//!   `1.5 * RTT` (compact sketch + miss fetch) with near-zero `verify_secs` (sig cache hit) for
//!   compact-block relay.
//! - Reports the **differential orphan rate** (`orphan_rate(L) - orphan_rate(majority)`) and a
//!   **mempool overlap sensitivity sweep** (`90%`, `95%`, `98%`, `99.5%`).
//!
//! All link parameters are tagged `[estimate]` inputs pending real network telemetry.

/// Network link profile with separate uplink and downlink capacities (`[estimate]`).
#[derive(Debug, Clone, Copy)]
pub struct LinkProfile {
    pub name: &'static str,
    /// Full network round-trip time (RTT) in seconds (`[estimate]`).
    pub rtt_secs: f64,
    /// Sustained uplink bandwidth in Mbps (bottleneck when publishing a mined block).
    pub uplink_mbps: f64,
    /// Sustained downlink bandwidth in Mbps (bottleneck when downloading a peer's block).
    pub downlink_mbps: f64,
    /// Full-block signature verification latency without mempool cache (260 SLH-DSA-128s sigs).
    pub cold_verify_secs: f64,
    /// Incremental verification latency with compact-block mempool signature cache.
    pub cached_verify_secs: f64,
}

/// Output row for differential orphan-rate analysis.
#[derive(Debug, Clone)]
pub struct DifferentialOrphanRow {
    pub link: &'static str,
    pub relay_mode: &'static str,
    pub mempool_overlap_pct: f64,
    pub block_time_secs: u64,
    pub publish_delay_secs: f64,
    pub majority_delay_secs: f64,
    pub miner_orphan_pct: f64,
    pub majority_orphan_pct: f64,
    /// Structural disadvantage: `miner_orphan_pct - majority_orphan_pct`.
    pub differential_orphan_pct: f64,
}

/// Reference link profiles (`[estimate]`).
pub fn reference_links() -> [LinkProfile; 3] {
    [
        LinkProfile {
            name: "Terrestrial Fiber (500/500 Mbps, 50ms RTT) [est]",
            rtt_secs: 0.05,
            uplink_mbps: 500.0,
            downlink_mbps: 500.0,
            cold_verify_secs: 0.15,
            cached_verify_secs: 0.01,
        },
        LinkProfile {
            name: "Starlink LEO (15 up / 50 down Mbps, 150ms RTT) [est]",
            rtt_secs: 0.15,
            uplink_mbps: 15.0,
            downlink_mbps: 50.0,
            cold_verify_secs: 0.15,
            cached_verify_secs: 0.01,
        },
        LinkProfile {
            name: "Constrained / Orbital (5 up / 10 down Mbps, 600ms RTT) [est]",
            rtt_secs: 0.60,
            uplink_mbps: 5.0,
            downlink_mbps: 10.0,
            cold_verify_secs: 0.15,
            cached_verify_secs: 0.01,
        },
    ]
}

/// Computes block **publishing** propagation delay `d_pub` (seconds) for a `2 MiB` block (~260 txs).
///
/// - Raw relay (`compact = false`): `1.5 * RTT` (`inv`/`getdata` + send) + `(2 MiB * 8) / uplink` + `cold_verify_secs`.
/// - Compact relay (`compact = true`): `1.5 * RTT` (10 KB sketch + missing-tx roundtrip) +
///   `((10 KB + miss_frac * 2 MiB) * 8) / uplink` + `cached_verify_secs + miss_frac * cold_verify_secs`.
pub fn publish_delay_secs(link: LinkProfile, compact_relay: bool, mempool_overlap_pct: f64) -> f64 {
    let block_bytes = 2.0 * 1_024.0 * 1_024.0;
    let miss_frac = ((100.0 - mempool_overlap_pct).clamp(0.0, 100.0)) / 100.0;

    let (payload_bytes, verify_secs) = if compact_relay {
        let sketch_bytes = 10.0 * 1_024.0;
        let miss_bytes = miss_frac * block_bytes;
        (
            sketch_bytes + miss_bytes,
            link.cached_verify_secs + miss_frac * link.cold_verify_secs,
        )
    } else {
        (block_bytes, link.cold_verify_secs)
    };

    let wire_secs = (payload_bytes * 8.0) / (link.uplink_mbps * 1_000_000.0);
    1.5 * link.rtt_secs + wire_secs + verify_secs
}

/// Analytical first-order differential orphan rate for a miner with share `alpha` behind `link`
/// publishing against a well-connected majority (`1 - alpha`) on `majority_link`.
///
/// A block found by the small miner is orphaned if the rest of the network (`rate = (1 - alpha) / T`)
/// finds a competing block before `d_pub(link)` elapses: `P_orphan(L) = 1 - exp(-(1 - alpha) * d_pub / T)`.
pub fn evaluate_differential_orphan(
    link: LinkProfile,
    majority_link: LinkProfile,
    miner_share_alpha: f64,
    compact_relay: bool,
    mempool_overlap_pct: f64,
    block_time_secs: u64,
) -> DifferentialOrphanRow {
    let d_miner = publish_delay_secs(link, compact_relay, mempool_overlap_pct);
    let d_maj = publish_delay_secs(majority_link, compact_relay, mempool_overlap_pct);
    let t = block_time_secs as f64;

    let miner_orphan = 1.0 - (-(1.0 - miner_share_alpha) * d_miner / t).exp();
    let maj_orphan = 1.0 - (-(1.0 - miner_share_alpha) * d_maj / t).exp();

    DifferentialOrphanRow {
        link: link.name,
        relay_mode: if compact_relay { "Compact" } else { "Raw (2 MiB)" },
        mempool_overlap_pct: if compact_relay { mempool_overlap_pct } else { 0.0 },
        block_time_secs,
        publish_delay_secs: d_miner,
        majority_delay_secs: d_maj,
        miner_orphan_pct: miner_orphan * 100.0,
        majority_orphan_pct: maj_orphan * 100.0,
        differential_orphan_pct: (miner_orphan - maj_orphan) * 100.0,
    }
}

/// Runs the A3 differential orphan matrix across `T in {60, 120, 180, 300}` (raw vs compact @ 98% overlap).
pub fn run_a3_matrix() -> Vec<DifferentialOrphanRow> {
    let links = reference_links();
    let majority = links[0];
    let mut rows = Vec::new();
    for link in &links[1..] {
        for compact in [false, true] {
            for t in [60u64, 120, 180, 300] {
                rows.push(evaluate_differential_orphan(*link, majority, 0.01, compact, 98.0, t));
            }
        }
    }
    rows
}

/// Runs a compact-block mempool overlap sensitivity sweep (`90%`, `95%`, `98%`, `99.5%`) at `T = 120 s`.
pub fn run_a3_overlap_sweep() -> Vec<DifferentialOrphanRow> {
    let links = reference_links();
    let majority = links[0];
    let mut rows = Vec::new();
    for link in &links[1..] {
        for overlap in [90.0, 95.0, 98.0, 99.5] {
            rows.push(evaluate_differential_orphan(*link, majority, 0.01, true, overlap, 120));
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differential_orphan_rate_monotonicity_and_boundary_invariants() {
        let links = reference_links();
        let fiber = links[0];
        let starlink = links[1];
        let orbital = links[2];

        // Invariant 1: Differential orphan rate is exactly 0.0 when miner link == majority link.
        let same = evaluate_differential_orphan(fiber, fiber, 0.01, true, 98.0, 120);
        assert_eq!(same.differential_orphan_pct, 0.0);

        // Invariant 2: Slower uplink / higher RTT strictly increases differential orphan rate.
        let sl = evaluate_differential_orphan(starlink, fiber, 0.01, true, 98.0, 120);
        let orb = evaluate_differential_orphan(orbital, fiber, 0.01, true, 98.0, 120);
        assert!(sl.differential_orphan_pct > 0.0);
        assert!(orb.differential_orphan_pct > sl.differential_orphan_pct);

        // Invariant 3: Longer block interval T strictly decreases differential orphan rate.
        let t60 = evaluate_differential_orphan(starlink, fiber, 0.01, true, 98.0, 60);
        let t120 = evaluate_differential_orphan(starlink, fiber, 0.01, true, 98.0, 120);
        let t300 = evaluate_differential_orphan(starlink, fiber, 0.01, true, 98.0, 300);
        assert!(t60.differential_orphan_pct > t120.differential_orphan_pct);
        assert!(t120.differential_orphan_pct > t300.differential_orphan_pct);

        // Invariant 4: Higher mempool overlap strictly reduces compact-relay publish delay and orphan rate.
        let ov90 = evaluate_differential_orphan(orbital, fiber, 0.01, true, 90.0, 120);
        let ov98 = evaluate_differential_orphan(orbital, fiber, 0.01, true, 98.0, 120);
        let ov995 = evaluate_differential_orphan(orbital, fiber, 0.01, true, 99.5, 120);
        assert!(ov90.publish_delay_secs > ov98.publish_delay_secs);
        assert!(ov98.publish_delay_secs > ov995.publish_delay_secs);
        assert!(ov90.differential_orphan_pct > ov98.differential_orphan_pct);
        assert!(ov98.differential_orphan_pct > ov995.differential_orphan_pct);
    }
}
