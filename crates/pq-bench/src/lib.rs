//! Clean-room, zero-dependency Rust post-quantum signature benchmark library for RFC-003.

pub mod alloc_tracker;
pub mod schemes;
pub mod sha256;

#[cfg(test)]
mod tests {
    use crate::schemes::{SlhStyleKeypair, WotsKeypair, XmssKeypair};
    use crate::sha256::sha256;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_matches_nist_cavp_vectors() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        let one_million_a = vec![b'a'; 1_000_000];
        assert_eq!(
            hex(&sha256(&one_million_a)),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn wots_w16_sign_verify_and_reject_forgeries() {
        let seed = [0x42u8; 32];
        let kp = WotsKeypair::keygen(&seed, 16);
        let pk = kp.pk_bytes();
        let msg = b"RFC-003 PQR genesis tx spend";
        let sig = kp.sign(msg);
        assert_eq!(sig.len(), 67 * 32);
        assert!(WotsKeypair::verify(&pk, msg, &sig, 16));

        // 1. Message tamper rejection
        assert!(!WotsKeypair::verify(&pk, b"RFC-003 PQR genesis tx spenD", &sig, 16));

        // 2. Signature byte-flip rejection (message chain + checksum chain)
        let mut bad_sig = sig.clone();
        bad_sig[0] ^= 0x01;
        assert!(!WotsKeypair::verify(&pk, msg, &bad_sig, 16));
        let mut bad_csum = sig.clone();
        let last = bad_csum.len() - 1;
        bad_csum[last] ^= 0x80;
        assert!(!WotsKeypair::verify(&pk, msg, &bad_csum, 16));

        // 3. Wrong public key rejection
        let other = WotsKeypair::keygen(&[0x99u8; 32], 16).pk_bytes();
        assert!(!WotsKeypair::verify(&other, msg, &sig, 16));

        // 4. Truncated signature rejection
        assert!(!WotsKeypair::verify(&pk, msg, &sig[..sig.len() - 1], 16));
    }

    #[test]
    fn wots_w256_sign_verify_and_reject_forgeries() {
        let seed = [0x24u8; 32];
        let kp = WotsKeypair::keygen(&seed, 256);
        let pk = kp.pk_bytes();
        let msg = b"compact winternitz w=256";
        let sig = kp.sign(msg);
        assert_eq!(sig.len(), 34 * 32);
        assert!(WotsKeypair::verify(&pk, msg, &sig, 256));

        // Message tamper + sig tamper + wrong key
        assert!(!WotsKeypair::verify(&pk, b"compact winternitz w=255", &sig, 256));
        let mut bad_sig = sig.clone();
        bad_sig[64] ^= 0x40;
        assert!(!WotsKeypair::verify(&pk, msg, &bad_sig, 256));
        let mut bad_pk = pk;
        bad_pk[63] ^= 0x01;
        assert!(!WotsKeypair::verify(&bad_pk, msg, &sig, 256));
    }

    #[test]
    fn xmss_h6_sign_verify_and_reject_forgeries() {
        // Test fast h=6 tree in debug tests; benchmark binary runs full h=10 (1,024 leaves)
        let seed = [0x17u8; 32];
        let kp = XmssKeypair::keygen(&seed, 6);
        let pk = kp.pk_bytes();
        let msg = b"xmss stateful block commitment";
        let sig = kp.sign(19, msg);
        assert_eq!(sig.len(), 4 + 32 + 67 * 32 + 6 * 32);
        assert!(XmssKeypair::verify(&pk, msg, &sig, 6));

        // 1. Message tamper
        assert!(!XmssKeypair::verify(&pk, b"xmss stateful block commitmenT", &sig, 6));

        // 2. Leaf index tamper
        let mut bad_idx = sig.clone();
        bad_idx[3] ^= 0x01;
        assert!(!XmssKeypair::verify(&pk, msg, &bad_idx, 6));

        // 3. Auth path tamper
        let mut bad_auth = sig.clone();
        let end = bad_auth.len() - 1;
        bad_auth[end] ^= 0x01;
        assert!(!XmssKeypair::verify(&pk, msg, &bad_auth, 6));

        // 4. Out-of-bounds leaf index rejection
        let mut oob = sig.clone();
        oob[0..4].copy_from_slice(&999u32.to_be_bytes());
        assert!(!XmssKeypair::verify(&pk, msg, &oob, 6));

        // 5. Wrong public key
        let other = XmssKeypair::keygen(&[0x55u8; 32], 6).pk_bytes();
        assert!(!XmssKeypair::verify(&other, msg, &sig, 6));
    }

    #[test]
    fn slh_style_stateless_hypertree_sign_verify_and_reject_forgeries() {
        let seed = [0xA5u8; 32];
        let kp = SlhStyleKeypair::keygen(&seed);
        let pk = kp.pk_bytes();
        let msg = b"stateless FORS + 2-layer hypertree tx";
        let sig = kp.sign(msg);
        // 32 (r) + 14*7*32 (FORS) + 2*(67+6)*32 (HT) = 32 + 3136 + 4672 = 7840 bytes
        assert_eq!(sig.len(), 7_840);
        assert!(SlhStyleKeypair::verify(&pk, msg, &sig));

        // 1. Message tamper
        assert!(!SlhStyleKeypair::verify(&pk, b"stateless FORS + 2-layer hypertree tX", &sig));

        // 2. FORS leaf secret tamper
        let mut bad_fors = sig.clone();
        bad_fors[40] ^= 0x02;
        assert!(!SlhStyleKeypair::verify(&pk, msg, &bad_fors));

        // 3. Layer 0 WOTS+ tamper
        let mut bad_ht0 = sig.clone();
        bad_ht0[3200] ^= 0x10;
        assert!(!SlhStyleKeypair::verify(&pk, msg, &bad_ht0));

        // 4. Layer 1 top auth path tamper
        let mut bad_ht1 = sig.clone();
        let last = bad_ht1.len() - 1;
        bad_ht1[last] ^= 0x80;
        assert!(!SlhStyleKeypair::verify(&pk, msg, &bad_ht1));

        // 5. Wrong public key & truncated sig
        let other = SlhStyleKeypair::keygen(&[0x5Au8; 32]).pk_bytes();
        assert!(!SlhStyleKeypair::verify(&other, msg, &sig));
        assert!(!SlhStyleKeypair::verify(&pk, msg, &sig[..sig.len() - 16]));
    }
}
