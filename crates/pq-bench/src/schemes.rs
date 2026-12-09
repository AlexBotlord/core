//! Clean-room implementations of four conservative, hash-only post-quantum signature schemes
//! to provide reproducible empirical measurements for RFC-003:
//!
//! 1. `WOTS+-style (w=16)`          : RFC 8391-inspired one-time hash-based signature (len=67, sig=2,144 B; non-KAT)
//! 2. `WOTS+-style (w=256)`         : Compact Winternitz tradeoff (len=34, sig=1,088 B; non-KAT)
//! 3. `XMSS-style (h=10)`           : RFC 8391-inspired stateful Merkle-tree signature over 1,024 WOTS+ leaves (sig=2,500 B; non-KAT)
//! 4. `Toy-Hypertree (FORS+HT d=2)` : Non-standard reduced-height FORS (k=14, a=6) + 2-layer WOTS+ hypertree (h=12) — NOT NIST FIPS 205 SLH-DSA-128s (h=63, d=7, a=12)

use crate::sha256::{sha256, sha256_domain};

const N: usize = 32;

// Domain separation tags
const TAG_PRF: u8 = 0x01;
const TAG_F_KEY: u8 = 0x02;
const TAG_F_MASK: u8 = 0x03;
const TAG_F_HASH: u8 = 0x04;
const TAG_LTREE: u8 = 0x05;
const TAG_MERKLE: u8 = 0x06;
const TAG_MSG: u8 = 0x07;
const TAG_FORS_SK: u8 = 0x08;
const TAG_FORS_LEAF: u8 = 0x09;
const TAG_FORS_NODE: u8 = 0x0A;
const TAG_FORS_ROOT: u8 = 0x0B;

/// Deterministic 32-byte address structure (`layer || tree || type || keypair || chain || hash`).
#[derive(Clone, Copy, Default)]
pub struct Adrs {
    pub layer: u32,
    pub tree: u64,
    pub kind: u32,
    pub keypair: u32,
    pub chain: u32,
    pub hash: u32,
}

impl Adrs {
    pub fn to_bytes(&self) -> [u8; 28] {
        let mut out = [0u8; 28];
        out[0..4].copy_from_slice(&self.layer.to_be_bytes());
        out[4..12].copy_from_slice(&self.tree.to_be_bytes());
        out[12..16].copy_from_slice(&self.kind.to_be_bytes());
        out[16..20].copy_from_slice(&self.keypair.to_be_bytes());
        out[20..24].copy_from_slice(&self.chain.to_be_bytes());
        out[24..28].copy_from_slice(&self.hash.to_be_bytes());
        out
    }
}

#[inline]
fn xor32(a: &[u8; N], b: &[u8; N]) -> [u8; N] {
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = a[i] ^ b[i];
    }
    out
}

