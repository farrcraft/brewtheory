//! The answer: everything a calculator's screen shows.

use bt_calc::{ConversionInfo, MarkerPlace, Scale};
use bt_units::NumberFormat;
use serde::Serialize;
use specta::Type;

use crate::boundary::{ErrorDto, QuantityDto, UnitDto, ValidityDto, WarningDto};
use crate::calculator::{
    ChosenModel, Evaluation, FieldAnswer, FieldState, Outcome, OutputAnswer, OutputWarning,
    Subject, Validated,
};

/// Everything a calculator's screen shows. It is one answer, so it can't mix old and new values (SPEC-0002 R-11).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct EvaluationDto {
    /// The fields, in the order of the definition.
    pub inputs: Vec<FieldDto>,
    /// The results, the primary one first.
    pub outputs: Vec<ResultDto>,
}

/// An input field.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FieldDto {
    /// The input's id.
    pub id: String,
    /// What the field shows, without the unit. Text that was typed comes back as it was.
    pub text: String,
    /// The unit the field is in. It isn't the one asked for if a held value can't be converted.
    pub unit: UnitDto,
    /// The number in the field as it was entered, to send back as a held entry. `null` if there is no number.
    pub quantity: Option<QuantityDto>,
    /// Why the field has no valid value. `null` for a valid field and for an empty one.
    pub error: Option<ErrorDto>,
    /// Whether the field takes values below zero, so it needs a keyboard with a minus sign.
    pub allows_negative: bool,
}

/// A result.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ResultDto {
    /// The result's id.
    pub id: String,
    pub unit: UnitDto,
    pub outcome: OutcomeDto,
    /// What the result rests on: a formula's model, or a unit conversion's. `null` for an exact conversion.
    pub model: Option<ModelDto>,
    /// The scale, which is there without a value too. `null` for a result that has none.
    pub scale: Option<ScaleDto>,
}

/// Whether a result has a value, and if not, why.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum OutcomeDto {
    Value {
        /// The value, unrounded.
        value: QuantityDto,
        /// The value as displayed, without its unit.
        number: String,
        /// Why the value needs care. One about a value on the screen has its id as the parameter `input` or `output`, and
        /// states its range in the unit shown there.
        warnings: Vec<WarningDto>,
    },
    /// The inputs with these ids are empty.
    Missing { inputs: Vec<String> },
    /// Nothing is missing, but the inputs with these ids are invalid.
    Blocked { inputs: Vec<String> },
    /// Every input is valid, but there is no result for them.
    Failed { error: ErrorDto },
}

/// The model in use, with what the formula detail says about it (SPEC-0002 R-13, R-18, R-19).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelDto {
    pub id: String,
    pub name: String,
    /// Whether it is the recommended model.
    pub is_recommended: bool,
    /// The id of the brewer's default model, if they have one. It may not be the one in use.
    pub brewers_default: Option<String>,
    /// The formula in plain text. `null` for a unit conversion.
    pub formula: Option<String>,
    /// What the formula's symbols mean.
    pub variables: Vec<VariableDto>,
    /// The source citation. Bibliographic text isn't localized.
    pub source: String,
    /// Codes of the notes to show, in order. The UI renders their text.
    pub notes: Vec<String>,
    /// The ranges it is validated over.
    pub validated: Vec<ValidatedDto>,
}

/// A symbol in a formula.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct VariableDto {
    pub symbol: String,
    pub meaning: String,
    /// The unit the formula takes it in, which may not be the one on the screen.
    pub unit: UnitDto,
}

/// A validated range, in the unit that its input or result is shown in.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ValidatedDto {
    /// The id of the input it limits, or `null` for the result itself.
    pub input: Option<String>,
    pub range: ValidityDto,
}

/// A scale to draw. Positions are percentages of the track's length, from its low end.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ScaleDto {
    /// From low to high. The first and the last are the ends, and have numbers.
    pub graduations: Vec<GraduationDto>,
    /// `null` while the result has no value.
    pub marker: Option<MarkerDto>,
    /// The parts outside the model's validated range, from low to high.
    pub untested: Vec<UntestedDto>,
}

/// One line on the track.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct GraduationDto {
    pub position: f64,
    /// Its number, without the unit. `null` for a minor graduation.
    pub label: Option<String>,
}

/// Where the result is.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct MarkerDto {
    /// A value beyond an end is at that end.
    pub position: f64,
    pub place: PlaceDto,
}

/// Whether a value is on its scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum PlaceDto {
    Within,
    Below,
    Above,
}

/// A part of the track.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct UntestedDto {
    pub start: f64,
    pub end: f64,
}

impl EvaluationDto {
    /// The core's answer, with its codes and with its numbers formatted by `number_format`.
    #[must_use]
    pub fn from_core(evaluation: &Evaluation, number_format: NumberFormat) -> Self {
        let Evaluation { inputs, outputs } = evaluation;
        Self {
            inputs: inputs
                .iter()
                .map(|field| FieldDto::from_core(field, number_format))
                .collect(),
            outputs: outputs
                .iter()
                .map(|output| ResultDto::from_core(output, number_format))
                .collect(),
        }
    }
}

