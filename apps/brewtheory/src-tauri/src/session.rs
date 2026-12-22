//! The running app's session: what every command needs to know about the device and the brewer. For now that is only
//! the locale's number format; PLAN-0003 T7 adds the unit preferences and their store.
//!
//! The commands in [`crate::commands`] only forward to these methods, so tests can run them without a Tauri app.

use bt_units::{NumberFormat, QuantityKind, Unit, UnitsError, format::format};

use crate::dto::{
    ConversionInfoDto, ConvertedQuantityDto, ErrorDto, ParsedQuantityDto, QuantityDto, WarningDto,
};

/// The session state, managed by Tauri. The default writes numbers with ".".
#[derive(Debug, Clone, Default)]
pub struct Session {
    number_format: NumberFormat,
}

impl Session {
    /// A session that writes numbers as `number_format` does.
    #[must_use]
    pub const fn new(number_format: NumberFormat) -> Self {
        Self { number_format }
    }

    /// See [`crate::commands::parse_quantity`].
    ///
    /// # Errors
    /// As the command.
    pub fn parse_quantity(
        &self,
        text: &str,
        kind: &str,
        unit: &str,
    ) -> Result<ParsedQuantityDto, ErrorDto> {
        let kind = self.kind(kind)?;
        let unit = self.unit(unit)?;
        let quantity =
            bt_units::parse_quantity(text, kind, unit).map_err(|error| self.units_error(&error))?;
        Ok(ParsedQuantityDto {
            value: QuantityDto::new(quantity.value(), unit),
            display: format(quantity.value(), unit, self.number_format),
        })
    }

    /// See [`crate::commands::convert_quantity`].
    ///
    /// # Errors
    /// As the command.
    pub fn convert_quantity(
        &self,
        value: &QuantityDto,
        kind: &str,
        to: &str,
    ) -> Result<ConvertedQuantityDto, ErrorDto> {
        let kind = self.kind(kind)?;
        let from = self.unit(&value.unit)?;
        let to = self.unit(to)?;
        let converted = bt_calc::convert(kind, value.value, from, to)
            .map_err(|error| ErrorDto::from_calc(&error, self.number_format))?;
        let info =
            bt_calc::conversion_info(kind, from, to).map_err(|error| self.units_error(&error))?;
        Ok(ConvertedQuantityDto {
            value: QuantityDto::new(converted.value, to),
            display: format(converted.value, to, self.number_format),
            warnings: converted
                .warnings
                .iter()
                .map(|warning| WarningDto::from_calc(warning, self.number_format))
                .collect(),
            model: info.map(|info| info.model.to_owned()),
        })
    }

