//! Frozen `MemoryBoundPow` trait contract defined in `genesis_spec.md` Section 3.

pub use core_types::{Hash32, MIN_POW_WORKING_SET_BYTES};

/// Memory-bandwidth-bound PoW interface (32 GB+ working set; tensor-format-agnostic).
pub trait MemoryBoundPow {
    fn verify_header_pow(&self, header_bytes: &[u8], nonce: u64, target: Hash32) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubPowVerifier;

    impl MemoryBoundPow for StubPowVerifier {
        fn verify_header_pow(&self, header_bytes: &[u8], nonce: u64, target: Hash32) -> bool {
            !header_bytes.is_empty() && (nonce as u8) <= target[0]
        }
    }

    #[test]
    fn pow_trait_contract_compiles_and_executes() {
        let pow = StubPowVerifier;
        assert!(pow.verify_header_pow(b"blockdag-header", 10, [0x7F; 32]));
        assert!(!pow.verify_header_pow(b"", 10, [0x7F; 32]));
    }
}
