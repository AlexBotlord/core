namespace MonetaryInvariants

/-- Position of the current hash node relative to its sibling in a binary Merkle tree. -/
inductive Direction where
  | left
  | right
  deriving Repr, DecidableEq

/-- Binary Merkle tree over natural-number leaf digests. -/
inductive MerkleTree where
  | leaf (val : Nat)
  | node (left right : MerkleTree)
  deriving Repr, DecidableEq

/-- Bottom-up Merkle root computation parameterized by a 2-to-1 compression function `H`. -/
def merkleRoot (H : Nat → Nat → Nat) : MerkleTree → Nat
  | MerkleTree.leaf v => v
  | MerkleTree.node l r => H (merkleRoot H l) (merkleRoot H r)

/-- A Merkle inclusion proof is a bottom-up list of `(currentNodeDirection, siblingHash)` pairs. -/
abbrev MerkleProof := List (Direction × Nat)

/-- Recomputes the Merkle root from a leaf digest and its bottom-up inclusion proof. -/
def computeRoot (H : Nat → Nat → Nat) (cur : Nat) : MerkleProof → Nat
  | [] => cur
  | (Direction.left, sib) :: rest => computeRoot H (H cur sib) rest
  | (Direction.right, sib) :: rest => computeRoot H (H sib cur) rest

/-- Boolean verifier checking whether `(leafVal, proof)` authenticates against `expectedRoot`. -/
def verifyMerkleProof (H : Nat → Nat → Nat) (leafVal : Nat) (proof : MerkleProof) (expectedRoot : Nat) : Bool :=
  decide (computeRoot H leafVal proof = expectedRoot)

/-- Extracts the leaf digest and bottom-up inclusion proof along a root-to-leaf path. -/
def extractProof (H : Nat → Nat → Nat) : MerkleTree → List Direction → Option (Nat × MerkleProof)
  | MerkleTree.leaf v, [] => some (v, [])
  | MerkleTree.node l r, Direction.left :: ds =>
    match extractProof H l ds with
    | some (v, p) => some (v, p ++ [(Direction.left, merkleRoot H r)])
    | none => none
  | MerkleTree.node l r, Direction.right :: ds =>
    match extractProof H r ds with
    | some (v, p) => some (v, p ++ [(Direction.right, merkleRoot H l)])
    | none => none
  | _, _ => none

/-- Collision-resistance assumption for a 2-to-1 hash compression function `H`. -/
def CollisionResistant (H : Nat → Nat → Nat) : Prop :=
  ∀ a b c d : Nat, H a b = H c d → a = c ∧ b = d

/-- Locked Statement 1: Any proof extracted from a valid tree path verifies against `merkleRoot H tree`. -/
def MerkleCompletenessStmt : Prop :=
  ∀ (H : Nat → Nat → Nat) (tree : MerkleTree) (path : List Direction) (val : Nat) (proof : MerkleProof),
    extractProof H tree path = some (val, proof) →
    verifyMerkleProof H val proof (merkleRoot H tree) = true

/-- Locked Statement 2: Under collision resistance, two different leaf values at the same tree position cannot both verify against the same root. -/
def MerkleBindingSoundnessStmt : Prop :=
  ∀ (H : Nat → Nat → Nat) (v1 v2 : Nat) (p1 p2 : MerkleProof) (root : Nat),
    CollisionResistant H →
    p1.map Prod.fst = p2.map Prod.fst →
    verifyMerkleProof H v1 p1 root = true →
    verifyMerkleProof H v2 p2 root = true →
    v1 = v2

end MonetaryInvariants
