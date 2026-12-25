//! Reading the text of an input field (SPEC-0001 R-10, R-11, R-23). Parsing lives in the core so that
//! the UI never decides what "1,050" means.

use crate::{Quantity, QuantityKind, Unit, UnitsError};

/// Reads `text` as a value of `kind` in `unit`, checked against the kind's physical limits.
///
/// The text is a plain decimal number with an optional sign, and surrounding whitespace is ignored.
/// Both "." and "," are decimal separators in every locale, and there is no grouping, so "1,050" is
/// always 1.050 and "1,000.5" is rejected. Exponents ("1e3") are rejected too.
///
/// # Errors
/// - [`UnitsError::NotANumber`] if `text` isn't such a number ("", "abc", "NaN", "Infinity").
/// - [`UnitsError::NotFinite`] if the number is too large to represent.
/// - [`UnitsError::UnitNotAllowed`] if `unit` isn't one of the kind's units.
/// - [`UnitsError::OutOfRange`] if the value is outside the kind's physical limits.
///   [`UnitsError::limits_display`] formats them for the field.
pub fn parse_quantity(text: &str, kind: QuantityKind, unit: Unit) -> Result<Quantity, UnitsError> {
    let value = parse_decimal(text).ok_or(UnitsError::NotANumber { unit })?;
    Quantity::new(kind, value, unit)
}

/// Reads `text` as [`parse_quantity`] does, without checking physical limits. An out-of-range input
/// is still a number: it is stored, and restored with its error (SPEC-0002 R-34). `unit` is the
/// field's unit, for the errors.
///
/// # Errors
/// - [`UnitsError::NotANumber`] if `text` isn't a plain decimal number.
/// - [`UnitsError::NotFinite`] if the number is too large to represent.
pub fn parse_number(text: &str, unit: Unit) -> Result<f64, UnitsError> {
    let value = parse_decimal(text).ok_or(UnitsError::NotANumber { unit })?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(UnitsError::NotFinite { unit })
    }
}

