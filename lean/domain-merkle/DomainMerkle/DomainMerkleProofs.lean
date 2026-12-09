import DomainMerkle.DomainMerkleSpec

namespace DomainMerkle

private theorem foldSteps_append (H : UInt8 → List UInt8 → Digest) (cur : Digest)
    (p1 p2 : List Step) :
    foldSteps H cur (p1 ++ p2) = foldSteps H (foldSteps H cur p1) p2 := by
  induction p1 generalizing cur with
  | nil => rfl
  | cons step rest ih =>
    cases step with
    | mk side sibling =>
      cases side <;> simp [foldSteps, applyStep, ih]

/-- Completeness of the tree-built proof. -/
theorem fold_proof_root (H : UInt8 → List UInt8 → Digest) :
    ∀ {d : Nat} (tree : Tree d) (p : Loc d),
      foldSteps H (Tree.get tree p) (Tree.proof H tree p) = Tree.root H tree
  | 0, Tree.leaf digest, Loc.here => rfl
  | d + 1, Tree.node left right, Loc.left p => by
    simp only [Tree.get, Tree.proof, Tree.root]
    rw [foldSteps_append, fold_proof_root H left p]
    simp [foldSteps, applyStep, nodeHash]
  | d + 1, Tree.node left right, Loc.right p => by
    simp only [Tree.get, Tree.proof, Tree.root]
    rw [foldSteps_append, fold_proof_root H right p]
    simp [foldSteps, applyStep, nodeHash]

/-- The proof for a depth-`d` tree has exactly `d` steps. -/
theorem proof_length (H : UInt8 → List UInt8 → Digest) :
    ∀ {d : Nat} (tree : Tree d) (p : Loc d), (Tree.proof H tree p).length = d
  | 0, Tree.leaf _, Loc.here => rfl
  | d + 1, Tree.node left right, Loc.left p => by
    simp [Tree.proof, proof_length H left p]
  | d + 1, Tree.node left right, Loc.right p => by
    simp [Tree.proof, proof_length H right p]

/-- Every position index is inside the full width `2^d`. -/
theorem Loc.index_lt : ∀ {d : Nat} (p : Loc d), Loc.index p < 2 ^ d
  | 0, Loc.here => by decide
  | d + 1, Loc.left p => by
    have h := Loc.index_lt p
    have hpow : 2 ^ (d + 1) = 2 * 2 ^ d := by
      rw [Nat.pow_succ]
      omega
    simp [Loc.index]
    omega
  | d + 1, Loc.right p => by
    have h := Loc.index_lt p
    have hpow : 2 ^ (d + 1) = 2 * 2 ^ d := by
      rw [Nat.pow_succ]
      omega
    simp [Loc.index]
    omega

/-- Verified Theorem: Merkle inclusion completeness for the domain-separated tree. -/
theorem domain_merkle_completeness : CompletenessStmt := by
  intro H d tree p
  unfold verifyDigest
  rw [decide_eq_true_eq]
  exact fold_proof_root H tree p

private theorem foldSteps_binding (H : UInt8 → List UInt8 → Digest)
    (hCR : CollisionResistant H) :
    ∀ (steps1 steps2 : List Step) (leaf1 leaf2 root : Digest),
      steps1.map Prod.fst = steps2.map Prod.fst →
      steps1.map Prod.snd = steps2.map Prod.snd →
      foldSteps H leaf1 steps1 = root →
      foldSteps H leaf2 steps2 = root →
      leaf1 = leaf2 := by
  intro steps1
  induction steps1 with
  | nil =>
    intro steps2 leaf1 leaf2 root hdir hSib h1 h2
    cases steps2 with
    | nil => simpa [foldSteps] using h1.trans h2.symm
    | cons _ _ => simp at hdir
  | cons step1 rest1 ih =>
    intro steps2 leaf1 leaf2 root hdir hSib h1 h2
    cases steps2 with
    | nil => simp at hdir
    | cons step2 rest2 =>
      rcases step1 with ⟨side1, sib1⟩
      rcases step2 with ⟨side2, sib2⟩
      simp only [List.map_cons, List.cons.injEq, Prod.mk.injEq] at hdir hSib
      rcases hdir with ⟨hside, hdirRest⟩
      rcases hSib with ⟨hsib, hSibRest⟩
      subst hside
      subst hsib
      have h1' : foldSteps H (applyStep H leaf1 (side1, sib1)) rest1 = root := by
        simpa [foldSteps] using h1
      have h2' : foldSteps H (applyStep H leaf2 (side1, sib1)) rest2 = root := by
        simpa [foldSteps] using h2
      have hmid := ih rest2 (applyStep H leaf1 (side1, sib1))
        (applyStep H leaf2 (side1, sib1)) root hdirRest hSibRest h1' h2'
      cases side1 with
      | left =>
        have hH : H NODE_TAG (leaf1 ++ sib1) = H NODE_TAG (leaf2 ++ sib1) := hmid
        exact List.append_cancel_right (hCR NODE_TAG NODE_TAG
          (leaf1 ++ sib1) (leaf2 ++ sib1) hH).2
      | right =>
        have hH : H NODE_TAG (sib1 ++ leaf1) = H NODE_TAG (sib1 ++ leaf2) := hmid
        exact List.append_cancel_left (hCR NODE_TAG NODE_TAG
          (sib1 ++ leaf1) (sib1 ++ leaf2) hH).2

