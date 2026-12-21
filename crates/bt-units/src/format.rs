//! Display formatting (ADR-0006, SPEC-0001 R-13 to R-15). The core owns formatting so that every
//! screen shows a value the same way; the UI only places the string.
//!
//! Each unit's precision and label, and no "-0". Locale-aware decimal separators (SPEC-0001 R-23)
//! come in PLAN-0003 T4.

use crate::Unit;

/// The number of decimal places a unit is displayed with (SPEC-0001 § Supported units).
#[must_use]
pub const fn precision(unit: Unit) -> usize {
    match unit {
        Unit::Sg => 3,
        Unit::Liter
        | Unit::UsGallon
        | Unit::Kilogram
        | Unit::Pound
        | Unit::Ounce
        | Unit::Hour
        | Unit::LiterPerHour
        | Unit::UsGallonPerHour
        | Unit::Bar
        | Unit::Volumes => 2,
        Unit::UsFluidOunce
        | Unit::Gram
        | Unit::Celsius
        | Unit::Fahrenheit
        | Unit::Day
        | Unit::Psi
        | Unit::Plato
        | Unit::Brix
        | Unit::Srm
        | Unit::Lovibond
        | Unit::GramsPerLiter
        | Unit::Percent => 1,
        Unit::Milliliter | Unit::Minute | Unit::Kilopascal | Unit::Ebc => 0,
    }
}

/// Formats `value` (in `unit`) for display: rounded to the unit's precision and followed by its
/// label. SG is shown bare ("1.050", SPEC-0001 AC-18). A value that rounds to zero never shows a
/// minus sign.
#[must_use]
pub fn format(value: f64, unit: Unit) -> String {
    let number = without_negative_zero(format!("{value:.prec$}", prec = precision(unit)));
    if unit == Unit::Sg {
        number
    } else {
        format!("{number} {}", unit.label())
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
        // SPEC-0001 AC-20: the "Units (precision)" column of § Supported units, row by row, by
        // unit code. Every unit in the table appears exactly once.
        let expected = [
            ("l", 2),
            ("gal", 2),
            ("ml", 0),
            ("floz", 1),
            ("kg", 2),
            ("lb", 2),
            ("g", 1),
            ("oz", 2),
            ("C", 1),
            ("F", 1),
            ("min", 0),
            ("hr", 2),
            ("day", 1),
            ("l/hr", 2),
            ("gal/hr", 2),
            ("kPa", 0),
            ("bar", 2),
            ("psi", 1),
            ("sg", 3),
            ("plato", 1),
            ("brix", 1),
            ("SRM", 1),
            ("EBC", 0),
            ("Lovi", 1),
            ("vols", 2),
            ("g/l", 1),
            ("%", 1),
        ];
        assert_eq!(expected.len(), Unit::ALL.len());
        for (code, places) in expected {
            let unit = Unit::from_code(code).unwrap();
            assert_eq!(precision(unit), places, "{code}");
        }
    }

    #[test]
    fn every_unit_but_sg_shows_its_label() {
        assert_eq!(format(18.927_058_92, Unit::Liter), "18.93 L");
        assert_eq!(format(354.88, Unit::Milliliter), "355 mL");
        assert_eq!(format(19.685_039_37, Unit::Ebc), "20 EBC");
        assert_eq!(format(4.942, Unit::GramsPerLiter), "4.9 g/L");
        assert_eq!(format(12.0, Unit::UsFluidOunce), "12.0 fl oz");
        for unit in Unit::ALL {
            let shown = format(1.0, unit);
            assert_eq!(shown.ends_with(unit.label()), unit != Unit::Sg, "{unit:?}");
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
