//! What `evaluate` is asked: the form, and the brewer's settings.

use std::collections::BTreeMap;

use bt_calc::CalcError;
use bt_units::{NumberFormat, Unit, UnitPreferences};

use super::RawQuantity;

/// A calculator's form. An input or result that isn't in it is as it starts: the input at its default or else empty, and
/// both in their preferred unit.
#[derive(Debug, Clone, Default)]
pub struct Form {
    /// By input id.
    pub inputs: BTreeMap<String, InputRequest>,
    /// By result id.
    pub outputs: BTreeMap<String, OutputRequest>,
}

/// The state of an input field.
#[derive(Debug, Clone, PartialEq)]
pub struct InputRequest {
    pub entry: Entry,
    /// The unit to show the field in. `None` for the preferred one.
    pub unit: Option<Unit>,
}

/// What is in a field.
#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    /// Text the brewer is editing, read in the field's unit.
    Typed(String),
    /// A quantity that was entered before. It stays in its own unit however often the field's unit is switched, so
    /// nothing drifts (SPEC-0001 R-8).
    Held(RawQuantity),
}

/// One-off choices for a result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutputRequest {
    /// `None` for the preferred unit.
    pub unit: Option<Unit>,
    /// The model's id. `None` for the brewer's default, or else the recommended one.
    pub model: Option<String>,
}

/// The brewer's settings, which apply where the form makes no choice.
#[derive(Debug, Clone, Copy)]
pub struct Settings<'a> {
    pub preferences: &'a UnitPreferences,
    pub number_format: NumberFormat,
    /// This calculator's default models, as model ids by result id. One that isn't offered any more is ignored
    /// (SPEC-0002 R-35).
    pub default_models: &'a BTreeMap<String, String>,
}

/// Why a form can't be evaluated at all: a mistake in the request or in the calculator's definition, never in what the
/// brewer typed.
#[derive(Debug, Clone, PartialEq)]
pub enum EvaluateError {
    /// The calculator has no input with this id.
    UnknownInput(String),
    /// The calculator has no result with this id.
    UnknownOutput(String),
    /// The result has no model with this id.
    UnknownModel(String),
    /// The input or result with this id can't be in this unit.
    UnitNotOffered { id: &'static str, unit: Unit },
    /// The result's scale is missing for a unit, or defined wrongly.
    Scale(CalcError),
}
