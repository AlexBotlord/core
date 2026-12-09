//! Frozen `ErasureGossip` trait contract defined in `genesis_spec.md` Section 3.

pub use core_types::SpecError;

/// Erasure-coded UDP chunk propagation interface (clean-room RaptorCast pattern).
pub trait ErasureGossip {
    fn encode_chunks(&self, payload: &[u8], parity_ratio_bps: u16) -> Vec<Vec<u8>>;
    fn reconstruct_payload(&self, chunks: &[(usize, Vec<u8>)]) -> Result<Vec<u8>, SpecError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct IdentityChunkGossip;

    impl ErasureGossip for IdentityChunkGossip {
        fn encode_chunks(&self, payload: &[u8], _parity_ratio_bps: u16) -> Vec<Vec<u8>> {
            payload.chunks(4).map(|c| c.to_vec()).collect()
        }

        fn reconstruct_payload(&self, chunks: &[(usize, Vec<u8>)]) -> Result<Vec<u8>, SpecError> {
            let mut ordered = chunks.to_vec();
            ordered.sort_by_key(|(idx, _)| *idx);
            let mut out = Vec::new();
            for (_, data) in ordered {
                out.extend_from_slice(&data);
            }
            Ok(out)
        }
    }

    #[test]
    fn erasure_gossip_roundtrip_contract() {
        let gossip = IdentityChunkGossip;
        let payload = b"mersenne-blockdag-epoch";
        let encoded = gossip.encode_chunks(payload, 2_500);
        let indexed: Vec<(usize, Vec<u8>)> = encoded.into_iter().enumerate().collect();
        let reconstructed = gossip.reconstruct_payload(&indexed).unwrap();
        assert_eq!(reconstructed, payload);
    }
}
