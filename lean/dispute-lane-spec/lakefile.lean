import Lake
open Lake DSL

package «dispute-lane-spec»

require CoreLemmas from "../CoreLemmas"

@[default_target]
lean_lib DisputeLaneSpec

@[default_target]
lean_exe axioms where
  root := `Axioms
