//! Parsing, converting, and describing quantities for the UI: codes in, DTOs out. The rules are the core's; these
//! functions look up its codes and format its answers. They take the locale's [`NumberFormat`] rather than the session,
//! so tests can run them without an app.

use bt_units::{NumberFormat, QuantityKind, Unit, UnitsError, format::format};

use super::dto::{ConversionInfoDto, ConvertedQuantityDto, ParsedQuantityDto};
use crate::boundary::{ErrorDto, QuantityDto, WarningDto};

/// Reads `text` as a `kind` in `unit`.
///
/// # Errors
/// As the `parse_quantity` command.
pub fn parse_quantity(
    number_format: NumberFormat,
    text: &str,
    kind: &str,
    unit: &str,
) -> Result<ParsedQuantityDto, ErrorDto> {
    let coded = |error: UnitsError| ErrorDto::from_units(&error, number_format);
    let kind = QuantityKind::from_code(kind).map_err(coded)?;
    let unit = Unit::from_code(unit).map_err(coded)?;
    let quantity = bt_units::parse_quantity(text, kind, unit).map_err(coded)?;
    Ok(ParsedQuantityDto {
        value: QuantityDto::new(quantity.value(), unit),
        display: format(quantity.value(), unit, number_format),
    })
}

/// Converts `value`, a `kind`, to the unit `to`.
///
/// # Errors
/// As the `convert_quantity` command.
pub fn convert_quantity(
    number_format: NumberFormat,
    value: &QuantityDto,
    kind: &str,
    to: &str,
) -> Result<ConvertedQuantityDto, ErrorDto> {
    let coded = |error: UnitsError| ErrorDto::from_units(&error, number_format);
    let kind = QuantityKind::from_code(kind).map_err(coded)?;
    let from = Unit::from_code(&value.unit).map_err(coded)?;
    let to = Unit::from_code(to).map_err(coded)?;
    let converted = bt_calc::convert(kind, value.value, from, to)
        .map_err(|error| ErrorDto::from_calc(&error, number_format))?;
    let info = bt_calc::conversion_info(kind, from, to).map_err(coded)?;
    Ok(ConvertedQuantityDto {
        value: QuantityDto::new(converted.value, to),
        display: format(converted.value, to, number_format),
        warnings: converted
            .warnings
            .iter()
            .map(|warning| WarningDto::from_calc(warning, number_format))
            .collect(),
        model: info.map(|info| info.model.to_owned()),
    })
}

