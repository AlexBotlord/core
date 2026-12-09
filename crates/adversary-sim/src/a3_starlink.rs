//! Adversary A3: Constrained-Link / Starlink LEO / Orbital Compute Orphan-Rate Simulator.
//!
//! Models propagation delay `d` for `B_max = 2 MiB` blocks (~260 `SLH-DSA-128s` transactions)
//! comparing:
//! - **Raw block relay** (`2,097,152 B` full witness broadcast)
//! - **Compact-block relay** (`~10 KB` sketch + 1-RTT miss recovery, assuming 98% mempool overlap)
//!
//! Outputs both the first-order analytical orphan rate `1 - e^(-d / T)` and a deterministic
//! Monte-Carlo Poisson block-arrival simulation (`50,000` blocks per cell) across
//! `T in {60s, 120s, 180s, 300s}`.

/// Network link profile for propagation modeling.
#[derive(Debug, Clone, Copy)]
pub struct LinkProfile {
    pub name: &'static str,
    /// One-way network RTT / hop latency in seconds.
    pub rtt_secs: f64,
    /// Effective sustained relay bandwidth in Mbps.
    pub bandwidth_mbps: f64,
    /// Local verification time for a full 2 MiB PQ block (260 SLH-DSA-128s sigs) in seconds.
    pub verify_secs: f64,
}

/// Output row for an A3 propagation & orphan-rate scenario.
#[derive(Debug, Clone)]
pub struct OrphanRateRow {
    pub link: &'static str,
    pub relay_mode: &'static str,
    pub block_time_secs: u64,
    pub prop_delay_secs: f64,
    pub analytical_orphan_pct: f64,
    pub monte_carlo_orphan_pct: f64,
}

/// Deterministic xorshift64* PRNG (zero external dependencies).
struct Rng64(u64);

impl Rng64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `(0, 1)`.
    fn next_f64(&mut self) -> f64 {
        let v = (self.next_u64() >> 11) as f64;
        (v + 0.5) / ((1u64 << 53) as f64)
    }

    /// Exponential inter-arrival time with mean `mean_secs`.
    fn next_exp(&mut self, mean_secs: f64) -> f64 {
        -mean_secs * self.next_f64().ln()
    }
}

/// Reference link profiles (terrestrial fiber, Starlink LEO, constrained orbital downlink).
pub fn reference_links() -> [LinkProfile; 3] {
    [
        LinkProfile {
            name: "Terrestrial Fiber (500 Mbps, 50ms RTT)",
            rtt_secs: 0.05,
            bandwidth_mbps: 500.0,
            verify_secs: 0.15,
        },
        LinkProfile {
            name: "Starlink LEO (50 Mbps, 150ms RTT)",
            rtt_secs: 0.15,
            bandwidth_mbps: 50.0,
            verify_secs: 0.15,
        },
        LinkProfile {
            name: "Constrained / Orbital Link (5 Mbps, 600ms RTT)",
            rtt_secs: 0.60,
            bandwidth_mbps: 5.0,
            verify_secs: 0.15,
        },
    ]
}

/// Computes effective propagation delay `d` (seconds) for a `2 MiB` block.
///
/// - Raw relay: `0.5 * RTT + (2 MiB * 8) / bandwidth + verify_secs`
/// - Compact relay (10 KB sketch + 2% miss = ~52 KB total, 1.5 RTT): `1.5 * RTT + (52 KB * 8) / bandwidth + verify_secs`
pub fn propagation_delay_secs(link: LinkProfile, compact_relay: bool) -> f64 {
    let payload_bits = if compact_relay {
        52.0 * 1_024.0 * 8.0
    } else {
        2.0 * 1_024.0 * 1_024.0 * 8.0
    };
    let wire_secs = payload_bits / (link.bandwidth_mbps * 1_000_000.0);
    let rtt_hops = if compact_relay { 1.5 } else { 0.5 };
    rtt_hops * link.rtt_secs + wire_secs + link.verify_secs
}

/// Runs analytical + deterministic Monte-Carlo orphan simulation for `(link, compact_relay, block_time_secs)`.
pub fn simulate_orphan_rate(
    link: LinkProfile,
    compact_relay: bool,
    block_time_secs: u64,
    trials: usize,
    seed: u64,
) -> OrphanRateRow {
    let d = propagation_delay_secs(link, compact_relay);
    let t = block_time_secs as f64;
    let analytical = 1.0 - (-d / t).exp();

    let mut rng = Rng64(seed);
    let mut orphans = 0usize;
    for _ in 0..trials {
        let next_arrival = rng.next_exp(t);
        if next_arrival < d {
            orphans += 1;
        }
    }
    let mc = (orphans as f64) / (trials as f64);

    OrphanRateRow {
        link: link.name,
        relay_mode: if compact_relay { "Compact (~52 KB)" } else { "Raw (2 MiB)" },
        block_time_secs,
        prop_delay_secs: d,
        analytical_orphan_pct: analytical * 100.0,
        monte_carlo_orphan_pct: mc * 100.0,
    }
}

/// Runs the full A3 matrix across all 3 link profiles, raw vs. compact relay, and `T in {60, 120, 180, 300}`.
pub fn run_a3_matrix(trials: usize) -> Vec<OrphanRateRow> {
    let mut rows = Vec::new();
    let mut seed = 0xA3_2026_0001u64;
    for link in reference_links() {
        for compact in [false, true] {
            for t in [60u64, 120, 180, 300] {
                seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                rows.push(simulate_orphan_rate(link, compact, t, trials, seed));
            }
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_relay_keeps_starlink_and_orbital_orphan_rates_low_at_120s() {
        let links = reference_links();
        let starlink_compact = simulate_orphan_rate(links[1], true, 120, 50_000, 42);
        let orbital_raw = simulate_orphan_rate(links[2], false, 120, 50_000, 43);
        let orbital_compact = simulate_orphan_rate(links[2], true, 120, 50_000, 44);

        // Starlink compact relay at T=120s stays well under 1% orphan rate.
        assert!(starlink_compact.analytical_orphan_pct < 1.0);
        // Monte-Carlo matches analytical within 0.25 percentage points.
        assert!((starlink_compact.analytical_orphan_pct - starlink_compact.monte_carlo_orphan_pct).abs() < 0.25);
        // Compact relay dramatically cuts constrained/orbital orphan rate vs raw 2 MiB relay.
        assert!(orbital_compact.analytical_orphan_pct < orbital_raw.analytical_orphan_pct * 0.4);
        assert!(orbital_compact.analytical_orphan_pct < 1.5);
    }
}
