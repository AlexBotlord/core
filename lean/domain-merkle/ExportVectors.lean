import DomainMerkle

open DomainMerkle

/-- FNV-1a over `tag || data`, emitted as a 32-byte little-endian word plus zero padding.
    This is a deterministic test hash, not a cryptographic hash. -/
def fnvOffset : UInt64 := 14695981039346656037
def fnvPrime : UInt64 := 1099511628211

def wordBytes (w : UInt64) : List UInt8 :=
  (List.range 8).map fun i =>
    UInt8.ofNat ((w >>> UInt64.ofNat (8 * i)).toNat % 256)

def fnvHash (tag : UInt8) (data : List UInt8) : Digest :=
  let h := data.foldl
    (fun h b => (h ^^^ b.toUInt64) * fnvPrime)
    (fnvOffset ^^^ tag.toUInt64)
  wordBytes h ++ List.replicate 24 0

def bytes (s : String) : List UInt8 := s.toUTF8.toList

def hexDigit (n : Nat) : Char :=
  if n < 10 then Char.ofNat (48 + n) else Char.ofNat (87 + n)

def byteHex (b : UInt8) : String :=
  String.mk [hexDigit (b.toNat / 16), hexDigit (b.toNat % 16)]

def digestHex (d : Digest) : String :=
  String.join (d.map byteHex)

def proofJson (steps : List Step) : String :=
  "[" ++ String.intercalate "," (steps.map fun step => "\"" ++ digestHex step.2 ++ "\"") ++ "]"

def validJson (b : Bool) : String := if b then "true" else "false"

def leaves : List (List UInt8) :=
  [bytes "tx0", bytes "tx1", bytes "tx2", bytes "tx3", bytes "tx4"]

def tree : Tree 3 := paddedTree fnvHash 3 leaves

def loc0 : Loc 3 := Loc.left (Loc.left (Loc.left Loc.here))
def loc1 : Loc 3 := Loc.left (Loc.left (Loc.right Loc.here))
def loc2 : Loc 3 := Loc.left (Loc.right (Loc.left Loc.here))
def loc3 : Loc 3 := Loc.left (Loc.right (Loc.right Loc.here))
def loc4 : Loc 3 := Loc.right (Loc.left (Loc.left Loc.here))
def loc5 : Loc 3 := Loc.right (Loc.left (Loc.right Loc.here))

def vectorLine (label : String) (leaf : List UInt8) (index : Nat)
    (loc : Loc 3) (valid : Bool) : String :=
  let root := Tree.root fnvHash tree
  let proof := Tree.proof fnvHash tree loc
  s!"  \{\"label\":\"{label}\",\"bytes\":\"{digestHex leaf}\",\"leaf_digest\":\"{digestHex (leafHash fnvHash leaf)}\",\"index\":{index},\"leaf_count\":{leaves.length},\"root\":\"{digestHex root}\",\"proof\":{proofJson proof},\"valid\":{validJson valid}}"

def main : IO Unit := do
  let lines := [
    vectorLine "n5_leaf0" (leaves.get ⟨0, by decide⟩) 0 loc0 true,
    vectorLine "n5_leaf1" (leaves.get ⟨1, by decide⟩) 1 loc1 true,
    vectorLine "n5_leaf2" (leaves.get ⟨2, by decide⟩) 2 loc2 true,
    vectorLine "n5_leaf3" (leaves.get ⟨3, by decide⟩) 3 loc3 true,
    vectorLine "n5_leaf4" (leaves.get ⟨4, by decide⟩) 4 loc4 true,
    vectorLine "n5_padding5_forged_with_leaf4" (leaves.get ⟨4, by decide⟩) 5 loc5 false
  ]
  IO.println "{"
  IO.println "  \"schema_version\": \"1.0.0\","
  IO.println "  \"generated_by\": \"lean/domain-merkle (lake exe export-vectors)\","
  IO.println "  \"hash\": \"fnv1a64-tag-plus-24-zero-bytes\","
  IO.println "  \"leaf_count\": 5,"
  IO.println "  \"depth\": 3,"
  IO.println "  \"vectors\": ["
  IO.println (String.intercalate ",\n" lines)
  IO.println "  ]"
  IO.println "}"
