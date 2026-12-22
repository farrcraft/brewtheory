//! The shapes that cross the Rust–UI boundary (ADR-0003 Decisions 1, 3, and 5). They are owned by the app
//! crate and mapped from the core types, so the core stays free of serialization and binding concerns.

use std::collections::BTreeMap;

use bt_calc::{CalcError, CalcWarning};
use bt_units::UnitsError;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A value and its unit code, the boundary shape of every quantity (SPEC-0001 § Data & interoperability).
/// `unit` is a BeerJSON unit code such as `"sg"` or `"plato"`. It is a string, not an enum, because the core
/// owns the code table: an unknown code comes back as a `units.unknown_unit` error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct QuantityDto {
    /// The number, in `unit`.
    pub value: f64,
    /// The unit code.
    pub unit: String,
}

/// One parameter of a warning or error: a number or a string (such as a unit code).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(untagged)]
pub enum ParamDto {
    /// A number, in the unit that a sibling `unit` parameter names.
    Number(f64),
    /// A string, such as a unit code.
    Text(String),
}

/// The parameters of a warning or error, by name. Which names a code has is part of that code's contract.
pub type ParamsDto = BTreeMap<String, ParamDto>;

/// A warning: the value was computed but needs care (ADR-0003 Decision 3). The UI renders the text from the
/// code and its parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct WarningDto {
    /// A stable code, such as `calc.outside_validated_range`.
    pub code: String,
    /// The code's parameters.
    pub params: ParamsDto,
}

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

/// Builds a [`ParamsDto`] from name–value pairs.
pub fn params<const N: usize>(entries: [(&str, ParamDto); N]) -> ParamsDto {
    entries
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

impl From<f64> for ParamDto {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<&str> for ParamDto {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<&UnitsError> for ErrorDto {
    fn from(error: &UnitsError) -> Self {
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
}

impl From<&CalcError> for ErrorDto {
    fn from(error: &CalcError) -> Self {
        match error {
            CalcError::Units(units) => Self::from(units),
            _ => Self::internal(error),
        }
    }
}

impl From<&CalcWarning> for WarningDto {
    fn from(warning: &CalcWarning) -> Self {
        let params = match warning {
            CalcWarning::OutsideValidatedRange { range, actual } => params([
                ("unit", range.unit.code().into()),
                ("min", range.min.into()),
                ("max", range.max.into()),
                ("actual", (*actual).into()),
            ]),
            // A warning this crate doesn't know yet still reaches the UI by its code.
            _ => ParamsDto::new(),
        };
        Self {
            code: warning.code().to_owned(),
            params,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_units::{Unit, ValidatedRange};

    #[test]
    fn out_of_range_carries_its_limits_and_the_value() {
        let error = UnitsError::OutOfRange {
            unit: Unit::Sg,
            min: Some(0.95),
            max: Some(1.3),
            actual: 1.4,
        };
        assert_eq!(
            ErrorDto::from(&error),
            ErrorDto::new(
                "units.out_of_range",
                params([
                    ("unit", "sg".into()),
                    ("min", 0.95.into()),
                    ("max", 1.3.into()),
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
        let dto = ErrorDto::from(&error);
        assert!(dto.params.contains_key("min"));
        assert!(!dto.params.contains_key("max"));
    }

    #[test]
    fn unknown_units_and_unreadable_values_name_the_unit() {
        assert_eq!(
            ErrorDto::from(&UnitsError::NotANumber { unit: Unit::Sg }),
            ErrorDto::new("units.not_a_number", params([("unit", "sg".into())]))
        );
        assert_eq!(
            ErrorDto::from(&UnitsError::UnknownUnit("xyz".into())),
            ErrorDto::new("units.unknown_unit", params([("unit", "xyz".into())]))
        );
        assert_eq!(
            ErrorDto::from(&UnitsError::NotFinite { unit: Unit::Plato }),
            ErrorDto::new("units.not_finite", params([("unit", "plato".into())]))
        );
    }

    #[test]
    fn kind_errors_name_the_kind() {
        use bt_units::QuantityKind;
        assert_eq!(
            ErrorDto::from(&UnitsError::UnknownKind("volume".into())),
            ErrorDto::new("units.unknown_kind", params([("kind", "volume".into())]))
        );
        assert_eq!(
            ErrorDto::from(&UnitsError::UnitNotAllowed {
                kind: QuantityKind::MassSmall,
                unit: Unit::UsFluidOunce,
            }),
            ErrorDto::new(
                "units.unit_not_allowed",
                params([("kind", "mass_small".into()), ("unit", "floz".into())])
            )
        );
    }

    #[test]
    fn an_unknown_system_names_the_system() {
        assert_eq!(
            ErrorDto::from(&UnitsError::UnknownSystem("imperial".into())),
            ErrorDto::new(
                "units.unknown_system",
                params([("system", "imperial".into())])
            )
        );
    }

    #[test]
    fn calc_errors_keep_the_units_code() {
        let error = CalcError::from(UnitsError::NotFinite { unit: Unit::Plato });
        assert_eq!(ErrorDto::from(&error).code, "units.not_finite");
    }

    #[test]
    fn a_range_warning_states_the_range_and_the_value() {
        let warning = CalcWarning::OutsideValidatedRange {
            range: ValidatedRange::new(1.0, 1.129_13, Unit::Sg),
            actual: 1.14,
        };
        assert_eq!(
            WarningDto::from(&warning),
            WarningDto {
                code: "calc.outside_validated_range".into(),
                params: params([
                    ("unit", "sg".into()),
                    ("min", 1.0.into()),
                    ("max", 1.129_13.into()),
                    ("actual", 1.14.into()),
                ]),
            }
        );
    }

    #[test]
    fn params_serialize_as_plain_json_values() {
        let json = serde_json::to_string(&params([("unit", "sg".into()), ("actual", 1.4.into())]))
            .expect("serializes");
        assert_eq!(json, r#"{"actual":1.4,"unit":"sg"}"#);
    }
}
