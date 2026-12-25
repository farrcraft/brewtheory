//! Every error, warning, and note that can reach the UI, with real parameters. A test in `src/messages/` requires a text
//! for each one (SPEC-0002 R-16), so a code can't be added in Rust and forgotten in the UI.

use std::collections::BTreeSet;

use brewtheory_lib::boundary::{ErrorDto, ParamsDto, WarningDto};
use brewtheory_lib::{calculators, preferences};
use bt_calc::{CalcWarning, conversion_info};
use bt_units::{NumberFormat, QuantityKind, Unit, UnitsError, ValidatedRange};
use serde::Serialize;

use super::FixtureFile;

/// Where the UI shows a message.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum Place {
    /// At an input field.
    Field,
    /// In place of a result that couldn't be computed from valid inputs.
    Result,
    /// After a command that failed as a whole.
    Command,
    /// Next to a result.
    Warning,
    /// In the formula detail of a unit conversion.
    Note,
}

#[derive(Serialize)]
struct Message {
    place: Place,
    code: String,
    params: ParamsDto,
}

pub fn files() -> Vec<FixtureFile> {
    let messages: Vec<Message> = [
        errors(Place::Field, field_errors()),
        errors(Place::Result, result_errors()),
        errors(Place::Command, command_errors()),
        warnings(),
        notes(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let listed: BTreeSet<&str> = messages
        .iter()
        .map(|message| message.code.as_str())
        .collect();
    for code in UnitsError::CODES.iter().chain(&CalcWarning::CODES) {
        assert!(listed.contains(code), "add an example of `{code}` here");
    }
    vec![FixtureFile::new("messages/fixtures/codes.json", &messages)]
}

fn errors(place: Place, errors: Vec<ErrorDto>) -> Vec<Message> {
    errors
        .into_iter()
        .map(|ErrorDto { code, params }| Message {
            place,
            code,
            params,
        })
        .collect()
}

fn units_error(error: &UnitsError) -> ErrorDto {
    ErrorDto::from_units(error, NumberFormat::default())
}

/// What a calculator's field can hold instead of a valid value.
fn field_errors() -> Vec<ErrorDto> {
    [
        UnitsError::NotANumber { unit: Unit::Sg },
        UnitsError::NotFinite { unit: Unit::Sg },
        out_of_range(QuantityKind::Temperature, Unit::Fahrenheit, -460.0),
        out_of_range(QuantityKind::Gravity, Unit::Sg, 1.35),
    ]
    .iter()
    .map(units_error)
    .collect()
}

fn result_errors() -> Vec<ErrorDto> {
    vec![
        units_error(&UnitsError::NotFinite {
            unit: Unit::Celsius,
        }),
        units_error(&out_of_range(QuantityKind::Gravity, Unit::Sg, 1.35)),
        ErrorDto::new(ErrorDto::INTERNAL, ParamsDto::new()),
    ]
}

fn command_errors() -> Vec<ErrorDto> {
    let mistakes = [
        UnitsError::UnknownUnit("xyz".into()),
        UnitsError::UnknownKind("xyz".into()),
        UnitsError::UnknownSystem("xyz".into()),
        UnitsError::UnitNotAllowed {
            kind: QuantityKind::Gravity,
            unit: Unit::Liter,
        },
    ];
    let own_codes = [
        ErrorDto::INTERNAL,
        calculators::UNKNOWN_CALCULATOR,
        calculators::SAVE_FAILED,
        preferences::SAVE_FAILED,
    ];
    mistakes
        .iter()
        .map(units_error)
        .chain(own_codes.map(|code| ErrorDto::new(code, ParamsDto::new())))
        .collect()
}

/// The error for a value outside the real limits of its kind.
fn out_of_range(kind: QuantityKind, unit: Unit, actual: f64) -> UnitsError {
    let limits = kind.limits(unit).expect("a unit of the kind");
    UnitsError::OutOfRange {
        unit,
        min: limits.min,
        max: limits.max,
        actual,
    }
}

fn warnings() -> Vec<Message> {
    let warning = CalcWarning::OutsideValidatedRange {
        range: ValidatedRange::new(20.0, 60.0, Unit::Celsius),
        actual: 65.0,
    };
    let WarningDto { code, params } = WarningDto::from_calc(&warning, NumberFormat::default());
    vec![Message {
        place: Place::Warning,
        code,
        params,
    }]
}

/// The notes of every conversion between two units of a kind.
fn notes() -> Vec<Message> {
    let mut codes: BTreeSet<&str> = BTreeSet::new();
    for kind in QuantityKind::ALL {
        for &from in kind.units() {
            for &to in kind.units() {
                let info = conversion_info(kind, from, to).expect("both are units of the kind");
                codes.extend(info.map_or(&[][..], |info| info.notes));
            }
        }
    }
    codes
        .into_iter()
        .map(|code| Message {
            place: Place::Note,
            code: code.to_owned(),
            params: ParamsDto::new(),
        })
        .collect()
}
