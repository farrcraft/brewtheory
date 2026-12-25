//! Display formatting (ADR-0006, SPEC-0001 R-13 to R-15). The core owns formatting so that every
//! screen shows a value the same way; the UI only places the string.
//!
//! Each unit's precision and label, the locale's decimal separator (R-23), no thousands grouping, and
//! no "-0". The core never reads the locale itself: the caller passes a [`NumberFormat`].

use crate::Unit;

/// How numbers are written for the device's locale (SPEC-0001 R-23). The default uses ".".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumberFormat {
    decimal_separator: char,
}

impl NumberFormat {
    /// The format for a locale's decimal separator, as the platform reports it. Only "." and ","
    /// are supported; anything else falls back to "." (PLAN-0003 § Display and input).
    #[must_use]
    pub fn from_decimal_separator(separator: &str) -> Self {
        Self {
            decimal_separator: if separator == "," { ',' } else { '.' },
        }
    }

    /// The decimal separator: '.' or ','.
    #[must_use]
    pub const fn decimal_separator(self) -> char {
        self.decimal_separator
    }
}

impl Default for NumberFormat {
    fn default() -> Self {
        Self {
            decimal_separator: '.',
        }
    }
}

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

/// Formats `value` (in `unit`) for display: rounded to the unit's precision, written with the
/// locale's decimal separator and no grouping, and followed by its label. SG is shown bare
/// ("1.050", SPEC-0001 AC-18). A value that rounds to zero never shows a minus sign.
#[must_use]
pub fn format(value: f64, unit: Unit, number_format: NumberFormat) -> String {
    let number = format_number(value, unit, number_format);
    if unit == Unit::Sg {
        number
    } else {
        format!("{number} {}", unit.label())
    }
}

/// The number [`format`] shows, without the unit's label, for a place that shows the unit apart.
#[must_use]
pub fn format_number(value: f64, unit: Unit, number_format: NumberFormat) -> String {
    format_decimals(value, precision(unit), number_format)
}

/// `value` with `decimals` decimal places, written as [`format`] writes numbers. For the numbers on
/// a scale, which may have fewer decimals than the unit's precision (SPEC-0002 R-37).
#[must_use]
pub fn format_decimals(value: f64, decimals: usize, number_format: NumberFormat) -> String {
    let number = without_negative_zero(format!("{value:.decimals$}"));
    if number_format.decimal_separator == '.' {
        number
    } else {
        number.replace(
            '.',
            number_format.decimal_separator.encode_utf8(&mut [0; 4]),
        )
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

    /// [`super::format`] with the default "." separator.
    fn format(value: f64, unit: Unit) -> String {
        super::format(value, unit, NumberFormat::default())
    }

    #[test]
    fn uses_the_locale_separator_without_grouping() {
        // SPEC-0001 AC-29, as (value, unit, "." locale, "," locale).
        let cases = [
            (1.05, Unit::Sg, "1.050", "1,050"),
            (18.927, Unit::Liter, "18.93 L", "18,93 L"),
            (1000.0, Unit::Liter, "1000.00 L", "1000,00 L"),
            (1_234_567.891, Unit::Liter, "1234567.89 L", "1234567,89 L"),
            (-2.56, Unit::Plato, "-2.6 °P", "-2,6 °P"),
            (-0.04, Unit::Celsius, "0.0 °C", "0,0 °C"),
            (354.88, Unit::Milliliter, "355 mL", "355 mL"),
        ];
        let point = NumberFormat::from_decimal_separator(".");
        let comma = NumberFormat::from_decimal_separator(",");
        for (value, unit, with_point, with_comma) in cases {
            assert_eq!(super::format(value, unit, point), with_point);
            assert_eq!(super::format(value, unit, comma), with_comma);
        }
    }

    #[test]
    fn unsupported_separators_fall_back_to_a_point() {
        assert_eq!(
            NumberFormat::from_decimal_separator(",").decimal_separator(),
            ','
        );
        for separator in [".", "", "٫", " ", ",,", "x"] {
            assert_eq!(
                NumberFormat::from_decimal_separator(separator),
                NumberFormat::default(),
                "{separator:?}"
            );
        }
    }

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
    fn a_bare_number_is_the_displayed_value_without_its_label() {
        let comma = NumberFormat::from_decimal_separator(",");
        assert_eq!(format_number(18.927, Unit::Liter, comma), "18,93");
        assert_eq!(format_number(1.05, Unit::Sg, comma), "1,050");
        assert_eq!(
            format_number(-0.04, Unit::Celsius, NumberFormat::default()),
            "0.0"
        );
        for unit in Unit::ALL {
            let number = format_number(1.0, unit, comma);
            assert!(super::format(1.0, unit, comma).starts_with(&number));
        }
    }

    #[test]
    fn decimals_can_be_fewer_than_the_unit_precision() {
        let comma = NumberFormat::from_decimal_separator(",");
        assert_eq!(format_decimals(1.02, 2, comma), "1,02");
        assert_eq!(format_decimals(100.0, 0, comma), "100");
        assert_eq!(format_decimals(-0.4, 0, comma), "0");
    }

    #[test]
    fn never_shows_negative_zero() {
        assert_eq!(format(-0.04, Unit::Celsius), "0.0 °C");
        assert_eq!(format(-0.0, Unit::Plato), "0.0 °P");
        assert_eq!(format(-0.0004, Unit::Sg), "0.000");
        assert_eq!(format(-0.06, Unit::Celsius), "-0.1 °C");
    }
}
