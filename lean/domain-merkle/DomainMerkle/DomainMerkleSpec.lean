import Init

namespace DomainMerkle

/-- Domain-separated Merkle digest. The Rust implementation uses `[u8; 32]`; the
model keeps the concrete byte list so tags and payloads are visible to the proofs. -/
abbrev Digest := List UInt8

/-- Leaf domain separator (`0x00 || leaf_bytes`). -/
def LEAF_TAG : UInt8 := 0x00
/-- Internal-node domain separator (`0x01 || left || right`). -/
def NODE_TAG : UInt8 := 0x01
/-- Padding sentinel (`0x02`, empty payload). -/
def PADDING_TAG : UInt8 := 0x02

def leafHash (H : UInt8 → List UInt8 → Digest) (bytes : List UInt8) : Digest :=
  H LEAF_TAG bytes

def paddingHash (H : UInt8 → List UInt8 → Digest) : Digest :=
  H PADDING_TAG []

def nodeHash (H : UInt8 → List UInt8 → Digest) (left right : Digest) : Digest :=
  H NODE_TAG (left ++ right)

/-- Complete binary tree of a fixed depth, leaves carrying already-hashed digests. -/
inductive Tree : Nat → Type
  | leaf (digest : Digest) : Tree 0
  | node {d : Nat} (left right : Tree d) : Tree (d + 1)

/-- A position in a complete binary tree, used as the leaf path. -/
inductive Loc : Nat → Type
  | here : Loc 0
  | left {d : Nat} : Loc d → Loc (d + 1)
  | right {d : Nat} : Loc d → Loc (d + 1)

/-- Root digest of a tree. -/
def Tree.root (H : UInt8 → List UInt8 → Digest) : {d : Nat} → Tree d → Digest
  | 0, Tree.leaf digest => digest
  | d + 1, Tree.node left right => nodeHash H (Tree.root H left) (Tree.root H right)

/-- Digest at a leaf position. -/
def Tree.get : {d : Nat} → Tree d → Loc d → Digest
  | 0, Tree.leaf digest, Loc.here => digest
  | d + 1, Tree.node left _, Loc.left p => Tree.get left p
  | d + 1, Tree.node _ right, Loc.right p => Tree.get right p

/-- One bottom-up proof step: the current node's side and the sibling digest. -/
inductive Side where
  | left
  | right
  deriving DecidableEq

abbrev Step := Side × Digest

/-- Apply one bottom-up step to the running digest. `Side.left` means the running
digest is the left child (the sibling is on the right). -/
def applyStep (H : UInt8 → List UInt8 → Digest) (cur : Digest) : Step → Digest
  | (Side.left, sibling) => nodeHash H cur sibling
  | (Side.right, sibling) => nodeHash H sibling cur

/-- Evaluate a bottom-up proof. -/
def foldSteps (H : UInt8 → List UInt8 → Digest) (cur : Digest) : List Step → Digest
  | [] => cur
  | step :: rest => foldSteps H (applyStep H cur step) rest

/-- Bottom-up proof for a leaf position. The last step is the root-level sibling. -/
def Tree.proof (H : UInt8 → List UInt8 → Digest) : {d : Nat} → Tree d → Loc d → List Step
  | 0, Tree.leaf _, Loc.here => []
  | d + 1, Tree.node left right, Loc.left p =>
    Tree.proof H left p ++ [(Side.left, Tree.root H right)]
  | d + 1, Tree.node left right, Loc.right p =>
    Tree.proof H right p ++ [(Side.right, Tree.root H left)]

/-- Boolean verifier over an already-hashed leaf digest. -/
def verifyDigest (H : UInt8 → List UInt8 → Digest) (leaf : Digest)
    (steps : List Step) (expectedRoot : Digest) : Bool :=
  decide (foldSteps H leaf steps = expectedRoot)

/-- Byte-level verifier matching `verify_domain_merkle_proof` in Rust. -/
def verify (H : UInt8 → List UInt8 → Digest) (bytes : List UInt8)
    (steps : List Step) (expectedRoot : Digest) : Bool :=
  verifyDigest H (leafHash H bytes) steps expectedRoot

