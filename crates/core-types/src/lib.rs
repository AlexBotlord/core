//! Frozen core primitive types and error contracts defined in `genesis_spec.md` Section 3.

pub type Hash32 = [u8; 32];
pub type EpochId = u64;

/// Deterministic 10-second epoch duration (`genesis_spec.md` Section 2.2).
pub const EPOCH_DURATION_SECS: u64 = 10;

/// Strict local verification latency SLA in milliseconds (`genesis_spec.md` Section 1.6 & 2.2).
pub const MAX_EPOCH_VERIFY_MS: u64 = 50;

/// Fixed 20% (2,000 bps) L1 block capacity reserved for L2 state-channel disputes (`genesis_spec.md` Section 2.3).
pub const DISPUTE_LANE_RESERVED_BPS: u16 = 2_000;

/// Minimum 32 GiB HBM/DRAM working-set footprint for PoW (`genesis_spec.md` Section 1.5).
pub const MIN_POW_WORKING_SET_BYTES: u64 = 32 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    VerificationTimeout,
    InvalidStarkProof,
    InvalidAccumulatorWitness,
    DisputeLaneOverflow,
    LicenseViolation,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_constants_match_genesis_spec() {
        assert_eq!(core::mem::size_of::<Hash32>(), 32);
        assert_eq!(EPOCH_DURATION_SECS, 10);
        assert_eq!(MAX_EPOCH_VERIFY_MS, 50);
        assert_eq!(DISPUTE_LANE_RESERVED_BPS, 2_000);
        assert_eq!(MIN_POW_WORKING_SET_BYTES, 34_359_738_368);
    }

    #[test]
    fn spec_error_variants_eq_and_clone() {
        let err = SpecError::VerificationTimeout;
        assert_eq!(err.clone(), SpecError::VerificationTimeout);
        assert_ne!(err, SpecError::InvalidStarkProof);
    }
}
