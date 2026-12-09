//! Generic binary Merkle inclusion verifier mirroring `lean/monetary-invariants/MonetaryInvariants/MerkleSpec.lean`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProofStep {
    pub dir: Direction,
    pub sibling: u64,
}

/// Recomputes the Merkle root from a leaf digest and bottom-up proof steps using compression function `hash`.
pub fn compute_root<F>(hash: F, leaf: u64, proof: &[ProofStep]) -> u64
where
    F: Fn(u64, u64) -> u64,
{
    let mut cur = leaf;
    for step in proof {
        cur = match step.dir {
            Direction::Left => hash(cur, step.sibling),
            Direction::Right => hash(step.sibling, cur),
        };
    }
    cur
}

/// Verifies whether `(leaf, proof)` authenticates against `expected_root`.
pub fn verify_merkle_proof<F>(hash: F, leaf: u64, proof: &[ProofStep], expected_root: u64) -> bool
where
    F: Fn(u64, u64) -> u64,
{
    compute_root(hash, leaf, proof) == expected_root
}

/// Deterministic 64-bit mixing compression function matching `ExportVectors.lean` for cross-language vector verification.
/// NOTE: For differential Lean <-> Rust testing only; NOT a cryptographic hash function.
pub fn test_mix_hash(a: u64, b: u64) -> u64 {
    a.wrapping_mul(6364136223846793005)
        .wrapping_add(b.wrapping_mul(1442695040888963407))
        .wrapping_add(1)
}