impl FieldDto {
    fn from_core(field: &FieldAnswer, number_format: NumberFormat) -> Self {
        Self {
            id: field.id.to_owned(),
            text: field.text.clone(),
            unit: field.unit.into(),
            quantity: field
                .quantity()
                .map(|entered| QuantityDto::new(entered.value, entered.unit)),
            error: match &field.state {
                FieldState::Invalid(error) => Some(ErrorDto::from_units(error, number_format)),
                FieldState::Missing | FieldState::Valid(_) => None,
            },
            allows_negative: field.allows_negative(),
        }
    }
}

impl ResultDto {
    fn from_core(output: &OutputAnswer, number_format: NumberFormat) -> Self {
        let validated: Vec<ValidatedDto> = output
            .validated
            .iter()
            .map(|validated| ValidatedDto::from_core(validated, number_format))
            .collect();
        let model = match (output.model, output.conversion) {
            (Some(chosen), _) => Some(ModelDto::formula(chosen, validated)),
            (None, Some(info)) => Some(ModelDto::conversion(info, validated)),
            (None, None) => None,
        };
        Self {
            id: output.id.to_owned(),
            unit: output.unit.into(),
            outcome: OutcomeDto::from_core(output, number_format),
            model,
            scale: output.scale.as_ref().map(Into::into),
        }
    }
}

impl OutcomeDto {
    fn from_core(output: &OutputAnswer, number_format: NumberFormat) -> Self {
        let owned = |ids: &[&str]| ids.iter().map(|&id| id.to_owned()).collect();
        match &output.outcome {
            Outcome::Value {
                value,
                number,
                warnings,
            } => Self::Value {
                value: QuantityDto::new(*value, output.unit),
                number: number.clone(),
                warnings: warnings
                    .iter()
                    .map(|warning| warning_dto(warning, output.id, number_format))
                    .collect(),
            },
            Outcome::Missing(inputs) => Self::Missing {
                inputs: owned(inputs),
            },
            Outcome::Blocked(inputs) => Self::Blocked {
                inputs: owned(inputs),
            },
            Outcome::Failed(error) => Self::Failed {
                error: ErrorDto::from_calc(error, number_format),
            },
        }
    }
}

/// The warning, with the id of what it is about.
fn warning_dto(warning: &OutputWarning, output: &str, number_format: NumberFormat) -> WarningDto {
    let mut dto = WarningDto::from_calc(&warning.warning, number_format);
    let subject = warning.subject.map(|subject| match subject {
        Subject::Input(id) => ("input", id),
        Subject::Output => ("output", output),
    });
    if let Some((name, id)) = subject {
        dto.params.insert(name.to_owned(), id.into());
    }
    dto
}

impl ModelDto {
    fn formula(chosen: ChosenModel, validated: Vec<ValidatedDto>) -> Self {
        let model = chosen.model;
        Self {
            id: model.id.to_owned(),
            name: model.name.to_owned(),
            is_recommended: chosen.is_recommended,
            brewers_default: chosen.brewers_default.map(str::to_owned),
            formula: Some(model.formula.to_owned()),
            variables: model
                .variables
                .iter()
                .map(|variable| VariableDto {
                    symbol: variable.symbol.to_owned(),
                    meaning: variable.meaning.to_owned(),
                    unit: variable.unit.into(),
                })
                .collect(),
            source: model.source.to_owned(),
            notes: Vec::new(),
            validated,
        }
    }

    /// A unit conversion has one model, so there is nothing to choose.
    fn conversion(info: ConversionInfo, validated: Vec<ValidatedDto>) -> Self {
        Self {
            id: info.model.to_owned(),
            name: info.name.to_owned(),
            is_recommended: true,
            brewers_default: None,
            formula: None,
            variables: Vec::new(),
            source: info.source.to_owned(),
            notes: info.notes.iter().map(|&note| note.to_owned()).collect(),
            validated,
        }
    }
}

impl ValidatedDto {
    fn from_core(validated: &Validated, number_format: NumberFormat) -> Self {
        Self {
            input: match validated.subject {
                Subject::Input(id) => Some(id.to_owned()),
                Subject::Output => None,
            },
            range: ValidityDto::new(validated.limits, validated.unit, number_format),
        }
    }
}

impl From<&Scale> for ScaleDto {
    fn from(scale: &Scale) -> Self {
        Self {
            graduations: scale
                .graduations
                .iter()
                .map(|graduation| GraduationDto {
                    position: graduation.position,
                    label: graduation.label.clone(),
                })
                .collect(),
            marker: scale.marker.map(|marker| MarkerDto {
                position: marker.position,
                place: marker.place.into(),
            }),
            untested: scale
                .untested
                .iter()
                .map(|region| UntestedDto {
                    start: region.start,
                    end: region.end,
                })
                .collect(),
        }
    }
}

impl From<MarkerPlace> for PlaceDto {
    fn from(place: MarkerPlace) -> Self {
        match place {
            MarkerPlace::Within => Self::Within,
            MarkerPlace::Below => Self::Below,
            MarkerPlace::Above => Self::Above,
        }
    }
}
