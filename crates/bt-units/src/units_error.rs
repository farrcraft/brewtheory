//! The errors of this crate (ADR-0003 Decision 3). Each has a stable code; the app crate sends the
//! code and its parameters to the UI, which renders the text.

use crate::{QuantityKind, Unit};

/// Why a value can't be turned into a quantity.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum UnitsError {
    /// The value is NaN or infinite (SPEC-0001 R-10).
    #[error("the value in {unit} is not a finite number")]
    NotFinite {
        /// The unit the value was given in.
        unit: Unit,
    },
    /// The value is outside the physical limits of its quantity kind (SPEC-0001 R-11). A missing
    /// bound means the kind has no limit on that side.
    #[error("{actual} {unit} is outside the physical limits ({min:?} to {max:?})")]
    OutOfRange {
        /// The unit the value was given in. The limits are in the same unit.
        unit: Unit,
        /// The lowest accepted value, if any.
        min: Option<f64>,
        /// The highest accepted value, if any.
        max: Option<f64>,
        /// The value that was given.
        actual: f64,
    },
    /// No unit has this code.
    #[error("unknown unit code `{0}`")]
    UnknownUnit(String),
    /// No quantity kind has this code.
    #[error("unknown quantity kind code `{0}`")]
    UnknownKind(String),
    /// The unit exists but doesn't measure this kind (e.g. fl oz for a mass).
    #[error("{unit} is not a unit of {kind}")]
    UnitNotAllowed {
        /// The kind the value was for.
        kind: QuantityKind,
        /// The unit it was given in.
        unit: Unit,
    },
}

impl UnitsError {
    /// The stable code for this error (ADR-0003 Decision 3).
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotFinite { .. } => "units.not_finite",
            Self::OutOfRange { .. } => "units.out_of_range",
            Self::UnknownUnit(_) => "units.unknown_unit",
            Self::UnknownKind(_) => "units.unknown_kind",
            Self::UnitNotAllowed { .. } => "units.unit_not_allowed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_stable() {
        let not_finite = UnitsError::NotFinite { unit: Unit::Sg };
        let out_of_range = UnitsError::OutOfRange {
            unit: Unit::Sg,
            min: Some(0.95),
            max: Some(1.3),
            actual: 2.0,
        };
        let unknown = UnitsError::UnknownUnit("x".into());
        assert_eq!(not_finite.code(), "units.not_finite");
        assert_eq!(out_of_range.code(), "units.out_of_range");
        assert_eq!(unknown.code(), "units.unknown_unit");
        assert_eq!(
            UnitsError::UnknownKind("x".into()).code(),
            "units.unknown_kind"
        );
        let not_allowed = UnitsError::UnitNotAllowed {
            kind: QuantityKind::MassSmall,
            unit: Unit::UsFluidOunce,
        };
        assert_eq!(not_allowed.code(), "units.unit_not_allowed");
        assert_eq!(not_allowed.to_string(), "fl oz is not a unit of mass_small");
    }
}