/-- Verified Theorem: accepted proofs with the same root and sibling trace bind the leaf digest. -/
theorem domain_merkle_binding : BindingStmt := by
  intro H d tree p leaf1 leaf2 steps1 steps2 hCR hdir hSib h1 h2
  unfold verifyDigest at h1 h2
  rw [decide_eq_true_eq] at h1 h2
  exact foldSteps_binding H hCR steps1 steps2 leaf1 leaf2 (Tree.root H tree)
    hdir hSib h1 h2

theorem collisionResistant_of_injective (H : UInt8 → List UInt8 → Digest)
    (h : HashInjective H) : CollisionResistant H := by
  intro t1 t2 d1 d2 heq
  have hp := h (t1, d1) (t2, d2) heq
  cases hp
  exact ⟨rfl, rfl⟩

theorem exists_collision_of_not_injective (H : UInt8 → List UInt8 → Digest)
    (h : ¬ HashInjective H) :
    ∃ p : HashInput × HashInput,
      H p.1.1 p.1.2 = H p.2.1 p.2.2 ∧ p.1 ≠ p.2 := by
  have h1 : ∃ a : HashInput, ¬ ∀ b : HashInput,
      H a.1 a.2 = H b.1 b.2 → a = b := Classical.not_forall.mp h
  let a := Classical.choose h1
  have ha := Classical.choose_spec h1
  have h2 : ∃ b : HashInput, ¬ (H a.1 a.2 = H b.1 b.2 → a = b) :=
    Classical.not_forall.mp ha
  let b := Classical.choose h2
  have hb := Classical.choose_spec h2
  have hpair := Classical.not_imp.mp hb
  exact ⟨(a, b), hpair.1, hpair.2⟩

/-- Noncomputable collision extractor used by the soundness theorem. -/
noncomputable def collisionWitnessOfNotInjective (H : UInt8 → List UInt8 → Digest)
    (h : ¬ HashInjective H) : CollisionWitness H :=
  let p := Classical.choose (exists_collision_of_not_injective H h)
  let hp := Classical.choose_spec (exists_collision_of_not_injective H h)
  { left := p.1
    right := p.2
    different := hp.2
    collision := hp.1 }

/-- Verified Theorem: an accepted proof either opens the committed leaf bytes or
    yields a concrete collision of `H`. -/
theorem domain_merkle_soundness : SoundnessStmt := by
  intro H d tree leafBytes p bytes hLeaves hv
  by_cases hInj : HashInjective H
  · left
    have hCR : CollisionResistant H := collisionResistant_of_injective H hInj
    unfold verify verifyDigest at hv
    rw [decide_eq_true_eq] at hv
    have hProof := fold_proof_root H tree p
    have hEq : leafHash H bytes = Tree.get tree p :=
      foldSteps_binding H hCR (Tree.proof H tree p) (Tree.proof H tree p)
        (leafHash H bytes) (Tree.get tree p) (Tree.root H tree)
        rfl rfl hv hProof
    rw [hLeaves p] at hEq
    exact congrArg Prod.snd (hInj (LEAF_TAG, bytes) (LEAF_TAG, leafBytes p) hEq)
  · right
    exact ⟨collisionWitnessOfNotInjective H hInj⟩

/-- Verified Theorem: no real leaf verifies at a padding position. -/
theorem domain_merkle_padding : PaddingStmt := by
  intro H d tree p bytes hCR hpad
  by_cases h : verify H bytes (Tree.proof H tree p) (Tree.root H tree) = true
  · unfold verify verifyDigest at h
    rw [decide_eq_true_eq] at h
    have hProof := fold_proof_root H tree p
    rw [hpad] at hProof
    have hEq : leafHash H bytes = paddingHash H :=
      foldSteps_binding H hCR (Tree.proof H tree p) (Tree.proof H tree p)
        (leafHash H bytes) (paddingHash H) (Tree.root H tree)
        rfl rfl h hProof
    have hTag : LEAF_TAG = PADDING_TAG := (hCR LEAF_TAG PADDING_TAG bytes [] hEq).1
    exact False.elim ((by decide : (LEAF_TAG : UInt8) ≠ PADDING_TAG) hTag)
  · simpa [h]

end DomainMerkle
