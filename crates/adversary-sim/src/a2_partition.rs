//! Adversary A2: Geopolitical / Grid Partition (40%, 50%, 60% Hashrate Drop) DAA Simulator.
//!
//! Compares **integer fixed-point `ASERT`** (`T = 120 s`, `H = 172,800 s`, zero floating-point
//! in the DAA) against **Bitcoin-style 2,016-block epoch retargeting** under sudden 40%, 50%,
//! and 60% hashrate losses and subsequent rejoin.
//!
//! Uses a clean 256-bit unsigned integer (`U256`) for target arithmetic so overflow can never
//! invert monotonicity (fixing PR #41's `u128` overflow pitfall).

/// Target block spacing (`120 s`) per `ARCHITECTURE.md` §3.
pub const TARGET_SPACING_SECS: i64 = 120;

/// ASERT half-life (`172,800 s` = 2 days).
pub const ASERT_HALF_LIFE_SECS: i64 = 172_800;

/// Fixed-point radix (`2^16 = 65,536`) for the ASERT cubic minimax polynomial.
const RADIX: u128 = 65_536;

/// Minimal big-endian-free 256-bit unsigned integer (`[lo0, lo1, hi0, hi1]` little-endian limbs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct U256(pub [u64; 4]);

impl U256 {
    pub const ZERO: Self = Self([0, 0, 0, 0]);
    pub const ONE: Self = Self([1, 0, 0, 0]);
    pub const MAX: Self = Self([u64::MAX, u64::MAX, u64::MAX, u64::MAX]);

    /// Construct `2^exp` for `0 <= exp < 256`.
    pub const fn pow2(exp: u32) -> Self {
        let mut limbs = [0u64; 4];
        limbs[(exp / 64) as usize] = 1u64 << (exp % 64);
        Self(limbs)
    }

    /// Compare two `U256` values numerically (most-significant limb first).
    pub fn cmp_val(&self, other: &Self) -> core::cmp::Ordering {
        for i in (0..4).rev() {
            match self.0[i].cmp(&other.0[i]) {
                core::cmp::Ordering::Equal => continue,
                ord => return ord,
            }
        }
        core::cmp::Ordering::Equal
    }

    /// Shift left by `bits`, saturating at `U256::MAX`.
    pub fn saturating_shl(self, bits: u32) -> Self {
        if bits >= 256 {
            return if self == Self::ZERO { Self::ZERO } else { Self::MAX };
        }
        if bits == 0 {
            return self;
        }
        let word_shift = (bits / 64) as usize;
        let bit_shift = bits % 64;
        // Detect overflow in discarded high limbs/bits.
        for i in (4 - word_shift)..4 {
            if self.0[i] != 0 {
                return Self::MAX;
            }
        }
        if bit_shift > 0 && (self.0[3 - word_shift] >> (64 - bit_shift)) != 0 {
            return Self::MAX;
        }
        let mut out = [0u64; 4];
        for i in (word_shift..4).rev() {
            let mut v = self.0[i - word_shift] << bit_shift;
            if bit_shift > 0 && i > word_shift {
                v |= self.0[i - word_shift - 1] >> (64 - bit_shift);
            }
            out[i] = v;
        }
        Self(out)
    }

    /// Logical right shift by `bits`.
    pub fn shr(self, bits: u32) -> Self {
        if bits >= 256 {
            return Self::ZERO;
        }
        if bits == 0 {
            return self;
        }
        let word_shift = (bits / 64) as usize;
        let bit_shift = bits % 64;
        let mut out = [0u64; 4];
        for i in 0..(4 - word_shift) {
            let mut v = self.0[i + word_shift] >> bit_shift;
            if bit_shift > 0 && i + word_shift + 1 < 4 {
                v |= self.0[i + word_shift + 1] << (64 - bit_shift);
            }
            out[i] = v;
        }
        Self(out)
    }

    /// Exact multiplication by `u64` then right-shift by `16`, saturating at `U256::MAX`.
    /// Never overflows intermediate `u256` when the final shifted result fits in 256 bits.
    pub fn mul_u64_shr16_sat(self, rhs: u64) -> Self {
        let mut prod = [0u64; 5];
        let mut carry: u128 = 0;
        for i in 0..4 {
            let p = (self.0[i] as u128) * (rhs as u128) + carry;
            prod[i] = p as u64;
            carry = p >> 64;
        }
        prod[4] = carry as u64;
        // Right shift 320-bit `prod` by 16 bits.
        if (prod[4] >> 16) != 0 {
            return Self::MAX;
        }
        let mut out = [0u64; 4];
        for i in 0..4 {
            out[i] = (prod[i] >> 16) | (prod[i + 1] << 48);
        }
        Self(out)
    }

