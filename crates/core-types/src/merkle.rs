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

/// Verifies whether `(leaf, proof)` authenticates against `expected_root` under the abstract
/// `MerkleSpec.lean` model.
///
/// **WARNING:** This abstract verifier mirrors `MerkleSpec.lean` (for differential vector tests
/// only) and performs neither leaf/node domain separation nor tree-depth checks. Consensus code
/// MUST use [`verify_domain_merkle_proof`].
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

/// Domain separation prefix for leaf digests (`0x00 || leaf_bytes`).
pub const LEAF_DOMAIN_TAG: u8 = 0x00;

/// Domain separation prefix for internal Merkle nodes (`0x01 || left || right`).
pub const NODE_DOMAIN_TAG: u8 = 0x01;

/// Exact binary Merkle tree depth `ceil(log2(leaf_count))` for a non-empty tree (`None` if `leaf_count == 0`).
///
/// Single-leaf trees (`leaf_count == 1`) have depth `0`.
#[inline]
pub const fn expected_merkle_depth(leaf_count: u64) -> Option<usize> {
    if leaf_count == 0 {
        None
    } else if leaf_count == 1 {
        Some(0)
    } else {
        Some((64 - (leaf_count - 1).leading_zeros()) as usize)
    }
}

/// Computes a domain-separated internal node hash `H(NODE_DOMAIN_TAG || left || right)`.
#[inline]
pub fn hash_internal_node<H>(hash_domain: &H, left: &[u8; 32], right: &[u8; 32]) -> [u8; 32]
where
    H: Fn(u8, &[u8]) -> [u8; 32],
{
    let mut buf = [0u8; 64];
    buf[..32].copy_from_slice(left);
    buf[32..].copy_from_slice(right);
    hash_domain(NODE_DOMAIN_TAG, &buf)
}

/// Production-grade domain-separated, depth-checked Merkle inclusion verifier (fixes PR #46).
///
/// Security properties:
/// 1. Distinct `0x00` leaf / `0x01` internal-node domain tags prevent internal nodes from
///    verifying as leaves (second-preimage forgery).
/// 2. Enforces `proof.len() == expected_merkle_depth(leaf_count)` and `leaf_index < leaf_count`:
///    preserves valid single-leaf trees (`leaf_count == 1`, empty proof), rejects empty/truncated
///    proofs for multi-leaf trees, and blocks CVE-2012-2459 duplicate-leaf ambiguity.
pub fn verify_domain_merkle_proof<H>(
    hash_domain: H,
    leaf_bytes: &[u8],
    leaf_index: u64,
    leaf_count: u64,
    proof: &[[u8; 32]],
    expected_root: &[u8; 32],
) -> bool
where
    H: Fn(u8, &[u8]) -> [u8; 32],
{
    let Some(depth) = expected_merkle_depth(leaf_count) else {
        return false;
    };
    if leaf_index >= leaf_count || proof.len() != depth {
        return false;
    }

    let mut cur = hash_domain(LEAF_DOMAIN_TAG, leaf_bytes);
    let mut idx = leaf_index;
    for sibling in proof {
        cur = if (idx & 1) == 0 {
            hash_internal_node(&hash_domain, &cur, sibling)
        } else {
            hash_internal_node(&hash_domain, sibling, &cur)
        };
        idx >>= 1;
    }
    cur == *expected_root
}

#[cfg(test)]
mod domain_tests {
    use super::*;

    /// Simple deterministic 32-byte domain-separated mixer for unit tests (not cryptographic).
    fn test_domain_hash32(tag: u8, data: &[u8]) -> [u8; 32] {
        let mut state = [0u64; 4];
        state[0] = (tag as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (data.len() as u64);
        for (i, &b) in data.iter().enumerate() {
            let lane = i & 3;
            state[lane] = state[lane]
                .rotate_left(13)
                .wrapping_mul(6364136223846793005)
                .wrapping_add((b as u64).wrapping_add(i as u64));
        }
        let mut out = [0u8; 32];
        for (i, word) in state.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    #[test]
    fn domain_merkle_accepts_single_leaf_and_rejects_second_preimage_and_empty_multi_leaf() {
        // 1. Valid single-leaf tree (depth 0, empty proof)
        let single_leaf = b"tx0";
        let single_root = test_domain_hash32(LEAF_DOMAIN_TAG, single_leaf);
        assert!(verify_domain_merkle_proof(
            test_domain_hash32,
            single_leaf,
            0,
            1,
            &[],
            &single_root
        ));
        assert!(!verify_domain_merkle_proof(
            test_domain_hash32,
            single_leaf,
            0,
            0,
            &[],
            &single_root
        ));

        // 2. 4-leaf tree (depth 2)
        let l0 = test_domain_hash32(LEAF_DOMAIN_TAG, b"tx0");
        let l1 = test_domain_hash32(LEAF_DOMAIN_TAG, b"tx1");
        let l2 = test_domain_hash32(LEAF_DOMAIN_TAG, b"tx2");
        let l3 = test_domain_hash32(LEAF_DOMAIN_TAG, b"tx3");
        let n01 = hash_internal_node(&test_domain_hash32, &l0, &l1);
        let n23 = hash_internal_node(&test_domain_hash32, &l2, &l3);
        let root = hash_internal_node(&test_domain_hash32, &n01, &n23);

        assert!(verify_domain_merkle_proof(
            test_domain_hash32,
            b"tx0",
            0,
            4,
            &[l1, n23],
            &root
        ));
        assert!(verify_domain_merkle_proof(
            test_domain_hash32,
            b"tx3",
            3,
            4,
            &[l2, n01],
            &root
        ));

        // 3. Reject internal-node second-preimage forgery (PR #46):
        // presenting (l0 || l1) as leaf with 1-step proof [n23] MUST fail.
        let mut forged_leaf = [0u8; 64];
        forged_leaf[..32].copy_from_slice(&l0);
        forged_leaf[32..].copy_from_slice(&l1);
        assert!(!verify_domain_merkle_proof(
            test_domain_hash32,
            &forged_leaf,
            0,
            4,
            &[n23],
            &root
        ));
        // Even if attacker lies about leaf_count=2, domain tag 0x00 != 0x01 blocks it!
        assert!(!verify_domain_merkle_proof(
            test_domain_hash32,
            &forged_leaf,
            0,
            2,
            &[n23],
            &root
        ));

        // 4. Reject empty proof against multi-leaf root (PR #46)
        assert!(!verify_domain_merkle_proof(
            test_domain_hash32,
            &root,
            0,
            4,
            &[],
            &root
        ));

        // 5. Reject out-of-range leaf_index
        assert!(!verify_domain_merkle_proof(
            test_domain_hash32,
            b"tx0",
            4,
            4,
            &[l1, n23],
            &root
        ));
    }
}
