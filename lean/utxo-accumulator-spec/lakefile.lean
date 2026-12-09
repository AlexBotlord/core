import Lake
open Lake DSL

package «utxo-accumulator-spec»

require CoreLemmas from "../CoreLemmas"

@[default_target]
lean_lib UtxoAccumulatorSpec

@[default_target]
lean_exe axioms where
  root := `Axioms
