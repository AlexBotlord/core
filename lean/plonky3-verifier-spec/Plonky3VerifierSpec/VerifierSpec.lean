import CoreLemmas

namespace Plonky3Verifier

/-- Strict 50ms local verification latency budget (`genesis_spec.md` Sections 1.6 & 2.2). -/
def maxVerifyLatencyMs : Nat := 50

/-- Epoch STARK verification execution context over the 31-bit Mersenne31 field. -/
structure EpochVerificationContext where
  epochId : Nat
  elapsedMs : Nat
  securityBits : Nat
  minRequiredSecurityBits : Nat
  proofValid : Bool
  deriving Repr, DecidableEq

/-- Acceptance predicate for local commodity-node 10-second epoch STARK verification. -/
def AcceptsEpochProof (ctx : EpochVerificationContext) : Prop :=
  ctx.proofValid = true ∧
  ctx.elapsedMs < maxVerifyLatencyMs ∧
  ctx.minRequiredSecurityBits ≤ ctx.securityBits

/-- Frozen Spec Statement (`genesis_spec.md` Section 4): `epoch_verifier_soundness_bound`. -/
def EpochVerifierSoundnessBoundStmt : Prop :=
  ∀ (ctx : EpochVerificationContext),
    AcceptsEpochProof ctx →
    ctx.elapsedMs < 50 ∧ ctx.minRequiredSecurityBits ≤ ctx.securityBits

end Plonky3Verifier