/// What the conversion of a `kind` from `from` to `to` rests on. `None` for an exact one.
///
/// # Errors
/// As the `conversion_info` command.
pub fn conversion_info(
    number_format: NumberFormat,
    kind: &str,
    from: &str,
    to: &str,
) -> Result<Option<ConversionInfoDto>, ErrorDto> {
    let coded = |error: UnitsError| ErrorDto::from_units(&error, number_format);
    let kind = QuantityKind::from_code(kind).map_err(coded)?;
    let from = Unit::from_code(from).map_err(coded)?;
    let to = Unit::from_code(to).map_err(coded)?;
    let info = bt_calc::conversion_info(kind, from, to).map_err(coded)?;
    Ok(info.map(|info| ConversionInfoDto::from_core(&info, number_format)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boundary::params;

    fn us() -> NumberFormat {
        NumberFormat::default()
    }

    fn german() -> NumberFormat {
        NumberFormat::from_decimal_separator(",")
    }

    fn quantity(value: f64, unit: &str) -> QuantityDto {
        QuantityDto {
            value,
            unit: unit.into(),
        }
    }

    #[test]
    fn either_separator_parses_and_the_display_follows_the_locale() {
        // SPEC-0001 AC-29 and AC-30 at the boundary.
        for (number_format, display) in [(us(), "1.050"), (german(), "1,050")] {
            for text in ["1.050", "1,050", " 1.05 "] {
                let parsed = parse_quantity(number_format, text, "gravity", "sg").expect("parses");
                assert_eq!(parsed.value, quantity(1.05, "sg"), "{text}");
                assert_eq!(parsed.display, display, "{text}");
            }
        }
    }

    #[test]
    fn text_that_is_not_a_number_is_a_coded_error() {
        for text in ["", "abc", "NaN", "Infinity"] {
            let error = parse_quantity(us(), text, "volume_large", "l").expect_err("rejected");
            assert_eq!(
                error,
                ErrorDto::new("units.not_a_number", params([("unit", "l".into())])),
                "{text}"
            );
        }
    }

    #[test]
    fn an_out_of_range_error_shows_its_limit_in_the_fields_unit_and_locale() {
        for (number_format, display) in [(us(), "-459.7 °F"), (german(), "-459,7 °F")] {
            let error =
                parse_quantity(number_format, "-460", "temperature", "F").expect_err("rejected");
            assert_eq!(error.code, "units.out_of_range");
            assert_eq!(error.params.get("min_display"), Some(&display.into()));
            assert!(!error.params.contains_key("max_display"));
        }
    }

    #[test]
    fn converts_with_the_cited_model() {
        let result =
            convert_quantity(us(), &quantity(1.050, "sg"), "gravity", "plato").expect("converts");
        assert_eq!(result.value.unit, "plato");
        assert!(
            (result.value.value - 12.39).abs() < 0.05,
            "{}",
            result.value.value
        );
        assert_eq!(result.display, "12.4 °P");
        assert!(result.warnings.is_empty());
        assert_eq!(result.model.as_deref(), Some("gravity.buhl_2023_eq41"));
    }

    #[test]
    fn exact_conversions_name_no_model_and_display_in_the_locale() {
        for (number_format, display) in [(us(), "18.93 L"), (german(), "18,93 L")] {
            let result =
                convert_quantity(number_format, &quantity(5.0, "gal"), "volume_large", "l")
                    .expect("converts");
            assert_eq!(result.display, display);
            assert_eq!(result.model, None);
        }
    }

    #[test]
    fn a_unit_to_itself_keeps_the_value() {
        let result =
            convert_quantity(us(), &quantity(1.05, "sg"), "gravity", "sg").expect("converts");
        assert_eq!(result.value, quantity(1.05, "sg"));
        assert_eq!(result.display, "1.050");
        assert_eq!(result.model, None);
    }

    #[test]
    fn outside_the_validated_range_warns_with_the_range() {
        let result = convert_quantity(german(), &quantity(1.140, "sg"), "gravity", "plato")
            .expect("converts");
        assert_eq!(result.display, "32,2 °P");
        let [warning] = result.warnings.as_slice() else {
            panic!("expected one warning, got {:?}", result.warnings);
        };
        assert_eq!(warning.code, "calc.outside_validated_range");
        assert_eq!(warning.params.get("min_display"), Some(&"1,000".into()));
        assert_eq!(warning.params.get("max_display"), Some(&"1,129".into()));
    }

    #[test]
    fn a_value_outside_the_physical_limits_does_not_convert() {
        let error =
            convert_quantity(us(), &quantity(1.4, "sg"), "gravity", "plato").expect_err("rejected");
        assert_eq!(error.code, "units.out_of_range");
        assert_eq!(error.params.get("max_display"), Some(&"1.300".into()));
    }

    #[test]
    fn unknown_and_mismatched_codes_are_coded_errors() {
        let code = |value: &QuantityDto, kind, to| {
            convert_quantity(us(), value, kind, to)
                .expect_err("rejected")
                .code
        };
        let liters = quantity(1.0, "l");
        assert_eq!(code(&liters, "volume", "gal"), "units.unknown_kind");
        assert_eq!(code(&liters, "volume_large", "xyz"), "units.unknown_unit");
        assert_eq!(
            code(&quantity(1.0, "xyz"), "volume_large", "l"),
            "units.unknown_unit"
        );
        assert_eq!(
            code(&liters, "volume_large", "kg"),
            "units.unit_not_allowed"
        );
        assert_eq!(
            conversion_info(us(), "gravity", "sg", "l")
                .expect_err("rejected")
                .code,
            "units.unit_not_allowed"
        );
    }

    #[test]
    fn every_non_linear_pair_has_a_source_and_a_range() {
        // SPEC-0001 AC-17 at the boundary. The model id matches the one the conversion reports.
        for (kind, value) in [
            (QuantityKind::Gravity, 5.0),
            (QuantityKind::Color, 5.0),
            (QuantityKind::Carbonation, 5.0),
        ] {
            for from in kind.units() {
                for to in kind.units() {
                    let info = conversion_info(us(), kind.code(), from.code(), to.code())
                        .expect("known units");
                    if from == to {
                        assert_eq!(info, None);
                        continue;
                    }
                    let info = info.expect("has metadata");
                    assert!(!info.source.is_empty());
                    assert!(info.validity.min.is_some() && info.validity.min_display.is_some());
                    let value = if *from == Unit::Sg { 1.05 } else { value };
                    let converted = convert_quantity(
                        us(),
                        &quantity(value, from.code()),
                        kind.code(),
                        to.code(),
                    )
                    .expect("converts");
                    assert_eq!(converted.model, Some(info.model));
                }
            }
        }
    }

    #[test]
    fn conversion_info_formats_its_range_and_is_none_for_exact_conversions() {
        let info = conversion_info(german(), "gravity", "sg", "plato")
            .expect("known units")
            .expect("has metadata");
        assert_eq!(info.validity.unit, "sg");
        assert_eq!(info.validity.min_display.as_deref(), Some("1,000"));
        assert_eq!(info.validity.max_display.as_deref(), Some("1,129"));
        assert_eq!(conversion_info(us(), "volume_large", "l", "gal"), Ok(None));
    }
}
