//! Warnings: a value that was computed but needs care.

use bt_calc::CalcWarning;
use bt_units::{NumberFormat, format::format};
use serde::Serialize;
use specta::Type;

use super::{ParamsDto, params};

/// A warning: the value was computed but needs care (ADR-0003 Decision 3). The UI renders the text from the
/// code and its parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct WarningDto {
    /// A stable code, such as `calc.outside_validated_range`.
    pub code: String,
    /// The code's parameters.
    pub params: ParamsDto,
}

impl WarningDto {
    /// A `bt-calc` warning. A range warning also carries its range formatted by `number_format`, as an out-of-range
    /// error does.
    #[must_use]
    pub fn from_calc(warning: &CalcWarning, number_format: NumberFormat) -> Self {
        let params = match warning {
            CalcWarning::OutsideValidatedRange { range, actual } => params([
                ("unit", range.unit.code().into()),
                ("min", range.min.into()),
                ("max", range.max.into()),
                ("actual", (*actual).into()),
                (
                    "min_display",
                    format(range.min, range.unit, number_format).into(),
                ),
                (
                    "max_display",
                    format(range.max, range.unit, number_format).into(),
                ),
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
    fn a_range_warning_states_the_range_and_the_value() {
        let warning = CalcWarning::OutsideValidatedRange {
            range: ValidatedRange::new(1.0, 1.129_13, Unit::Sg),
            actual: 1.14,
        };
        assert_eq!(
            WarningDto::from_calc(&warning, NumberFormat::default()),
            WarningDto {
                code: "calc.outside_validated_range".into(),
                params: params([
                    ("unit", "sg".into()),
                    ("min", 1.0.into()),
                    ("max", 1.129_13.into()),
                    ("min_display", "1.000".into()),
                    ("max_display", "1.129".into()),
                    ("actual", 1.14.into()),
                ]),
            }
        );
    }
}
