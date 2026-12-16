//! A model's validated range, and whether an input falls inside it.
//!
//! Inputs outside a validated range still compute (SPEC-0001 R-12); `bt-calc` turns a failed
//! [`RangeCheck`] into a warning. This crate only reports the check, which keeps ADR-0003's
//! layout: warnings belong to `bt-calc` (PLAN-0002 open question 3).

use crate::Unit;

/// The inclusive range of inputs a formula or conversion was validated over, in one unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValidatedRange {
    /// The lowest validated input.
    pub min: f64,
    /// The highest validated input.
    pub max: f64,
    /// The unit of `min` and `max`.
    pub unit: Unit,
}

impl ValidatedRange {
    /// A range from `min` to `max` (inclusive) in `unit`.
    #[must_use]
    pub const fn new(min: f64, max: f64, unit: Unit) -> Self {
        Self { min, max, unit }
    }

    /// Checks `value` (in this range's unit) against the range.
    #[must_use]
    pub fn check(self, value: f64) -> RangeCheck {
        RangeCheck {
            range: self,
            value,
            within: self.min <= value && value <= self.max,
        }
    }
}

/// The result of checking an input against a [`ValidatedRange`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeCheck {
    /// The range checked against.
    pub range: ValidatedRange,
    /// The input, in the range's unit.
    pub value: f64,
    /// Whether the input is inside the range (bounds included).
    pub within: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_are_inclusive() {
        let range = ValidatedRange::new(0.0, 30.0, Unit::Plato);
        assert!(range.check(0.0).within);
        assert!(range.check(30.0).within);
        assert!(range.check(12.0).within);
        assert!(!range.check(-0.1).within);
        assert!(!range.check(30.1).within);
    }

    #[test]
    fn nan_is_never_within() {
        let range = ValidatedRange::new(0.0, 30.0, Unit::Plato);
        assert!(!range.check(f64::NAN).within);
    }
}
