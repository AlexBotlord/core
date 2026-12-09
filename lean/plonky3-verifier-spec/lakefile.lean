import Lake
open Lake DSL

package «plonky3-verifier-spec»

require CoreLemmas from "../CoreLemmas"

@[default_target]
lean_lib Plonky3VerifierSpec

@[default_target]
lean_exe axioms where
  root := `Axioms
