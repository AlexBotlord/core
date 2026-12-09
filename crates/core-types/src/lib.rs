//! Architecture-neutral primitive types for Phase 0 RFC prototypes, benchmarks, and Red-Team tests.
//!
//! Protocol-specific traits and parameters are intentionally left open until ratified via `rfcs/`.

/// 32-byte cryptographic digest.
pub type Hash32 = [u8; 32];

/// Monotonic block height.
pub type BlockHeight = u64;

/// Atomic base-unit monetary amount.
pub type Amount = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    SupplyCapExceeded,
    ConservationViolation,
    DoubleSpendDetected,
    InvalidProof,
    InvalidSignature,
    ArithmeticOverflow,
}

/// Checked value-conservation helper (`sum(outputs) == sum(inputs) + subsidy`).
pub fn verify_value_conservation(
    inputs: &[Amount],
    subsidy: Amount,
    outputs: &[Amount],
) -> Result<Amount, ProtocolError> {
    let mut input_total: Amount = 0;
    for &amt in inputs {
        input_total = input_total
            .checked_add(amt)
            .ok_or(ProtocolError::ArithmeticOverflow)?;
    }
    let expected_total = input_total
        .checked_add(subsidy)
        .ok_or(ProtocolError::ArithmeticOverflow)?;

    let mut output_total: Amount = 0;
    for &amt in outputs {
        output_total = output_total
            .checked_add(amt)
            .ok_or(ProtocolError::ArithmeticOverflow)?;
    }

    if output_total != expected_total {
        return Err(ProtocolError::ConservationViolation);
    }
    Ok(output_total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_conservation_accepts_balanced_transition() {
        assert_eq!(verify_value_conservation(&[100, 50], 25, &[120, 55]), Ok(175));
    }

    #[test]
    fn value_conservation_rejects_inflation() {
        assert_eq!(
            verify_value_conservation(&[100], 10, &[111]),
            Err(ProtocolError::ConservationViolation)
        );
    }

    #[test]
    fn value_conservation_rejects_overflow() {
        assert_eq!(
            verify_value_conservation(&[u64::MAX], 1, &[0]),
            Err(ProtocolError::ArithmeticOverflow)
        );
    }
}
