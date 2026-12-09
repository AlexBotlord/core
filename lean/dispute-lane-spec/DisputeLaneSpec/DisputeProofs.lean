import DisputeLaneSpec.DisputeSpec

namespace DisputeLane

/-- Verified Core Invariant: `dispute_lane_capacity_bound`. -/
theorem dispute_lane_capacity_bound : DisputeLaneCapacityBoundStmt := by
  intro alloc hValid
  have hMono :
      alloc.transferUnitsUsed + alloc.disputeUnitsUsed ≤
      alloc.transferUnitsUsed + reservedDisputeCapacity alloc.totalCapacityUnits :=
    Nat.add_le_add_left hValid.2 alloc.transferUnitsUsed
  exact Nat.le_trans hMono hValid.1

end DisputeLane
