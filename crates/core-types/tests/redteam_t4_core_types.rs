//! Regression tests ported from PR #46 (T4 executable red-team break by @lihaoxi).
//!
//! The original proofs of concept asserted the vulnerable behaviour on `main`. Here they assert
//! the fix, and run in both `cargo test` and `cargo test --release` (CI gate G3).

use core_types::merkle::{
    domain_merkle_proof, domain_merkle_root, hash_internal_node, test_mix_hash,
    verify_domain_merkle_proof, verify_merkle_proof, Direction, ProofStep, LEAF_DOMAIN_TAG,
};
use core_types::mersenne31::{add, inv, mul, neg, sub, P, P_U64};

/// Deterministic, non-cryptographic `H(tag || data)` stand-in for tests only
/// (4 lanes of std SipHash over `lane || tag || data`).
fn h32(tag: u8, data: &[u8]) -> [u8; 32] {
    use std::hash::{DefaultHasher, Hasher};
    let mut out = [0u8; 32];
    for lane in 0..4u8 {
        let mut s = DefaultHasher::new();
        s.write_u8(lane);
        s.write_u8(tag);
        s.write(data);
        out[lane as usize * 8..(lane as usize + 1) * 8].copy_from_slice(&s.finish().to_le_bytes());
    }
    out
}

/// PR #46 finding 1 (Merkle internal-node and empty-proof second-preimage forgery).
#[test]
fn merkle_internal_node_and_empty_proof_forgeries_are_rejected() {
    // The legacy abstract verifier (mirrors locked `MerkleSpec.lean`, vector tests only) still
    // has the property @lihaoxi demonstrated. This test pins that it is NOT a consensus verifier.
    let (l0, l1, l2, l3) = (10u64, 20u64, 30u64, 40u64);
    let n01 = test_mix_hash(l0, l1);
    let n23 = test_mix_hash(l2, l3);
    let root = test_mix_hash(n01, n23);
    assert!(verify_merkle_proof(
        test_mix_hash,
        n01,
        &[ProofStep { dir: Direction::Left, sibling: n23 }],
        root
    ));
    assert!(verify_merkle_proof(test_mix_hash, root, &[], root));

    // The domain-separated verifier rejects both forgeries.
    let leaves: [&[u8]; 4] = [b"tx0", b"tx1", b"tx2", b"tx3"];
    let root = domain_merkle_root(h32, &leaves).unwrap();
    let d0 = h32(LEAF_DOMAIN_TAG, leaves[0]);
    let d1 = h32(LEAF_DOMAIN_TAG, leaves[1]);
    let d2 = h32(LEAF_DOMAIN_TAG, leaves[2]);
    let d3 = h32(LEAF_DOMAIN_TAG, leaves[3]);
    let n01 = hash_internal_node(&h32, &d0, &d1);
    let n23 = hash_internal_node(&h32, &d2, &d3);
    assert_eq!(hash_internal_node(&h32, &n01, &n23), root);

    // (a) Internal node presented as a leaf, under every plausible leaf_count.
    let mut forged = [0u8; 64];
    forged[..32].copy_from_slice(&d0);
    forged[32..].copy_from_slice(&d1);
    for leaf_count in 1..=8u64 {
        for leaf_index in 0..leaf_count {
            assert!(!verify_domain_merkle_proof(h32, &forged, leaf_index, leaf_count, &[n23], &root));
            assert!(!verify_domain_merkle_proof(h32, &n01, leaf_index, leaf_count, &[n23], &root));
        }
    }
    // (b) Root presented as its own leaf with an empty proof.
    for leaf_count in 1..=8u64 {
        assert!(!verify_domain_merkle_proof(h32, &root, 0, leaf_count, &[], &root));
    }
    // Honest proofs still verify.
    for i in 0..4 {
        let proof = domain_merkle_proof(h32, &leaves, i).unwrap();
        assert!(verify_domain_merkle_proof(h32, leaves[i], i as u64, 4, &proof, &root));
    }
}

/// PR #46 finding 2 (non-canonical `u32` inputs panicked in debug and corrupted in `--release`).
#[test]
fn mersenne31_noncanonical_inputs_are_exact_in_debug_and_release() {
    // Previously: debug panicked, release returned Some(0) with P * 0 == 0 != 1.
    assert_eq!(inv(P), None);
    assert_eq!(mul(P, 0), 0);

    // Previously: release truncated (s - P) as u32 and returned P instead of 2.
    let expected_sum = (((u32::MAX as u64) + (u32::MAX as u64)) % P_U64) as u32;
    assert_eq!(expected_sum, 2);
    assert_eq!(add(u32::MAX, u32::MAX), expected_sum);

    // Previously: release returned non-canonical 2^31. Since u32::MAX ≡ 1 (mod P), -u32::MAX ≡ P - 1.
    assert_eq!(neg(u32::MAX), P - 1);
    assert_eq!(sub(0, u32::MAX), P - 1);
    for r in [neg(u32::MAX), sub(0, u32::MAX), add(u32::MAX, u32::MAX)] {
        assert!(r < P, "result {r} is not canonical");
    }
}