/// The number in `text`, or `None` if it isn't a plain decimal. The characters are checked first
/// because `f64::from_str` also accepts exponents, "NaN", and "Infinity".
fn parse_decimal(text: &str) -> Option<f64> {
    let normalized = text.trim().replace(',', ".");
    let unsigned = normalized
        .strip_prefix(['+', '-'])
        .unwrap_or(normalized.as_str());
    if !unsigned.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    // This rejects what is left: no digits, or more than one separator.
    normalized.parse().ok()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::format::{NumberFormat, format};
    use QuantityKind as K;

    fn value(text: &str, kind: K, unit: Unit) -> f64 {
        parse_quantity(text, kind, unit).unwrap().value()
    }

    #[test]
    fn point_and_comma_are_both_decimal_separators() {
        // SPEC-0001 AC-30. The locale isn't a parameter, so the result can't depend on it.
        for text in ["1.050", "1,050", " 1,050\t", "+1.05", "\u{a0}1.050\u{a0}"] {
            let gravity = parse_quantity(text, K::Gravity, Unit::Sg).unwrap();
            approx::assert_relative_eq!(gravity.value(), 1.050);
            assert_eq!(gravity.kind(), K::Gravity);
            assert_eq!(gravity.unit(), Unit::Sg);
        }
    }

    #[test]
    fn plain_decimals_are_read() {
        let cases = [
            ("5", 5.0),
            (".5", 0.5),
            ("5,", 5.0),
            ("-40", -40.0),
            ("007", 7.0),
        ];
        for (text, expected) in cases {
            approx::assert_relative_eq!(value(text, K::Temperature, Unit::Celsius), expected);
        }
    }

    #[test]
    fn text_that_is_not_a_plain_number_is_rejected() {
        // SPEC-0001 AC-14, then grouping, exponents, and other near misses.
        let texts = [
            "",
            "abc",
            "NaN",
            "Infinity",
            "   ",
            "nan",
            "inf",
            "-inf",
            "1,000.5",
            "1.000,5",
            "1,000,000",
            "1 000",
            "1e3",
            "0x10",
            ".",
            ",",
            "-",
            "+",
            "--5",
            "+-5",
            "- 5",
            "5-",
            "5 L",
            "٣",
        ];
        for text in texts {
            let error = parse_quantity(text, K::TemperatureDifference, Unit::Celsius).unwrap_err();
            assert_eq!(
                error,
                UnitsError::NotANumber {
                    unit: Unit::Celsius
                },
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_number_too_large_to_represent_is_rejected() {
        assert_eq!(
            parse_quantity(&"9".repeat(400), K::VolumeLarge, Unit::Liter),
            Err(UnitsError::NotFinite { unit: Unit::Liter })
        );
    }

    #[test]
    fn a_bare_number_has_no_limits() {
        for (text, expected) in [("1,350", 1.35), ("-300", -300.0)] {
            let read = parse_number(text, Unit::Sg).unwrap();
            approx::assert_relative_eq!(read, expected);
        }
        let unit = Unit::Sg;
        for text in ["", "1.0.5", "1e3", "NaN"] {
            assert_eq!(
                parse_number(text, unit),
                Err(UnitsError::NotANumber { unit }),
                "{text:?}"
            );
        }
        assert_eq!(
            parse_number(&"9".repeat(400), unit),
            Err(UnitsError::NotFinite { unit })
        );
    }

    #[test]
    fn a_unit_of_another_kind_is_rejected() {
        assert_eq!(
            parse_quantity("5", K::MassSmall, Unit::Liter),
            Err(UnitsError::UnitNotAllowed {
                kind: K::MassSmall,
                unit: Unit::Liter
            })
        );
    }

    #[test]
    fn out_of_range_text_states_the_limits_in_the_field_unit_and_locale() {
        // SPEC-0001 AC-15, as (text, kind, unit, min, max) with a "." locale.
        let cases = [
            ("-1", K::VolumeLarge, Unit::Liter, Some("0.00 L"), None),
            (
                "-300",
                K::Temperature,
                Unit::Celsius,
                Some("-273.1 °C"),
                None,
            ),
            (
                "-460",
                K::Temperature,
                Unit::Fahrenheit,
                Some("-459.7 °F"),
                None,
            ),
            ("1.350", K::Gravity, Unit::Sg, Some("0.950"), Some("1.300")),
            ("0.3", K::Color, Unit::Lovibond, Some("0.6 °L"), None),
            (
                "101",
                K::Percentage,
                Unit::Percent,
                Some("0.0 %"),
                Some("100.0 %"),
            ),
        ];
        for (text, kind, unit, min, max) in cases {
            let error = parse_quantity(text, kind, unit).unwrap_err();
            assert_eq!(error.code(), "units.out_of_range", "{text}");
            let point = error.limits_display(NumberFormat::default()).unwrap();
            assert_eq!(point.min.as_deref(), min, "{text}");
            assert_eq!(point.max.as_deref(), max, "{text}");
            let comma = error
                .limits_display(NumberFormat::from_decimal_separator(","))
                .unwrap();
            assert_eq!(comma.min, min.map(|m| m.replace('.', ",")), "{text}");
            assert_eq!(comma.max, max.map(|m| m.replace('.', ",")), "{text}");
        }
    }

    #[test]
    fn other_errors_have_no_limits() {
        let error = parse_quantity("abc", K::Gravity, Unit::Sg).unwrap_err();
        assert_eq!(error.limits_display(NumberFormat::default()), None);
    }

    proptest! {
        /// Displayed numbers read back, in either locale, to within the display rounding.
        #[test]
        fn displayed_numbers_read_back(number in -1.0e6..1.0e6_f64, comma in any::<bool>()) {
            let separator = if comma { "," } else { "." };
            let shown = format(
                number,
                Unit::Celsius,
                NumberFormat::from_decimal_separator(separator),
            );
            let text = shown.strip_suffix("°C").unwrap();
            let read = value(text, K::TemperatureDifference, Unit::Celsius);
            prop_assert!((read - number).abs() <= 0.05 + 1e-9, "{number} -> {shown} -> {read}");
        }

        /// No text panics.
        #[test]
        fn any_text_is_handled(text in ".*") {
            let _ = parse_quantity(&text, K::Gravity, Unit::Sg);
        }
    }
}