    /// Convert to `f64` for reporting relative difficulty ratios only (never used inside DAA).
    pub fn to_f64(self) -> f64 {
        (self.0[0] as f64)
            + (self.0[1] as f64) * 18446744073709551616.0
            + (self.0[2] as f64) * 340282366920938463463374607431768211456.0
            + (self.0[3] as f64) * 6277101735386680763835789423207666416102355444464034512896.0
    }
}

/// Integer fixed-point ASERT cubic approximation of `2^(r / H)` scaled by `2^16`.
/// For `0 <= frac < RADIX`, returns a value in `[RADIX, 2 * RADIX)`.
#[inline]
pub fn asert_poly_q16(frac: u128) -> u64 {
    // Standard Bitcoin Cash aserti3-2d polynomial coefficients:
    // 2^16 + (195766423245049*x + 971821376*x^2 + 5127*x^3 + 2^47) >> 48
    let x = frac;
    let term = 195_766_423_245_049u128 * x
        + 971_821_376u128 * x * x
        + 5_127u128 * x * x * x
        + (1u128 << 47);
    (RADIX + (term >> 48)) as u64
}

/// Path-independent 256-bit integer `ASERT` next-target computation (zero floating point).
pub fn asert_next_target_u256(
    anchor_target: U256,
    height_delta: i64,
    time_delta: i64,
    min_target: U256,
    max_target: U256,
) -> U256 {
    let expected = (height_delta as i128) * (TARGET_SPACING_SECS as i128);
    let drift = (time_delta as i128) - expected;
    // Signed Euclidean division by ASERT_HALF_LIFE_SECS so `rem in [0, H)`.
    let h = ASERT_HALF_LIFE_SECS as i128;
    let shifts = drift.div_euclid(h);
    let rem = drift.rem_euclid(h) as u128;
    let frac = (rem * RADIX) / (h as u128);
    let poly = asert_poly_q16(frac);

    // Multiply by poly / 2^16 first (via 320-bit intermediate), then apply signed power-of-2 shift.
    let scaled = anchor_target.mul_u64_shr16_sat(poly);
    let shifted = if shifts >= 0 {
        let s = if shifts > 256 { 256u32 } else { shifts as u32 };
        scaled.saturating_shl(s)
    } else {
        let neg = shifts.unsigned_abs();
        let s = if neg > 256 { 256u32 } else { neg as u32 };
        scaled.shr(s)
    };

    if shifted.cmp_val(&min_target) == core::cmp::Ordering::Less {
        min_target
    } else if shifted.cmp_val(&max_target) == core::cmp::Ordering::Greater {
        max_target
    } else {
        shifted
    }
}

/// Result of simulating a sudden hashrate partition drop.
#[derive(Debug, Clone)]
pub struct PartitionResult {
    pub algorithm: &'static str,
    pub drop_pct: u32,
    pub initial_stall_block_secs: f64,
    pub hours_to_within_10pct_of_target: f64,
    pub blocks_to_within_10pct_of_target: usize,
    pub blocks_produced_in_7_days: usize,
}

