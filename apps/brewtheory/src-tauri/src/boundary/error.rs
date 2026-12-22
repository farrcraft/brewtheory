//! Errors: a command that couldn't produce a value.

use bt_calc::CalcError;
use bt_units::{NumberFormat, UnitsError};
use serde::Serialize;
use specta::Type;

use super::{ParamsDto, params};

/// An error: the command couldn't produce a value (ADR-0003 Decision 3). The UI renders the text from the
/// code and its parameters. Internal failures carry only [`ErrorDto::INTERNAL`]; the details are logged.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ErrorDto {
    /// A stable code, such as `units.out_of_range`.
    pub code: String,
    /// The code's parameters.
    pub params: ParamsDto,
}

impl ErrorDto {
    /// The generic code for a failure the user can't act on. The TypeScript command client uses the same
    /// code when an invocation fails before reaching a command (for example, malformed arguments).
    pub const INTERNAL: &str = "app.internal";

    /// An error with `code` and `params`.
    #[must_use]
    pub fn new(code: &str, params: ParamsDto) -> Self {
        Self {
            code: code.to_owned(),
            params,
        }
    }

    /// The generic internal error. `detail` is logged on the Rust side and never sent to the UI.
    #[must_use]
    pub fn internal(detail: &dyn std::fmt::Debug) -> Self {
        // A logging adapter arrives with the first plan that needs one; until then stderr is the log.
        eprintln!("internal error: {detail:?}");
        Self::new(Self::INTERNAL, ParamsDto::new())
    }
}

impl ErrorDto {
    /// A `bt-units` error. An out-of-range error also carries its limits formatted by `number_format`, as
    /// `min_display` and `max_display`, because the UI never rounds (SPEC-0001 R-11, R-15).
    #[must_use]
    pub fn from_units(error: &UnitsError, number_format: NumberFormat) -> Self {
        let code = error.code();
        match error {
            UnitsError::NotANumber { unit } | UnitsError::NotFinite { unit } => {
                Self::new(code, params([("unit", unit.code().into())]))
            }
            UnitsError::OutOfRange {
                unit,
                min,
                max,
                actual,
            } => {
                let mut params =
                    params([("unit", unit.code().into()), ("actual", (*actual).into())]);
                if let Some(min) = min {
                    params.insert("min".into(), (*min).into());
                }
                if let Some(max) = max {
                    params.insert("max".into(), (*max).into());
                }
                if let Some(limits) = error.limits_display(number_format) {
                    let displays = [("min_display", limits.min), ("max_display", limits.max)];
                    for (name, display) in displays {
                        if let Some(display) = display {
                            params.insert(name.into(), display.into());
                        }
                    }
                }
                Self::new(code, params)
            }
            UnitsError::UnknownUnit(unit) => {
                Self::new(code, params([("unit", unit.as_str().into())]))
            }
            UnitsError::UnknownKind(kind) => {
                Self::new(code, params([("kind", kind.as_str().into())]))
            }
            UnitsError::UnknownSystem(system) => {
                Self::new(code, params([("system", system.as_str().into())]))
            }
            UnitsError::UnitNotAllowed { kind, unit } => Self::new(
                code,
                params([("kind", kind.code().into()), ("unit", unit.code().into())]),
            ),
            _ => Self::internal(error),
        }
    }

    /// A `bt-calc` error. A wrapped `bt-units` error maps as [`Self::from_units`] does.
    #[must_use]
    pub fn from_calc(error: &CalcError, number_format: NumberFormat) -> Self {
        match error {
            CalcError::Units(units) => Self::from_units(units, number_format),
            _ => Self::internal(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_units::Unit;

    fn us() -> NumberFormat {
        NumberFormat::default()
    }

    #[test]
    fn out_of_range_carries_its_limits_and_the_value() {
        let error = UnitsError::OutOfRange {
            unit: Unit::Sg,
            min: Some(0.95),
            max: Some(1.3),
            actual: 1.4,
        };
        assert_eq!(
            ErrorDto::from_units(&error, us()),
            ErrorDto::new(
                "units.out_of_range",
                params([
                    ("unit", "sg".into()),
                    ("min", 0.95.into()),
                    ("max", 1.3.into()),
                    ("min_display", "0.950".into()),
                    ("max_display", "1.300".into()),
                    ("actual", 1.4.into()),
                ])
            )
        );
    }

    #[test]
    fn a_missing_limit_is_left_out() {
        let error = UnitsError::OutOfRange {
            unit: Unit::Celsius,
            min: Some(-273.15),
            max: None,
            actual: -300.0,
        };
        let dto = ErrorDto::from_units(&error, us());
        assert!(dto.params.contains_key("min"));
        assert!(!dto.params.contains_key("max"));
    }

    #[test]
    fn unknown_units_and_unreadable_values_name_the_unit() {
        assert_eq!(
            ErrorDto::from_units(&UnitsError::NotANumber { unit: Unit::Sg }, us()),
            ErrorDto::new("units.not_a_number", params([("unit", "sg".into())]))
        );
        assert_eq!(
            ErrorDto::from_units(&UnitsError::UnknownUnit("xyz".into()), us()),
            ErrorDto::new("units.unknown_unit", params([("unit", "xyz".into())]))
        );
        assert_eq!(
            ErrorDto::from_units(&UnitsError::NotFinite { unit: Unit::Plato }, us()),
            ErrorDto::new("units.not_finite", params([("unit", "plato".into())]))
        );
    }

    #[test]
    fn kind_errors_name_the_kind() {
        use bt_units::QuantityKind;
        assert_eq!(
            ErrorDto::from_units(&UnitsError::UnknownKind("volume".into()), us()),
            ErrorDto::new("units.unknown_kind", params([("kind", "volume".into())]))
        );
        assert_eq!(
            ErrorDto::from_units(
                &UnitsError::UnitNotAllowed {
                    kind: QuantityKind::MassSmall,
                    unit: Unit::UsFluidOunce,
                },
                us()
            ),
            ErrorDto::new(
                "units.unit_not_allowed",
                params([("kind", "mass_small".into()), ("unit", "floz".into())])
            )
        );
    }

    #[test]
    fn an_unknown_system_names_the_system() {
        assert_eq!(
            ErrorDto::from_units(&UnitsError::UnknownSystem("imperial".into()), us()),
            ErrorDto::new(
                "units.unknown_system",
                params([("system", "imperial".into())])
            )
        );
    }

    #[test]
    fn calc_errors_keep_the_units_code() {
        let error = CalcError::from(UnitsError::NotFinite { unit: Unit::Plato });
        assert_eq!(ErrorDto::from_calc(&error, us()).code, "units.not_finite");
    }
}
