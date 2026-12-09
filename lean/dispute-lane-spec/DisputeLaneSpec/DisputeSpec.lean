import CoreLemmas

namespace DisputeLane

/-- Epoch block capacity allocation across standard shielded transfers and the reserved 20% L2 dispute lane. -/
structure EpochBlockAllocation where
  totalCapacityUnits : Nat
  transferUnitsUsed : Nat
  disputeUnitsUsed : Nat
  deriving Repr, DecidableEq

/-- Fixed 20% (2,000 / 10,000 bps) reserved L1 capacity floor for L2 state-channel settlements and disputes (`genesis_spec.md` Section 2.3). -/
def reservedDisputeCapacity (totalCapacityUnits : Nat) : Nat :=
  (totalCapacityUnits * CoreLemmas.reservedDisputeBps) / CoreLemmas.totalBps

/-- Valid block allocation: transfer traffic cannot censor or encroach upon the reserved 20% dispute lane capacity. -/
def ValidBlockAllocation (alloc : EpochBlockAllocation) : Prop :=
  alloc.transferUnitsUsed + reservedDisputeCapacity alloc.totalCapacityUnits ≤ alloc.totalCapacityUnits ∧
  alloc.disputeUnitsUsed ≤ reservedDisputeCapacity alloc.totalCapacityUnits

/-- Frozen Spec Statement (`genesis_spec.md` Section 4): `dispute_lane_capacity_bound`. -/
def DisputeLaneCapacityBoundStmt : Prop :=
  ∀ (alloc : EpochBlockAllocation),
    ValidBlockAllocation alloc →
    alloc.transferUnitsUsed + alloc.disputeUnitsUsed ≤ alloc.totalCapacityUnits

end DisputeLane
