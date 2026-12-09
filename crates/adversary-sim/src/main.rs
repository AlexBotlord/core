//! Reproducible CLI runner for Adversary Harnesses A1, A2, and A3 (`ARCHITECTURE.md` §2 & §5).

#![forbid(unsafe_code)]

use adversary_sim::{a1_rental, a2_partition, a3_starlink};

fn main() {
    println!("# Post-Quantum Reserve — Adversary Simulation Report (`crates/adversary-sim`)");
    println!();

    println!("## A1: Rented General-Purpose Compute vs. Dedicated ASIC 51% Attack Cost (`T = 120 s`, `$0.05/kWh`)");
    println!();
    println!("| Network | Hardware Profile | Units (51%) | 6-Block OPEX | 1h OPEX | 24h OPEX | Sunk CAPEX | Total 1h At-Risk |");
    println!("| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |");
    for r in a1_rental::run_a1_matrix(120.0, 0.05) {
        println!(
            "| {:.0} MW | {} | {:.0} | ${:.0} | ${:.0} | ${:.0} | ${:.0} | ${:.0} |",
            r.network_mw,
            r.profile,
            r.units_for_51pct,
            r.six_block_opex_usd,
            r.one_hour_opex_usd,
            r.day_opex_usd,
            r.sunk_capex_usd,
            r.total_1h_at_risk_usd
        );
    }

    println!();
    println!("## A2: Geopolitical / Grid Partition Recovery (256-bit ASERT-2d vs. Fixed 2,016-Block Epoch)");
    println!();
    println!("| Drop | Algorithm | Initial Stall (s) | Hours to <=1.1x T | Blocks to Recover | 7-Day Blocks |");
    println!("| ---: | --- | ---: | ---: | ---: | ---: |");
    for r in a2_partition::run_a2_matrix() {
        println!(
            "| {}% | {} | {:.1} | {:.1} | {} | {} |",
            r.drop_pct,
            r.algorithm,
            r.initial_stall_block_secs,
            r.hours_to_within_10pct_of_target,
            r.blocks_to_within_10pct_of_target,
            r.blocks_produced_in_7_days
        );
    }

    println!();
    println!("## A3: Constrained-Link / Starlink / Orbital Orphan Rates (`B_max = 2 MiB`, 50,000 Monte-Carlo Trials)");
    println!();
    println!("| Link Profile | Relay Mode | T (s) | Delay d (s) | Analytical Orphan % | Monte-Carlo Orphan % |");
    println!("| --- | --- | ---: | ---: | ---: | ---: |");
    for r in a3_starlink::run_a3_matrix(50_000) {
        println!(
            "| {} | {} | {} | {:.3} | {:.3}% | {:.3}% |",
            r.link,
            r.relay_mode,
            r.block_time_secs,
            r.prop_delay_secs,
            r.analytical_orphan_pct,
            r.monte_carlo_orphan_pct
        );
    }
}
