//! Display formatting (ADR-0003 Decision 1, SPEC-0001 R-13 to R-15). The core owns formatting so
//! that every screen shows a value the same way; the UI only places the string.
//!
//! PLAN-0002 builds the minimum: each unit's precision and label, and no "-0". Locale-aware
//! decimal separators (SPEC-0001 R-23) come with SPEC-0001's plan.

use crate::Unit;

/// The number of decimal places a unit is displayed with (SPEC-0001 § Supported units).
#[must_use]
pub const fn precision(unit: Unit) -> usize {
    match unit {
        Unit::Sg => 3,
        Unit::Plato | Unit::Celsius | Unit::Fahrenheit => 1,
    }
}

/// Formats `value` (in `unit`) for display: rounded to the unit's precision and followed by its
/// label. SG is shown bare ("1.050", SPEC-0001 AC-18). A value that rounds to zero never shows a
/// minus sign.
#[must_use]
pub fn format(value: f64, unit: Unit) -> String {
    let number = without_negative_zero(format!("{value:.prec$}", prec = precision(unit)));
    match unit {
        Unit::Sg => number,
        Unit::Plato | Unit::Celsius | Unit::Fahrenheit => format!("{number} {}", unit.label()),
    }
}

/// "-0.0" becomes "0.0" (SPEC-0001 AC-18).
fn without_negative_zero(number: String) -> String {
    match number.strip_prefix('-') {
        Some(rest) if rest.chars().all(|c| c == '0' || c == '.') => rest.to_owned(),
        _ => number,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_unit_has_its_spec_precision() {
        // SPEC-0001 § Supported units, as a table (the start of AC-20).
        let expected = [
            (Unit::Sg, 3),
            (Unit::Plato, 1),
            (Unit::Celsius, 1),
            (Unit::Fahrenheit, 1),
        ];
        for (unit, places) in expected {
            assert_eq!(precision(unit), places, "{unit:?}");
        }
    }

    #[test]
    fn formats_with_precision_and_label() {
        assert_eq!(format(1.05, Unit::Sg), "1.050");
        assert_eq!(format(12.44, Unit::Plato), "12.4 °P");
        assert_eq!(format(200.0 / 3.0, Unit::Celsius), "66.7 °C");
        assert_eq!(format(152.0, Unit::Fahrenheit), "152.0 °F");
        assert_eq!(format(-2.56, Unit::Plato), "-2.6 °P");
    }

    #[test]
    fn never_shows_negative_zero() {
        assert_eq!(format(-0.04, Unit::Celsius), "0.0 °C");
        assert_eq!(format(-0.0, Unit::Plato), "0.0 °P");
        assert_eq!(format(-0.0004, Unit::Sg), "0.000");
        assert_eq!(format(-0.06, Unit::Celsius), "-0.1 °C");
    }
}