/// Constant-time 32-byte equality check.
#[inline]
pub fn ct_eq32(a: &[u8; N], b: &[u8; N]) -> bool {
    let mut diff = 0u8;
    for i in 0..N {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// RFC 8391-inspired tweakable keyed hash `F(pk_seed, adrs, x)` with bitmask XOR (non-KAT: 1-byte tags, 28-byte ADRS).
fn tweakable_f(pk_seed: &[u8; N], adrs: &Adrs, x: &[u8; N]) -> [u8; N] {
    let ab = adrs.to_bytes();
    let key = sha256_domain(TAG_F_KEY, &[pk_seed, &ab]);
    let mask = sha256_domain(TAG_F_MASK, &[pk_seed, &ab]);
    let masked = xor32(x, &mask);
    sha256_domain(TAG_F_HASH, &[&key, &masked])
}

/// WOTS+ chaining function: applies `tweakable_f` `steps` times starting at step `start`.
fn wots_chain(x: &[u8; N], start: usize, steps: usize, pk_seed: &[u8; N], base_adrs: &Adrs) -> [u8; N] {
    let mut cur = *x;
    let mut adrs = *base_adrs;
    for s in start..(start + steps) {
        adrs.hash = s as u32;
        cur = tweakable_f(pk_seed, &adrs, &cur);
    }
    cur
}

/// Computes base-w message digits + RFC 8391 checksum digits.
/// Supports `w = 16` (`len1=64, len2=3, len=67`) and `w = 256` (`len1=32, len2=2, len=34`).
fn wots_digits(msg_digest: &[u8; N], w: usize) -> Vec<usize> {
    match w {
        16 => {
            let mut digits = Vec::with_capacity(67);
            let mut csum: u32 = 0;
            for &b in msg_digest {
                let hi = (b >> 4) as usize;
                let lo = (b & 0x0f) as usize;
                digits.push(hi);
                digits.push(lo);
                csum += (15 - hi as u32) + (15 - lo as u32);
            }
            // max csum = 64 * 15 = 960 < 16^3 = 4096 -> 3 base-16 digits
            digits.push(((csum >> 8) & 0x0f) as usize);
            digits.push(((csum >> 4) & 0x0f) as usize);
            digits.push((csum & 0x0f) as usize);
            digits
        }
        256 => {
            let mut digits = Vec::with_capacity(34);
            let mut csum: u32 = 0;
            for &b in msg_digest {
                let d = b as usize;
                digits.push(d);
                csum += 255 - d as u32;
            }
            // max csum = 32 * 255 = 8160 < 256^2 = 65536 -> 2 base-256 digits
            digits.push(((csum >> 8) & 0xff) as usize);
            digits.push((csum & 0xff) as usize);
            digits
        }
        _ => panic!("Unsupported Winternitz parameter w={w}"),
    }
}

/// Compresses WOTS+ public key elements into a single 32-byte L-tree root.
fn ltree_compress(mut nodes: Vec<[u8; N]>, pk_seed: &[u8; N], base_adrs: &Adrs) -> [u8; N] {
    let mut adrs = *base_adrs;
    adrs.kind = 1; // L-tree domain
    let mut height = 0u32;
    while nodes.len() > 1 {
        let mut next = Vec::with_capacity((nodes.len() + 1) / 2);
        let mut idx = 0u32;
        let mut i = 0;
        while i < nodes.len() {
            if i + 1 < nodes.len() {
                adrs.chain = height;
                adrs.hash = idx;
                let h = sha256_domain(TAG_LTREE, &[pk_seed, &adrs.to_bytes(), &nodes[i], &nodes[i + 1]]);
                next.push(h);
                i += 2;
            } else {
                next.push(nodes[i]);
                i += 1;
            }
            idx += 1;
        }
        nodes = next;
        height += 1;
    }
    nodes[0]
}

fn wots_sk_element(sk_seed: &[u8; N], adrs: &Adrs) -> [u8; N] {
    sha256_domain(TAG_PRF, &[sk_seed, &adrs.to_bytes()])
}

fn wots_pk_root(sk_seed: &[u8; N], pk_seed: &[u8; N], base_adrs: &Adrs, w: usize) -> [u8; N] {
    let len = if w == 16 { 67 } else { 34 };
    let mut pk_elems = Vec::with_capacity(len);
    let mut adrs = *base_adrs;
    for i in 0..len {
        adrs.chain = i as u32;
        adrs.hash = 0;
        let sk_i = wots_sk_element(sk_seed, &adrs);
        pk_elems.push(wots_chain(&sk_i, 0, w - 1, pk_seed, &adrs));
    }
    ltree_compress(pk_elems, pk_seed, base_adrs)
}

fn wots_sign_digest(
    digest: &[u8; N],
    sk_seed: &[u8; N],
    pk_seed: &[u8; N],
    base_adrs: &Adrs,
    w: usize,
) -> Vec<u8> {
    let digits = wots_digits(digest, w);
    let mut sig = Vec::with_capacity(digits.len() * N);
    let mut adrs = *base_adrs;
    for (i, &d) in digits.iter().enumerate() {
        adrs.chain = i as u32;
        adrs.hash = 0;
        let sk_i = wots_sk_element(sk_seed, &adrs);
        let node = wots_chain(&sk_i, 0, d, pk_seed, &adrs);
        sig.extend_from_slice(&node);
    }
    sig
}

fn wots_pk_from_sig(
    digest: &[u8; N],
    sig: &[u8],
    pk_seed: &[u8; N],
    base_adrs: &Adrs,
    w: usize,
) -> Option<[u8; N]> {
    let digits = wots_digits(digest, w);
    if sig.len() != digits.len() * N {
        return None;
    }
    let mut pk_elems = Vec::with_capacity(digits.len());
    let mut adrs = *base_adrs;
    for (i, &d) in digits.iter().enumerate() {
        adrs.chain = i as u32;
        let mut chunk = [0u8; N];
        chunk.copy_from_slice(&sig[i * N..(i + 1) * N]);
        let rem = (w - 1) - d;
        pk_elems.push(wots_chain(&chunk, d, rem, pk_seed, &adrs));
    }
    Some(ltree_compress(pk_elems, pk_seed, base_adrs))
}

// ============================================================================
// Scheme 1 & 2: Standalone WOTS+ (w=16 and w=256)
// ============================================================================

pub struct WotsKeypair {
    pub w: usize,
    pub sk_seed: [u8; N],
    pub pk_seed: [u8; N],
    pub pk_root: [u8; N],
}

impl WotsKeypair {
    pub fn keygen(seed: &[u8; N], w: usize) -> Self {
        let sk_seed = sha256_domain(0x10, &[seed, &(w as u32).to_be_bytes()]);
        let pk_seed = sha256_domain(0x11, &[seed, &(w as u32).to_be_bytes()]);
        let adrs = Adrs::default();
        let pk_root = wots_pk_root(&sk_seed, &pk_seed, &adrs, w);
        Self { w, sk_seed, pk_seed, pk_root }
    }

    pub fn pk_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[..32].copy_from_slice(&self.pk_seed);
        out[32..64].copy_from_slice(&self.pk_root);
        out
    }

    pub fn sign(&self, msg: &[u8]) -> Vec<u8> {
        let digest = sha256_domain(TAG_MSG, &[&self.pk_seed, &self.pk_root, msg]);
        wots_sign_digest(&digest, &self.sk_seed, &self.pk_seed, &Adrs::default(), self.w)
    }

    pub fn verify(pk: &[u8; 64], msg: &[u8], sig: &[u8], w: usize) -> bool {
        let mut pk_seed = [0u8; N];
        let mut pk_root = [0u8; N];
        pk_seed.copy_from_slice(&pk[..32]);
        pk_root.copy_from_slice(&pk[32..64]);
        let digest = sha256_domain(TAG_MSG, &[&pk_seed, &pk_root, msg]);
        match wots_pk_from_sig(&digest, sig, &pk_seed, &Adrs::default(), w) {
            Some(derived) => ct_eq32(&derived, &pk_root),
            None => false,
        }
    }
}

// ============================================================================
// Scheme 3: XMSS-style (h=10, 1,024 WOTS+ w=16 leaves; RFC 8391-inspired, non-KAT)
// ============================================================================

fn merkle_hash(pk_seed: &[u8; N], layer: u32, tree: u64, height: u32, index: u32, left: &[u8; N], right: &[u8; N]) -> [u8; N] {
    let adrs = Adrs {
        layer,
        tree,
        kind: 2,
        keypair: 0,
        chain: height,
        hash: index,
    };
    sha256_domain(TAG_MERKLE, &[pk_seed, &adrs.to_bytes(), left, right])
}

fn build_merkle_tree(leaves: &[[u8; N]], pk_seed: &[u8; N], layer: u32, tree: u64) -> Vec<Vec<[u8; N]>> {
    let mut levels = Vec::new();
    levels.push(leaves.to_vec());
    let mut h = 0u32;
    while levels.last().unwrap().len() > 1 {
        let cur = levels.last().unwrap();
        let mut next = Vec::with_capacity(cur.len() / 2);
        for i in (0..cur.len()).step_by(2) {
            next.push(merkle_hash(pk_seed, layer, tree, h, (i / 2) as u32, &cur[i], &cur[i + 1]));
        }
        levels.push(next);
        h += 1;
    }
    levels
}

fn extract_auth_path(levels: &[Vec<[u8; N]>], mut leaf_idx: usize) -> Vec<[u8; N]> {
    let mut path = Vec::with_capacity(levels.len() - 1);
    for lvl in &levels[..levels.len() - 1] {
        let sibling = leaf_idx ^ 1;
        path.push(lvl[sibling]);
        leaf_idx >>= 1;
    }
    path
}

fn verify_merkle_path(
    mut node: [u8; N],
    mut leaf_idx: usize,
    auth: &[[u8; N]],
    pk_seed: &[u8; N],
    layer: u32,
    tree: u64,
) -> [u8; N] {
    for (h, sib) in auth.iter().enumerate() {
        let parent_idx = (leaf_idx >> 1) as u32;
        if (leaf_idx & 1) == 0 {
            node = merkle_hash(pk_seed, layer, tree, h as u32, parent_idx, &node, sib);
        } else {
            node = merkle_hash(pk_seed, layer, tree, h as u32, parent_idx, sib, &node);
        }
        leaf_idx >>= 1;
    }
    node
}

pub struct XmssKeypair {
    pub height: usize,
    pub sk_seed: [u8; N],
    pub pk_seed: [u8; N],
    pub root: [u8; N],
    levels: Vec<Vec<[u8; N]>>,
}

impl XmssKeypair {
    pub fn keygen(seed: &[u8; N], height: usize) -> Self {
        let sk_seed = sha256_domain(0x20, &[seed, &(height as u32).to_be_bytes()]);
        let pk_seed = sha256_domain(0x21, &[seed, &(height as u32).to_be_bytes()]);
        let n_leaves = 1usize << height;
        let mut leaves = Vec::with_capacity(n_leaves);
        for idx in 0..n_leaves {
            let adrs = Adrs { layer: 0, tree: 0, kind: 0, keypair: idx as u32, chain: 0, hash: 0 };
            leaves.push(wots_pk_root(&sk_seed, &pk_seed, &adrs, 16));
        }
        let levels = build_merkle_tree(&leaves, &pk_seed, 0, 0);
        let root = levels.last().unwrap()[0];
        Self { height, sk_seed, pk_seed, root, levels }
    }

    pub fn pk_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[..32].copy_from_slice(&self.pk_seed);
        out[32..64].copy_from_slice(&self.root);
        out
    }

    /// Signature format: `leaf_idx (4B) || r (32B) || wots_sig (67*32B) || auth_path (height*32B)`.
    pub fn sign(&self, leaf_idx: u32, msg: &[u8]) -> Vec<u8> {
        let idx = leaf_idx as usize;
        assert!(idx < (1usize << self.height), "XMSS leaf index out of bounds");
        let r = sha256_domain(0x22, &[&self.sk_seed, &leaf_idx.to_be_bytes(), msg]);
        let digest = sha256_domain(TAG_MSG, &[&r, &self.root, &leaf_idx.to_be_bytes(), msg]);
        let adrs = Adrs { layer: 0, tree: 0, kind: 0, keypair: leaf_idx, chain: 0, hash: 0 };
        let wots_sig = wots_sign_digest(&digest, &self.sk_seed, &self.pk_seed, &adrs, 16);
        let auth = extract_auth_path(&self.levels, idx);

        let mut sig = Vec::with_capacity(4 + N + wots_sig.len() + self.height * N);
        sig.extend_from_slice(&leaf_idx.to_be_bytes());
        sig.extend_from_slice(&r);
        sig.extend_from_slice(&wots_sig);
        for node in auth {
            sig.extend_from_slice(&node);
        }
        sig
    }

    pub fn verify(pk: &[u8; 64], msg: &[u8], sig: &[u8], height: usize) -> bool {
        let wots_len = 67 * N;
        let expected = 4 + N + wots_len + height * N;
        if sig.len() != expected {
            return false;
        }
        let mut pk_seed = [0u8; N];
        let mut root = [0u8; N];
        pk_seed.copy_from_slice(&pk[..32]);
        root.copy_from_slice(&pk[32..64]);

        let leaf_idx = u32::from_be_bytes([sig[0], sig[1], sig[2], sig[3]]);
        if (leaf_idx as usize) >= (1usize << height) {
            return false;
        }
        let r = &sig[4..4 + N];
        let wots_sig = &sig[4 + N..4 + N + wots_len];
        let auth_raw = &sig[4 + N + wots_len..];

        let digest = sha256_domain(TAG_MSG, &[r, &root, &leaf_idx.to_be_bytes(), msg]);
        let adrs = Adrs { layer: 0, tree: 0, kind: 0, keypair: leaf_idx, chain: 0, hash: 0 };
        let leaf = match wots_pk_from_sig(&digest, wots_sig, &pk_seed, &adrs, 16) {
            Some(l) => l,
            None => return false,
        };

        let mut auth = Vec::with_capacity(height);
        for i in 0..height {
            let mut node = [0u8; N];
            node.copy_from_slice(&auth_raw[i * N..(i + 1) * N]);
            auth.push(node);
        }
        let computed_root = verify_merkle_path(leaf, leaf_idx as usize, &auth, &pk_seed, 0, 0);
        ct_eq32(&computed_root, &root)
    }
}

