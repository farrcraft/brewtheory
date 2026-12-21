//! A computed value and its warnings (ADR-0003 Decision 3).

use crate::CalcWarning;

/// A value a calculation computed, with the warnings that say how far to trust it.
///
/// "Can't compute" is an error; "computed, but use with care" is a value with warnings
/// (ADR-0003 Decision 3, "warnings are not errors"). Every public calculation returns
/// `Result<Calculated<T>, CalcError>` (ADR-0003 Decision 4).
#[derive(Debug, Clone, PartialEq)]
pub struct Calculated<T> {
    /// The computed value.
    pub value: T,
    /// Why the value may need care. Empty when the inputs were inside every validated range.
    pub warnings: Vec<CalcWarning>,
}

impl<T> Calculated<T> {
    /// A value with no warnings.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self {
            value,
            warnings: Vec::new(),
        }
    }

    /// The same warnings on `f(value)`, such as the number inside a quantity type.
    #[must_use]
    pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> Calculated<U> {
        Calculated {
            value: f(self.value),
            warnings: self.warnings,
        }
    }

    /// Adds `warning` if there is one.
    #[must_use]
    pub fn with_warning(mut self, warning: Option<CalcWarning>) -> Self {
        self.warnings.extend(warning);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_units::{Unit, ValidatedRange};

    #[test]
    fn new_has_no_warnings() {
        let calculated = Calculated::new(12_u8);
        assert_eq!(calculated.value, 12);
        assert!(calculated.warnings.is_empty());
    }

    #[test]
    fn with_warning_adds_only_present_warnings() {
        let range = ValidatedRange::new(0.0, 30.0, Unit::Plato);
        let warning = CalcWarning::from_range_check(range.check(31.0));
        let calculated = Calculated::new(1_u8)
            .with_warning(None)
            .with_warning(warning);
        assert_eq!(calculated.warnings.len(), 1);
    }

    #[test]
    fn map_keeps_the_warnings() {
        let range = ValidatedRange::new(0.0, 30.0, Unit::Plato);
        let warning = CalcWarning::from_range_check(range.check(31.0));
        let mapped = Calculated::new(2_u8).with_warning(warning).map(u16::from);
        assert_eq!(mapped.value, 2_u16);
        assert_eq!(mapped.warnings, Vec::from_iter(warning));
    }
}
