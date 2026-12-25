//! The errors of this crate (ADR-0003 Decision 3): why a calculation can't produce a value. Each
//! has a stable code; the app crate sends the code and its parameters to the UI.

use bt_units::{QuantityKind, Unit, UnitsError};

/// Why a calculation can't produce a value.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum CalcError {
    /// An input or result isn't a valid quantity: not finite, or outside its physical limits
    /// (SPEC-0001 R-10, R-11). It keeps the `bt-units` error and its code.
    #[error(transparent)]
    Units(#[from] UnitsError),
    /// No conversion is defined between two units of a kind. Every pair in SPEC-0001's unit table
    /// has one (a test checks each), so this guards the dispatch rather than the input.
    #[error("no conversion from {from} to {to} for {kind}")]
    NoConversion {
        /// The kind of the value.
        kind: QuantityKind,
        /// The unit converted from.
        from: Unit,
        /// The unit converted to.
        to: Unit,
    },
    /// A result's scale is defined wrongly, such as with ends that aren't a whole number of steps
    /// apart. This is a mistake in a calculator's definition, never in an input.
    #[error("the scale in {unit} is invalid: {reason}")]
    InvalidScale {
        /// The unit of the scale.
        unit: Unit,
        /// What is wrong with it.
        reason: &'static str,
    },
}

impl CalcError {
    /// The stable code for this error (ADR-0003 Decision 3). A wrapped `bt-units` error keeps its
    /// own code, so the UI sees the same code whichever layer rejected the value.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Units(error) => error.code(),
            Self::NoConversion { .. } => "calc.no_conversion",
            Self::InvalidScale { .. } => "calc.invalid_scale",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_errors_keep_their_codes() {
        let not_finite = CalcError::from(UnitsError::NotFinite { unit: Unit::Plato });
        assert_eq!(not_finite.code(), "units.not_finite");
        let out_of_range = CalcError::from(UnitsError::OutOfRange {
            unit: Unit::Sg,
            min: Some(0.95),
            max: Some(1.3),
            actual: 1.4,
        });
        assert_eq!(out_of_range.code(), "units.out_of_range");
    }

    #[test]
    fn no_conversion_has_its_own_code() {
        let error = CalcError::NoConversion {
            kind: QuantityKind::VolumeLarge,
            from: Unit::Liter,
            to: Unit::Liter,
        };
        assert_eq!(error.code(), "calc.no_conversion");
    }
}
