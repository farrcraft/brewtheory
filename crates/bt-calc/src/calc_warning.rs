//! Warnings: results that are valid but need care (ADR-0003 Decision 3). Each has a stable code;
//! the app crate sends the code and its parameters to the UI, which renders the text.

use bt_units::{RangeCheck, ValidatedRange};

/// Why a computed value needs care.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum CalcWarning {
    /// An input was inside its physical limits but outside the range the model was validated
    /// over, so the result is an extrapolation (SPEC-0001 R-12). The warning states that range.
    OutsideValidatedRange {
        /// The range the model was validated over.
        range: ValidatedRange,
        /// The input, in the range's unit.
        actual: f64,
    },
}

impl CalcWarning {
    /// Every code that [`Self::code`] returns. The UI must have a text for each (SPEC-0002 R-16).
    pub const CODES: [&'static str; 1] = ["calc.outside_validated_range"];

    /// The stable code for this warning (ADR-0003 Decision 3). A new one goes in [`Self::CODES`] too.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::OutsideValidatedRange { .. } => "calc.outside_validated_range",
        }
    }

    /// The warning a range check calls for: none when the input was within the range.
    ///
    /// `bt-units` reports range checks and `bt-calc` turns them into warnings, which keeps
    /// warnings in this crate (ADR-0003 Decision 3; PLAN-0002 Approach, open question 3).
    #[must_use]
    pub const fn from_range_check(check: RangeCheck) -> Option<Self> {
        if check.within {
            None
        } else {
            Some(Self::OutsideValidatedRange {
                range: check.range,
                actual: check.value,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_units::Unit;

    #[test]
    fn a_failed_check_becomes_a_warning_that_states_the_range() {
        let range = ValidatedRange::new(1.0, 1.129_13, Unit::Sg);
        let warning = CalcWarning::from_range_check(range.check(1.14)).unwrap();
        assert_eq!(
            warning,
            CalcWarning::OutsideValidatedRange {
                range,
                actual: 1.14
            }
        );
        assert_eq!(warning.code(), "calc.outside_validated_range");
        assert_eq!([warning.code()], CalcWarning::CODES);
    }

    #[test]
    fn a_passed_check_is_no_warning() {
        let range = ValidatedRange::new(1.0, 1.129_13, Unit::Sg);
        assert_eq!(CalcWarning::from_range_check(range.check(1.05)), None);
    }
}