/-- `ceil(log2 n)`, with `depth 0 = 0` and `depth 1 = 0` (the Rust `expected_merkle_depth`). -/
def depth (n : Nat) : Nat :=
  if n ≤ 1 then 0 else Nat.log2 (n - 1) + 1

/-- Zero-based leaf index of a position; left subtrees are the low half, right
    subtrees the high half. -/
def Loc.index : {d : Nat} → Loc d → Nat
  | 0, Loc.here => 0
  | d + 1, Loc.left p => Loc.index p
  | d + 1, Loc.right p => 2 ^ d + Loc.index p

/-- Build the padded tree for `leaves`: real leaves left-to-right, then the fixed
    padding sentinel. The caller chooses `d` with `leaves.length ≤ 2^d`. -/
def paddedTree (H : UInt8 → List UInt8 → Digest) : (d : Nat) → List (List UInt8) → Tree d
  | 0, leaves =>
    Tree.leaf (match leaves with
      | [] => paddingHash H
      | leaf :: _ => leafHash H leaf)
  | d + 1, leaves =>
    let half := 2 ^ d
    Tree.node (paddedTree H d (leaves.take half)) (paddedTree H d (leaves.drop half))

/-- Injectivity of the domain-separated hash (the standard collision-resistance assumption). -/
def CollisionResistant (H : UInt8 → List UInt8 → Digest) : Prop :=
  ∀ (t1 t2 : UInt8) (d1 d2 : List UInt8), H t1 d1 = H t2 d2 → t1 = t2 ∧ d1 = d2

/-- A hash preimage: tag and payload. -/
abbrev HashInput := UInt8 × List UInt8

/-- Pairwise injectivity form used by the collision extractor. -/
def HashInjective (H : UInt8 → List UInt8 → Digest) : Prop :=
  ∀ a b : HashInput, H a.1 a.2 = H b.1 b.2 → a = b

/-- A concrete colliding pair returned by the soundness extractor. -/
structure CollisionWitness (H : UInt8 → List UInt8 → Digest) where
  left : HashInput
  right : HashInput
  different : left ≠ right
  collision : H left.1 left.2 = H right.1 right.2

/-- Completeness: the proof built from a tree verifies at every position. -/
def CompletenessStmt : Prop :=
  ∀ (H : UInt8 → List UInt8 → Digest) (d : Nat) (tree : Tree d) (p : Loc d),
    verifyDigest H (Tree.get tree p) (Tree.proof H tree p) (Tree.root H tree) = true

/-- Binding: two accepted proofs for the same root, leaves, directions and siblings
    must have the same leaf digest. -/
def BindingStmt : Prop :=
  ∀ (H : UInt8 → List UInt8 → Digest) (d : Nat) (tree : Tree d)
    (p : Loc d) (leaf1 leaf2 : Digest) (steps1 steps2 : List Step),
    CollisionResistant H →
    steps1.map Prod.fst = steps2.map Prod.fst →
    steps1.map Prod.snd = steps2.map Prod.snd →
    verifyDigest H leaf1 steps1 (Tree.root H tree) = true →
    verifyDigest H leaf2 steps2 (Tree.root H tree) = true →
    leaf1 = leaf2

/-- Soundness with an explicit collision extractor: an accepted proof either opens
    the committed leaf bytes, or yields a concrete collision of `H`. -/
def SoundnessStmt : Prop :=
  ∀ (H : UInt8 → List UInt8 → Digest) (d : Nat) (tree : Tree d)
    (leafBytes : Loc d → List UInt8) (p : Loc d) (bytes : List UInt8),
    (∀ q, Tree.get tree q = leafHash H (leafBytes q)) →
    verify H bytes (Tree.proof H tree p) (Tree.root H tree) = true →
    bytes = leafBytes p ∨ Nonempty (CollisionWitness H)

/-- Padding: a real leaf cannot verify at a position whose committed digest is the
    padding sentinel, even if the caller supplies a full-width proof. -/
def PaddingStmt : Prop :=
  ∀ (H : UInt8 → List UInt8 → Digest) (d : Nat) (tree : Tree d) (p : Loc d)
    (bytes : List UInt8),
    CollisionResistant H →
    Tree.get tree p = paddingHash H →
    verify H bytes (Tree.proof H tree p) (Tree.root H tree) = false

end DomainMerkle
