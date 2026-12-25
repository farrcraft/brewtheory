//! The errors of this crate (ADR-0003 Decision 3). Each has a stable code; the app crate sends the
//! code and its parameters to the UI, which renders the text.

use crate::format::{NumberFormat, format};
use crate::{QuantityKind, Unit};

/// Why a value can't be turned into a quantity.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum UnitsError {
    /// The text isn't a plain decimal number: it is empty, has other characters, or has more than
    /// one decimal separator (SPEC-0001 R-10, R-23).
    #[error("the text for a value in {unit} is not a number")]
    NotANumber {
        /// The unit of the field the text was entered in.
        unit: Unit,
    },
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
    /// No unit system has this code.
    #[error("unknown unit system code `{0}`")]
    UnknownSystem(String),
    /// The unit exists but doesn't measure this kind (e.g. fl oz for a mass).
    #[error("{unit} is not a unit of {kind}")]
    UnitNotAllowed {
        /// The kind the value was for.
        kind: QuantityKind,
        /// The unit it was given in.
        unit: Unit,
    },
}

/// The limits of a [`UnitsError::OutOfRange`], formatted for display in the field's unit
/// (SPEC-0001 R-11). A missing bound means no limit on that side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitsDisplay {
    /// The lowest accepted value, if any, e.g. "-459.7 °F".
    pub min: Option<String>,
    /// The highest accepted value, if any.
    pub max: Option<String>,
}

impl UnitsError {
    /// The limits to show with an out-of-range error, or `None` for any other error. The UI never
    /// rounds (SPEC-0001 R-15), so it shows these instead of the raw bounds.
    #[must_use]
    pub fn limits_display(&self, number_format: NumberFormat) -> Option<LimitsDisplay> {
        match self {
            Self::OutOfRange { unit, min, max, .. } => {
                let show = |limit: f64| format(limit, *unit, number_format);
                Some(LimitsDisplay {
                    min: min.map(show),
                    max: max.map(show),
                })
            }
            _ => None,
        }
    }

    /// Every code that [`Self::code`] returns. The UI must have a text for each (SPEC-0002 R-16).
    pub const CODES: [&'static str; 7] = [
        "units.not_a_number",
        "units.not_finite",
        "units.out_of_range",
        "units.unknown_unit",
        "units.unknown_kind",
        "units.unknown_system",
        "units.unit_not_allowed",
    ];

    /// The stable code for this error (ADR-0003 Decision 3). A new one goes in [`Self::CODES`] too.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotANumber { .. } => "units.not_a_number",
            Self::NotFinite { .. } => "units.not_finite",
            Self::OutOfRange { .. } => "units.out_of_range",
            Self::UnknownUnit(_) => "units.unknown_unit",
            Self::UnknownKind(_) => "units.unknown_kind",
            Self::UnknownSystem(_) => "units.unknown_system",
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
        assert_eq!(
            UnitsError::NotANumber { unit: Unit::Sg }.code(),
            "units.not_a_number"
        );
        assert_eq!(not_finite.code(), "units.not_finite");
        assert_eq!(out_of_range.code(), "units.out_of_range");
        assert_eq!(unknown.code(), "units.unknown_unit");
        assert_eq!(
            UnitsError::UnknownKind("x".into()).code(),
            "units.unknown_kind"
        );
        assert_eq!(
            UnitsError::UnknownSystem("x".into()).code(),
            "units.unknown_system"
        );
        let not_allowed = UnitsError::UnitNotAllowed {
            kind: QuantityKind::MassSmall,
            unit: Unit::UsFluidOunce,
        };
        assert_eq!(not_allowed.code(), "units.unit_not_allowed");
        assert_eq!(not_allowed.to_string(), "fl oz is not a unit of mass_small");
    }

    #[test]
    fn the_list_has_every_code() {
        let unit = Unit::Sg;
        let one_of_each = [
            UnitsError::NotANumber { unit },
            UnitsError::NotFinite { unit },
            UnitsError::OutOfRange {
                unit,
                min: None,
                max: None,
                actual: 2.0,
            },
            UnitsError::UnknownUnit("x".into()),
            UnitsError::UnknownKind("x".into()),
            UnitsError::UnknownSystem("x".into()),
            UnitsError::UnitNotAllowed {
                kind: QuantityKind::MassSmall,
                unit,
            },
        ];
        assert_eq!(one_of_each.map(|error| error.code()), UnitsError::CODES);
    }
}