// ============================================================================
// Scheme 4: Non-Standard Reduced-Height Toy Hypertree (FORS k=14,a=6 + 2-Layer Hypertree h=12,d=2; NOT NIST FIPS 205 SLH-DSA-128s)
// Parameters: h=12 (d=2 layers of height h'=6, 64 leaves/subtree), FORS k=14, a=6 (64 leaves/tree)
// ============================================================================

const HT_D: usize = 2;
const HT_SUB_H: usize = 6; // 64 leaves per subtree; total 2^12 = 4,096 FORS keypairs
const FORS_K: usize = 14;
const FORS_A: usize = 6; // 64 leaves per FORS tree

pub struct SlhStyleKeypair {
    pub sk_seed: [u8; N],
    pub sk_prf: [u8; N],
    pub pk_seed: [u8; N],
    pub pk_root: [u8; N],
    top_levels: Vec<Vec<[u8; N]>>,
}

impl SlhStyleKeypair {
    pub fn keygen(seed: &[u8; N]) -> Self {
        let sk_seed = sha256_domain(0x30, &[seed]);
        let sk_prf = sha256_domain(0x31, &[seed]);
        let pk_seed = sha256_domain(0x32, &[seed]);
        let top_levels = Self::build_subtree(&sk_seed, &pk_seed, (HT_D - 1) as u32, 0);
        let pk_root = top_levels.last().unwrap()[0];
        Self { sk_seed, sk_prf, pk_seed, pk_root, top_levels }
    }

