//! The definition of a calculator: what its spec lists (SPEC-0002 R-32). The texts are English and shown as they are.

use std::slice;

use bt_calc::{Calculated, ScaleSpec};
use bt_units::{Limits, QuantityKind, Unit};

use super::{ComputeError, RawQuantity, Values};

/// A calculator. Its ids are stable, because the stored state uses them.
#[derive(Debug)]
pub struct Calculator {
    /// Unique among all calculators.
    pub id: &'static str,
    pub name: &'static str,
    pub group: Group,
    /// One line in plain language (R-1, R-6).
    pub description: &'static str,
    /// The fields, in screen order.
    pub inputs: &'static [Input],
    /// The number the brewer came for (R-7).
    pub primary: Output,
    /// The primary result's scale.
    pub scale: OutputScale,
    /// The other results, in screen order. They have no scale (R-36).
    pub secondary: &'static [Output],
}

impl Calculator {
    /// Every result, the primary one first.
    pub fn outputs(&'static self) -> impl Iterator<Item = &'static Output> {
        slice::from_ref(&self.primary).iter().chain(self.secondary)
    }
}

/// The groups of the home screen, in its order (R-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    UnitConversion,
    GravityAndAbv,
    Carbonation,
    Yeast,
    /// Tools for testing the app, which release builds don't have.
    Development,
}

impl Group {
    /// The group's heading.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::UnitConversion => "Unit conversion",
            Self::GravityAndAbv => "Gravity & ABV",
            Self::Carbonation => "Carbonation",
            Self::Yeast => "Yeast",
            Self::Development => "Development",
        }
    }
}

/// An input field.
#[derive(Debug)]
pub struct Input {
    /// Unique in the calculator.
    pub id: &'static str,
    pub label: &'static str,
    pub help: Option<&'static str>,
    /// What it measures, which gives its units and physical limits.
    pub kind: QuantityKind,
    /// The value the field starts with, if it doesn't start empty (R-8).
    pub default: Option<RawQuantity>,
}

/// A result. (The spec's word is "result"; the type isn't called that because of Rust's `Result`.)
#[derive(Debug)]
pub struct Output {
    /// Unique in the calculator.
    pub id: &'static str,
    pub label: &'static str,
    pub kind: QuantityKind,
    /// The only unit the result is shown in, such as °P for "Gravity in °P". `None` for the preferred unit, which the
    /// brewer can switch.
    pub fixed_unit: Option<Unit>,
    pub method: Method,
}

impl Output {
    /// The units the result can be shown in.
    #[must_use]
    pub fn units(&'static self) -> &'static [Unit] {
        match &self.fixed_unit {
            Some(unit) => slice::from_ref(unit),
            None => self.kind.units(),
        }
    }

    /// The models to choose from, the recommended one first. None for a unit conversion.
    pub fn models(&'static self) -> impl Iterator<Item = &'static Model> {
        let (recommended, alternatives) = match &self.method {
            Method::Conversion { .. } => (None, &[][..]),
            Method::Formula {
                recommended,
                alternatives,
                ..
            } => (Some(recommended), *alternatives),
        };
        recommended.into_iter().chain(alternatives)
    }

    /// The ids of the inputs the result needs. It has no value until each one is valid (R-9 to R-11).
    #[must_use]
    pub fn depends_on(&'static self) -> &'static [&'static str] {
        match &self.method {
            Method::Conversion { input } => slice::from_ref(input),
            Method::Formula { inputs, .. } => inputs,
        }
    }
}

/// How a result comes from the inputs.
#[derive(Debug)]
pub enum Method {
    /// The input itself, in the result's unit. The core has the conversion's source and validated range (R-13).
    Conversion { input: &'static str },
    /// A formula, with one model or several competing ones (R-17).
    Formula {
        /// The inputs every model needs.
        inputs: &'static [&'static str],
        /// The model used until the brewer chooses another.
        recommended: Model,
        /// The models offered besides it.
        alternatives: &'static [Model],
    },
}

/// A model, with what the formula detail says about it (R-13).
#[derive(Debug)]
pub struct Model {
    /// Unique in the result. Stored as the brewer's default model, so it is never renamed.
    pub id: &'static str,
    pub name: &'static str,
    /// The formula in plain Unicode text.
    pub formula: &'static str,
    /// What the formula's symbols mean.
    pub variables: &'static [Variable],
    /// The citation: author, title, year, and equation or table.
    pub source: &'static str,
    /// The ranges the model is validated over. A quantity with no entry has no stated range. `compute` gives the warnings.
    pub validated: &'static [Validated],
    /// Computes the result in any unit of its kind.
    pub compute: fn(&Values) -> Result<Calculated<RawQuantity>, ComputeError>,
}

impl Model {
    /// The validated range on the result's own quantity, which its scale can show (R-40).
    #[must_use]
    pub fn output_validity(&self) -> Option<(Limits, Unit)> {
        self.validated
            .iter()
            .find(|validated| matches!(validated.subject, Subject::Output))
            .map(|validated| (validated.limits, validated.unit))
    }
}

/// A symbol in a formula.
#[derive(Debug)]
pub struct Variable {
    pub symbol: &'static str,
    pub meaning: &'static str,
    /// The unit the formula takes it in, whatever unit the screen shows.
    pub unit: Unit,
}

/// A validated range of a model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Validated {
    pub subject: Subject,
    pub limits: Limits,
    pub unit: Unit,
}

/// What a validated range limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    /// The input with this id.
    Input(&'static str),
    /// The result itself.
    Output,
}

/// The scale of a primary result.
#[derive(Debug)]
pub enum OutputScale {
    /// One scale for each unit the result can be shown in (R-38).
    PerUnit(&'static [ScaleSpec]),
    /// No range would be meaningful, for this reason (R-36).
    None { reason: &'static str },
}