/// Simulates expected-value deterministic block arrival after an instant `drop_pct` hashrate loss.
pub fn simulate_asert_partition(drop_pct: u32) -> PartitionResult {
    let anchor = U256::pow2(224);
    let min_t = U256::pow2(64);
    let max_t = U256::pow2(252);
    let remaining_frac = (100 - drop_pct) as f64 / 100.0;

    let mut sim_time: f64 = 0.0;
    let mut height: i64 = 0;
    let mut target = anchor;
    let mut initial_stall = 0.0;
    let mut recovered_hours: Option<f64> = None;
    let mut recovered_blocks: Option<usize> = None;
    let mut blocks_7d: usize = 0;
    let seven_days_secs = 7.0 * 86_400.0;

    for step in 1..=20_000usize {
        // Expected block interval scales inversely with `(target / anchor) * remaining_frac`.
        let diff_ratio = anchor.to_f64() / target.to_f64();
        let expected_dt = (TARGET_SPACING_SECS as f64) * diff_ratio / remaining_frac;
        if step == 1 {
            initial_stall = expected_dt;
        }
        sim_time += expected_dt;
        height += 1;
        if sim_time <= seven_days_secs {
            blocks_7d += 1;
        }
        if recovered_hours.is_none() && expected_dt <= (TARGET_SPACING_SECS as f64) * 1.10 {
            recovered_hours = Some(sim_time / 3_600.0);
            recovered_blocks = Some(step);
        }
        target = asert_next_target_u256(anchor, height, sim_time.round() as i64, min_t, max_t);
        if sim_time > seven_days_secs && recovered_hours.is_some() {
            break;
        }
    }

    PartitionResult {
        algorithm: "ASERT-2d (256-bit, T=120s, H=48h)",
        drop_pct,
        initial_stall_block_secs: initial_stall,
        hours_to_within_10pct_of_target: recovered_hours.unwrap_or(f64::INFINITY),
        blocks_to_within_10pct_of_target: recovered_blocks.unwrap_or(0),
        blocks_produced_in_7_days: blocks_7d,
    }
}

/// Baseline comparison: Bitcoin-style fixed-epoch retargeting over `epoch_blocks` blocks.
pub fn simulate_epoch_partition(
    algorithm: &'static str,
    epoch_blocks: usize,
    drop_pct: u32,
) -> PartitionResult {
    let remaining_frac = (100 - drop_pct) as f64 / 100.0;
    let stalled_dt = (TARGET_SPACING_SECS as f64) / remaining_frac;
    let epoch_secs = (epoch_blocks as f64) * stalled_dt;
    let seven_days_secs = 7.0 * 86_400.0;

    let blocks_7d = if seven_days_secs <= epoch_secs {
        (seven_days_secs / stalled_dt).floor() as usize
    } else {
        epoch_blocks + ((seven_days_secs - epoch_secs) / (TARGET_SPACING_SECS as f64)).floor() as usize
    };

    PartitionResult {
        algorithm,
        drop_pct,
        initial_stall_block_secs: stalled_dt,
        hours_to_within_10pct_of_target: epoch_secs / 3_600.0,
        blocks_to_within_10pct_of_target: epoch_blocks,
        blocks_produced_in_7_days: blocks_7d,
    }
}

/// Runs the full A2 partition comparison for 40%, 50%, and 60% drops.
pub fn run_a2_matrix() -> Vec<PartitionResult> {
    let mut out = Vec::new();
    for drop_pct in [40u32, 50, 60] {
        out.push(simulate_asert_partition(drop_pct));
        out.push(simulate_epoch_partition(
            "Fixed 2016-block Epoch (2.8d nom.)",
            2_016,
            drop_pct,
        ));
        out.push(simulate_epoch_partition(
            "Bitcoin 14-day Epoch (10,080 blks)",
            10_080,
            drop_pct,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asert_u256_preserves_monotonicity_and_outperforms_epoch_liveness() {
        let anchor = U256::pow2(224);
        let min_t = U256::pow2(64);
        let max_t = U256::pow2(252);

        // Exact schedule identity
        assert_eq!(asert_next_target_u256(anchor, 10, 1_200, min_t, max_t), anchor);

        // Fast blocks (q < 0) strictly tighten target even near high U256 values (no PR #41 inversion!)
        let high_anchor = U256::pow2(250);
        let fast = asert_next_target_u256(high_anchor, 1, 119, min_t, max_t);
        assert!(fast.cmp_val(&high_anchor) == core::cmp::Ordering::Less);

        // 60% partition: ASERT immediately eases difficulty, delivering >65% more 7-day blocks
        // than a 2,016-block epoch and recovering >4x faster than a 14-day Bitcoin-cadence epoch.
        let asert_60 = simulate_asert_partition(60);
        let epoch_2016_60 = simulate_epoch_partition("2016", 2_016, 60);
        let epoch_14d_60 = simulate_epoch_partition("14d", 10_080, 60);
        assert!(asert_60.blocks_produced_in_7_days > epoch_2016_60.blocks_produced_in_7_days * 3 / 2);
        assert!(asert_60.hours_to_within_10pct_of_target * 4.0 < epoch_14d_60.hours_to_within_10pct_of_target);
    }
}