    pub fn pk_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[..32].copy_from_slice(&self.pk_seed);
        out[32..64].copy_from_slice(&self.pk_root);
        out
    }

    fn build_subtree(sk_seed: &[u8; N], pk_seed: &[u8; N], layer: u32, tree: u64) -> Vec<Vec<[u8; N]>> {
        let n_leaves = 1usize << HT_SUB_H;
        let mut leaves = Vec::with_capacity(n_leaves);
        for kp in 0..n_leaves {
            let adrs = Adrs { layer, tree, kind: 0, keypair: kp as u32, chain: 0, hash: 0 };
            leaves.push(wots_pk_root(sk_seed, pk_seed, &adrs, 16));
        }
        build_merkle_tree(&leaves, pk_seed, layer, tree)
    }

    /// Derives FORS indices (k=14 indices in 0..64) + hypertree address (tree_idx in 0..64, leaf_idx in 0..64).
    fn hash_msg_to_indices(r: &[u8; N], pk_seed: &[u8; N], pk_root: &[u8; N], msg: &[u8]) -> ([usize; FORS_K], u64, usize) {
        let d1 = sha256_domain(TAG_MSG, &[r, pk_seed, pk_root, msg]);
        let d2 = sha256(&d1);
        let mut bits = [0u8; 64];
        bits[..32].copy_from_slice(&d1);
        bits[32..64].copy_from_slice(&d2);

        let mut fors_idx = [0usize; FORS_K];
        for i in 0..FORS_K {
            fors_idx[i] = (bits[i] as usize) & ((1usize << FORS_A) - 1);
        }
        let tree_idx = (bits[FORS_K] as u64) & ((1u64 << HT_SUB_H) - 1);
        let leaf_idx = (bits[FORS_K + 1] as usize) & ((1usize << HT_SUB_H) - 1);
        (fors_idx, tree_idx, leaf_idx)
    }

    fn fors_build_tree(sk_seed: &[u8; N], pk_seed: &[u8; N], tree: u64, keypair: u32, fors_tree_i: u32) -> Vec<Vec<[u8; N]>> {
        let n_leaves = 1usize << FORS_A;
        let mut leaves = Vec::with_capacity(n_leaves);
        for j in 0..n_leaves {
            let adrs = Adrs { layer: 0, tree, kind: 3, keypair, chain: fors_tree_i, hash: j as u32 };
            let sk = sha256_domain(TAG_FORS_SK, &[sk_seed, &adrs.to_bytes()]);
            leaves.push(sha256_domain(TAG_FORS_LEAF, &[pk_seed, &adrs.to_bytes(), &sk]));
        }
        let mut levels = vec![leaves];
        let mut h = 0u32;
        while levels.last().unwrap().len() > 1 {
            let cur = levels.last().unwrap();
            let mut next = Vec::with_capacity(cur.len() / 2);
            for j in (0..cur.len()).step_by(2) {
                let adrs = Adrs { layer: 0, tree, kind: 4, keypair, chain: (fors_tree_i << 8) | h, hash: (j / 2) as u32 };
                next.push(sha256_domain(TAG_FORS_NODE, &[pk_seed, &adrs.to_bytes(), &cur[j], &cur[j + 1]]));
            }
            levels.push(next);
            h += 1;
        }
        levels
    }

    /// Signature format:
    /// `r (32B) || FORS (k * (1 + a) * 32B) || d * (WOTS_sig (67*32B) + auth (6*32B))`
    pub fn sign(&self, msg: &[u8]) -> Vec<u8> {
        let r = sha256_domain(0x33, &[&self.sk_prf, &self.pk_seed, msg]);
        let (fors_idx, tree_idx, leaf_idx) = Self::hash_msg_to_indices(&r, &self.pk_seed, &self.pk_root, msg);

        let mut sig = Vec::with_capacity(N + FORS_K * (1 + FORS_A) * N + HT_D * (67 + HT_SUB_H) * N);
        sig.extend_from_slice(&r);

        // 1. FORS signature + compute FORS root
        let mut fors_roots = Vec::with_capacity(FORS_K);
        for (i, &idx) in fors_idx.iter().enumerate() {
            let adrs = Adrs { layer: 0, tree: tree_idx, kind: 3, keypair: leaf_idx as u32, chain: i as u32, hash: idx as u32 };
            let sk = sha256_domain(TAG_FORS_SK, &[&self.sk_seed, &adrs.to_bytes()]);
            sig.extend_from_slice(&sk);
            let levels = Self::fors_build_tree(&self.sk_seed, &self.pk_seed, tree_idx, leaf_idx as u32, i as u32);
            let auth = extract_auth_path(&levels, idx);
            for node in auth {
                sig.extend_from_slice(&node);
            }
            fors_roots.push(levels.last().unwrap()[0]);
        }
        let mut fors_root_in = Vec::with_capacity(FORS_K * N);
        for fr in &fors_roots {
            fors_root_in.extend_from_slice(fr);
        }
        let fors_pk = sha256_domain(TAG_FORS_ROOT, &[&self.pk_seed, &tree_idx.to_be_bytes(), &(leaf_idx as u32).to_be_bytes(), &fors_root_in]);

        // 2. Layer 0 hypertree signature over FORS public key
        let l0_adrs = Adrs { layer: 0, tree: tree_idx, kind: 0, keypair: leaf_idx as u32, chain: 0, hash: 0 };
        let l0_wots = wots_sign_digest(&fors_pk, &self.sk_seed, &self.pk_seed, &l0_adrs, 16);
        let l0_levels = Self::build_subtree(&self.sk_seed, &self.pk_seed, 0, tree_idx);
        let l0_auth = extract_auth_path(&l0_levels, leaf_idx);
        let l0_root = l0_levels.last().unwrap()[0];
        sig.extend_from_slice(&l0_wots);
        for node in l0_auth {
            sig.extend_from_slice(&node);
        }

        // 3. Layer 1 (top) hypertree signature over Layer 0 root
        let l1_adrs = Adrs { layer: 1, tree: 0, kind: 0, keypair: tree_idx as u32, chain: 0, hash: 0 };
        let l1_wots = wots_sign_digest(&l0_root, &self.sk_seed, &self.pk_seed, &l1_adrs, 16);
        let l1_auth = extract_auth_path(&self.top_levels, tree_idx as usize);
        sig.extend_from_slice(&l1_wots);
        for node in l1_auth {
            sig.extend_from_slice(&node);
        }

        sig
    }

    pub fn verify(pk: &[u8; 64], msg: &[u8], sig: &[u8]) -> bool {
        let fors_block = FORS_K * (1 + FORS_A) * N;
        let ht_layer = (67 + HT_SUB_H) * N;
        let expected = N + fors_block + HT_D * ht_layer;
        if sig.len() != expected {
            return false;
        }
        let mut pk_seed = [0u8; N];
        let mut pk_root = [0u8; N];
        pk_seed.copy_from_slice(&pk[..32]);
        pk_root.copy_from_slice(&pk[32..64]);

        let mut r = [0u8; N];
        r.copy_from_slice(&sig[..N]);
        let (fors_idx, tree_idx, leaf_idx) = Self::hash_msg_to_indices(&r, &pk_seed, &pk_root, msg);

        // 1. Reconstruct FORS public key from signature
        let mut off = N;
        let mut fors_root_in = Vec::with_capacity(FORS_K * N);
        for (i, &idx) in fors_idx.iter().enumerate() {
            let sk = &sig[off..off + N];
            off += N;
            let leaf_adrs = Adrs { layer: 0, tree: tree_idx, kind: 3, keypair: leaf_idx as u32, chain: i as u32, hash: idx as u32 };
            let mut node = sha256_domain(TAG_FORS_LEAF, &[&pk_seed, &leaf_adrs.to_bytes(), sk]);
            let mut cur_idx = idx;
            for h in 0..FORS_A {
                let mut sib = [0u8; N];
                sib.copy_from_slice(&sig[off..off + N]);
                off += N;
                let parent_idx = (cur_idx >> 1) as u32;
                let node_adrs = Adrs { layer: 0, tree: tree_idx, kind: 4, keypair: leaf_idx as u32, chain: ((i as u32) << 8) | (h as u32), hash: parent_idx };
                if (cur_idx & 1) == 0 {
                    node = sha256_domain(TAG_FORS_NODE, &[&pk_seed, &node_adrs.to_bytes(), &node, &sib]);
                } else {
                    node = sha256_domain(TAG_FORS_NODE, &[&pk_seed, &node_adrs.to_bytes(), &sib, &node]);
                }
                cur_idx >>= 1;
            }
            fors_root_in.extend_from_slice(&node);
        }
        let fors_pk = sha256_domain(TAG_FORS_ROOT, &[&pk_seed, &tree_idx.to_be_bytes(), &(leaf_idx as u32).to_be_bytes(), &fors_root_in]);

        // 2. Verify Layer 0 -> derive Layer 0 root
        let l0_wots = &sig[off..off + 67 * N];
        off += 67 * N;
        let l0_adrs = Adrs { layer: 0, tree: tree_idx, kind: 0, keypair: leaf_idx as u32, chain: 0, hash: 0 };
        let l0_leaf = match wots_pk_from_sig(&fors_pk, l0_wots, &pk_seed, &l0_adrs, 16) {
            Some(v) => v,
            None => return false,
        };
        let mut l0_auth = Vec::with_capacity(HT_SUB_H);
        for _ in 0..HT_SUB_H {
            let mut n = [0u8; N];
            n.copy_from_slice(&sig[off..off + N]);
            off += N;
            l0_auth.push(n);
        }
        let l0_root = verify_merkle_path(l0_leaf, leaf_idx, &l0_auth, &pk_seed, 0, tree_idx);

        // 3. Verify Layer 1 -> derive top root and compare against pk_root
        let l1_wots = &sig[off..off + 67 * N];
        off += 67 * N;
        let l1_adrs = Adrs { layer: 1, tree: 0, kind: 0, keypair: tree_idx as u32, chain: 0, hash: 0 };
        let l1_leaf = match wots_pk_from_sig(&l0_root, l1_wots, &pk_seed, &l1_adrs, 16) {
            Some(v) => v,
            None => return false,
        };
        let mut l1_auth = Vec::with_capacity(HT_SUB_H);
        for _ in 0..HT_SUB_H {
            let mut n = [0u8; N];
            n.copy_from_slice(&sig[off..off + N]);
            off += N;
            l1_auth.push(n);
        }
        let top_root = verify_merkle_path(l1_leaf, tree_idx as usize, &l1_auth, &pk_seed, 1, 0);
        ct_eq32(&top_root, &pk_root)
    }
}
