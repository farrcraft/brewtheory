//! The calculators the app offers, with the parts of their definitions that never change.

use serde::Serialize;
use specta::Type;

use crate::boundary::UnitDto;
use crate::calculator::{Calculator, Group, Input, Method, Output};

/// A group of the home screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CalculatorGroupDto {
    /// The group's heading.
    pub name: String,
    /// Its calculators, in order. There is at least one.
    pub calculators: Vec<CalculatorDto>,
}

/// A calculator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CalculatorDto {
    /// The stable id that `evaluate_calculator` takes.
    pub id: String,
    pub name: String,
    /// One line in plain language.
    pub description: String,
    /// The input fields, in screen order.
    pub inputs: Vec<InputDto>,
    /// The results, the primary one first.
    pub outputs: Vec<OutputDto>,
}

/// An input field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct InputDto {
    pub id: String,
    pub label: String,
    pub help: Option<String>,
    /// The code of the quantity kind, whose preferred unit "use this unit by default" sets.
    pub kind: String,
    /// The units to choose from.
    pub units: Vec<UnitDto>,
}

/// A result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OutputDto {
    pub id: String,
    pub label: String,
    /// The code of the quantity kind, as for an input.
    pub kind: String,
    /// The units to choose from. A result with only one has no unit switch.
    pub units: Vec<UnitDto>,
    /// The models to choose from, the recommended one first. Empty for a unit conversion.
    pub models: Vec<ModelOptionDto>,
}

/// A model to choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ModelOptionDto {
    pub id: String,
    pub name: String,
}

impl CalculatorGroupDto {
    /// A group and its calculators.
    #[must_use]
    pub fn from_core(group: Group, calculators: &[&'static Calculator]) -> Self {
        Self {
            name: group.name().to_owned(),
            calculators: calculators.iter().copied().map(Into::into).collect(),
        }
    }
}

impl From<&'static Calculator> for CalculatorDto {
    fn from(calculator: &'static Calculator) -> Self {
        Self {
            id: calculator.id.to_owned(),
            name: calculator.name.to_owned(),
            description: calculator.description.to_owned(),
            inputs: calculator.inputs.iter().map(Into::into).collect(),
            outputs: calculator.outputs().map(Into::into).collect(),
        }
    }
}

impl From<&'static Input> for InputDto {
    fn from(input: &'static Input) -> Self {
        Self {
            id: input.id.to_owned(),
            label: input.label.to_owned(),
            help: input.help.map(str::to_owned),
            kind: input.kind.code().to_owned(),
            units: input.kind.units().iter().copied().map(Into::into).collect(),
        }
    }
}

impl From<&'static Output> for OutputDto {
    fn from(output: &'static Output) -> Self {
        let models = match &output.method {
            Method::Conversion { .. } => Vec::new(),
            Method::Formula {
                recommended,
                alternatives,
                ..
            } => std::iter::once(recommended)
                .chain(*alternatives)
                .map(|model| ModelOptionDto {
                    id: model.id.to_owned(),
                    name: model.name.to_owned(),
                })
                .collect(),
        };
        Self {
            id: output.id.to_owned(),
            label: output.label.to_owned(),
            kind: output.kind.code().to_owned(),
            units: output.units().iter().copied().map(Into::into).collect(),
            models,
        }
    }
}