    /// See [`crate::commands::conversion_info`].
    ///
    /// # Errors
    /// As the command.
    pub fn conversion_info(
        &self,
        kind: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<ConversionInfoDto>, ErrorDto> {
        let kind = self.kind(kind)?;
        let from = self.unit(from)?;
        let to = self.unit(to)?;
        let info =
            bt_calc::conversion_info(kind, from, to).map_err(|error| self.units_error(&error))?;
        Ok(info.map(|info| ConversionInfoDto::from_core(&info, self.number_format)))
    }

    fn kind(&self, code: &str) -> Result<QuantityKind, ErrorDto> {
        QuantityKind::from_code(code).map_err(|error| self.units_error(&error))
    }

    fn unit(&self, code: &str) -> Result<Unit, ErrorDto> {
        Unit::from_code(code).map_err(|error| self.units_error(&error))
    }

    fn units_error(&self, error: &UnitsError) -> ErrorDto {
        ErrorDto::from_units(error, self.number_format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::params;

    fn us() -> Session {
        Session::default()
    }

    fn german() -> Session {
        Session::new(NumberFormat::from_decimal_separator(","))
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
        for (session, display) in [(us(), "1.050"), (german(), "1,050")] {
            for text in ["1.050", "1,050", " 1.05 "] {
                let parsed = session
                    .parse_quantity(text, "gravity", "sg")
                    .expect("parses");
                assert_eq!(parsed.value, quantity(1.05, "sg"), "{text}");
                assert_eq!(parsed.display, display, "{text}");
            }
        }
    }

    #[test]
    fn text_that_is_not_a_number_is_a_coded_error() {
        for text in ["", "abc", "NaN", "Infinity"] {
            let error = us()
                .parse_quantity(text, "volume_large", "l")
                .expect_err("rejected");
            assert_eq!(
                error,
                ErrorDto::new("units.not_a_number", params([("unit", "l".into())])),
                "{text}"
            );
        }
    }

    #[test]
    fn an_out_of_range_error_shows_its_limit_in_the_fields_unit_and_locale() {
        for (session, display) in [(us(), "-459.7 °F"), (german(), "-459,7 °F")] {
            let error = session
                .parse_quantity("-460", "temperature", "F")
                .expect_err("rejected");
            assert_eq!(error.code, "units.out_of_range");
            assert_eq!(error.params.get("min_display"), Some(&display.into()));
            assert!(!error.params.contains_key("max_display"));
        }
    }

    #[test]
    fn converts_with_the_cited_model() {
        let result = us()
            .convert_quantity(&quantity(1.050, "sg"), "gravity", "plato")
            .expect("converts");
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
        for (session, display) in [(us(), "18.93 L"), (german(), "18,93 L")] {
            let result = session
                .convert_quantity(&quantity(5.0, "gal"), "volume_large", "l")
                .expect("converts");
            assert_eq!(result.display, display);
            assert_eq!(result.model, None);
        }
    }

    #[test]
    fn a_unit_to_itself_keeps_the_value() {
        let result = us()
            .convert_quantity(&quantity(1.05, "sg"), "gravity", "sg")
            .expect("converts");
        assert_eq!(result.value, quantity(1.05, "sg"));
        assert_eq!(result.display, "1.050");
        assert_eq!(result.model, None);
    }

    #[test]
    fn outside_the_validated_range_warns_with_the_range() {
        let result = german()
            .convert_quantity(&quantity(1.140, "sg"), "gravity", "plato")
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
        let error = us()
            .convert_quantity(&quantity(1.4, "sg"), "gravity", "plato")
            .expect_err("rejected");
        assert_eq!(error.code, "units.out_of_range");
        assert_eq!(error.params.get("max_display"), Some(&"1.300".into()));
    }

    #[test]
    fn unknown_and_mismatched_codes_are_coded_errors() {
        let code = |value: &QuantityDto, kind, to| {
            us().convert_quantity(value, kind, to)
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
            us().conversion_info("gravity", "sg", "l")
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
                    let info = us()
                        .conversion_info(kind.code(), from.code(), to.code())
                        .expect("known units");
                    if from == to {
                        assert_eq!(info, None);
                        continue;
                    }
                    let info = info.expect("has metadata");
                    assert!(!info.source.is_empty());
                    assert!(info.validity.min.is_some() && info.validity.min_display.is_some());
                    let value = if *from == Unit::Sg { 1.05 } else { value };
                    let converted = us()
                        .convert_quantity(&quantity(value, from.code()), kind.code(), to.code())
                        .expect("converts");
                    assert_eq!(converted.model, Some(info.model));
                }
            }
        }
    }

    #[test]
    fn conversion_info_formats_its_range_and_is_none_for_exact_conversions() {
        let info = german()
            .conversion_info("gravity", "sg", "plato")
            .expect("known units")
            .expect("has metadata");
        assert_eq!(info.validity.unit, "sg");
        assert_eq!(info.validity.min_display.as_deref(), Some("1,000"));
        assert_eq!(info.validity.max_display.as_deref(), Some("1,129"));
        assert_eq!(us().conversion_info("volume_large", "l", "gal"), Ok(None));
    }
}
