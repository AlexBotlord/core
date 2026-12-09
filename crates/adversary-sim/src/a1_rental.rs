//! Adversary A1: Rented General-Purpose Compute vs. Dedicated-ASIC 51% Attack Cost Model.
//!
//! Models the attacker's capital-at-risk (CAPEX) and rental/electricity (OPEX) for 6-block,
//! 1-hour, and 24-hour 51% attacks across network power scales (1 MW, 10 MW, 100 MW),
//! explicitly separating the **cold-start GPU/FPGA window** from **mature dedicated ASICs**.
//!
//! All hardware parameters are explicit inputs (not hidden constants) so reviewers can
//! challenge or substitute alternative market quotes directly.

/// Hardware class parameters for SHA3-256 / Keccak-f[1600] PoW mining.
#[derive(Debug, Clone, Copy)]
pub struct HardwareProfile {
    /// Human-readable hardware profile name.
    pub name: &'static str,
    /// Sustained SHA3-256 hashrate per unit in GH/s.
    pub gh_per_sec: f64,
    /// Wall power draw per unit in Watts.
    pub watts: f64,
    /// Cloud / marketplace spot rental price in USD/hour (None if dedicated non-rentable ASIC).
    pub spot_rental_usd_per_hr: Option<f64>,
    /// Purchase price per unit in USD (sunk CAPEX if single-purpose ASIC).
    pub unit_capex_usd: f64,
    /// True if hardware is single-purpose (CAPEX becomes stranded if attack destroys coin value).
    pub sunk_capex: bool,
}

/// Output row for a 51% attack cost scenario.
#[derive(Debug, Clone)]
pub struct AttackCostRow {
    pub network_mw: f64,
    pub profile: &'static str,
    pub units_for_51pct: f64,
    pub six_block_opex_usd: f64,
    pub one_hour_opex_usd: f64,
    pub day_opex_usd: f64,
    pub sunk_capex_usd: f64,
    pub total_1h_at_risk_usd: f64,
    pub capex_to_1h_opex_ratio: f64,
}

/// Baseline 2026 reference profiles (explicitly documented estimates for SHA3-256 / Keccak).
///
/// - `GPU (RTX 4090 / cloud spot)`: ~2.5 GH/s Keccak, 350 W, ~$0.40/hr Vast.ai/RunPod spot.
/// - `AI Datacenter GPU (H100/B200 spot)`: ~4.5 GH/s Keccak (Tensor Cores idle), 700 W, ~$2.00/hr spot.
/// - `FPGA (Xilinx VU13P / cloud)`: ~18 GH/s Keccak, 225 W, ~$1.50/hr spot.
/// - `Dedicated 7nm Keccak ASIC`: ~150 GH/s Keccak, 300 W (500 MH/J), ~$1,200/unit sunk CAPEX.
pub fn reference_profiles() -> [HardwareProfile; 4] {
    [
        HardwareProfile {
            name: "Consumer GPU (RTX 4090 spot)",
            gh_per_sec: 2.5,
            watts: 350.0,
            spot_rental_usd_per_hr: Some(0.40),
            unit_capex_usd: 1_800.0,
            sunk_capex: false,
        },
        HardwareProfile {
            name: "AI Datacenter GPU (H100/B200 spot)",
            gh_per_sec: 4.5,
            watts: 700.0,
            spot_rental_usd_per_hr: Some(2.00),
            unit_capex_usd: 30_000.0,
            sunk_capex: false,
        },
        HardwareProfile {
            name: "FPGA (VU13P-class spot)",
            gh_per_sec: 18.0,
            watts: 225.0,
            spot_rental_usd_per_hr: Some(1.50),
            unit_capex_usd: 5_000.0,
            sunk_capex: false,
        },
        HardwareProfile {
            name: "Dedicated 7nm Keccak ASIC",
            gh_per_sec: 150.0,
            watts: 300.0,
            spot_rental_usd_per_hr: None,
            unit_capex_usd: 1_200.0,
            sunk_capex: true,
        },
    ]
}

/// Evaluates 51% attack cost for a network consuming `network_mw` of power on `profile`.
///
/// `block_time_secs`: target block interval (e.g. `120.0` s -> 6 blocks = `0.2` hours).
/// `industrial_usd_per_kwh`: electricity cost for owned ASICs (e.g. `$0.05/kWh`).
pub fn evaluate_attack_cost(
    network_mw: f64,
    profile: HardwareProfile,
    block_time_secs: f64,
    industrial_usd_per_kwh: f64,
) -> AttackCostRow {
    // 51% attack requires matching 100% of honest hashrate (slightly > 100% of honest fleet).
    let network_watts = network_mw * 1_000_000.0;
    let units_for_51pct = network_watts / profile.watts;

    let hourly_opex_per_unit = match profile.spot_rental_usd_per_hr {
        Some(rental) => rental,
        None => (profile.watts / 1_000.0) * industrial_usd_per_kwh,
    };

    let one_hour_opex_usd = units_for_51pct * hourly_opex_per_unit;
    let six_block_hours = (6.0 * block_time_secs) / 3_600.0;
    let six_block_opex_usd = one_hour_opex_usd * six_block_hours;
    let day_opex_usd = one_hour_opex_usd * 24.0;
    let sunk_capex_usd = if profile.sunk_capex {
        units_for_51pct * profile.unit_capex_usd
    } else {
        0.0
    };
    let total_1h_at_risk_usd = sunk_capex_usd + one_hour_opex_usd;
    let capex_to_1h_opex_ratio = if one_hour_opex_usd > 0.0 {
        sunk_capex_usd / one_hour_opex_usd
    } else {
        0.0
    };

    AttackCostRow {
        network_mw,
        profile: profile.name,
        units_for_51pct,
        six_block_opex_usd,
        one_hour_opex_usd,
        day_opex_usd,
        sunk_capex_usd,
        total_1h_at_risk_usd,
        capex_to_1h_opex_ratio,
    }
}

/// Runs the full A1 matrix across 1 MW, 10 MW, and 100 MW network scales.
pub fn run_a1_matrix(block_time_secs: f64, industrial_usd_per_kwh: f64) -> Vec<AttackCostRow> {
    let profiles = reference_profiles();
    let mut rows = Vec::new();
    for mw in [1.0, 10.0, 100.0] {
        for p in profiles {
            rows.push(evaluate_attack_cost(mw, p, block_time_secs, industrial_usd_per_kwh));
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedicated_asic_has_orders_of_magnitude_higher_1h_capital_at_risk() {
        let profiles = reference_profiles();
        let gpu = evaluate_attack_cost(10.0, profiles[0], 120.0, 0.05);
        let asic = evaluate_attack_cost(10.0, profiles[3], 120.0, 0.05);

        assert_eq!(gpu.sunk_capex_usd, 0.0);
        assert!(asic.sunk_capex_usd > 30_000_000.0);
        // Dedicated ASIC puts > 3,000x more capital at risk for a 1-hour attack than spot GPUs.
        assert!(asic.total_1h_at_risk_usd / gpu.total_1h_at_risk_usd > 3_000.0);
        // Cold-start warning: 1 MW GPU 6-block rental is very cheap (< $300).
        let cold_1mw = evaluate_attack_cost(1.0, profiles[0], 120.0, 0.05);
        assert!(cold_1mw.six_block_opex_usd < 300.0);
    }
}
