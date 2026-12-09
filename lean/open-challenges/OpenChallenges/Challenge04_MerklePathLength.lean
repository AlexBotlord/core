import MonetaryInvariants

namespace OpenChallenges

/--
Challenge 04 (Tier T1 — Est. ~30k tokens):
Prove that any Merkle inclusion proof extracted by `MonetaryInvariants.extractProof` has length equal to the root-to-leaf path length.
Do NOT modify the theorem signature; replace `sorry` with a complete proof using only standard axioms.
-/
theorem extract_proof_length_eq_path
    (H : Nat → Nat → Nat)
    (tree : MonetaryInvariants.MerkleTree)
    (path : List MonetaryInvariants.Direction)
    (val : Nat)
    (proof : MonetaryInvariants.MerkleProof)
    (hExt : MonetaryInvariants.extractProof H tree path = some (val, proof)) :
    proof.length = path.length := by
  sorry

end OpenChallenges
