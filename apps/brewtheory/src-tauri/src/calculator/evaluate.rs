//! Evaluating a calculator: a whole form in, the whole screen's state out, so an answer can't mix old and new values
//! (SPEC-0002 R-11; PLAN-0004 § One command evaluates a calculator).

use bt_calc::{
    CalcError, CalcWarning, Calculated, ConversionInfo, Scale, conversion_info, convert,
};
use bt_units::format::format_number;
use bt_units::{Unit, UnitsError};

use super::{
    Calculator, ComputeError, FieldAnswer, FieldState, Form, Method, Model, Output, OutputRequest,
    OutputScale, OutputWarning, RawQuantity, Settings, Subject, Validated, Values, ranges::Screen,
};

/// Everything a calculator's screen shows.
#[derive(Debug, Clone)]
pub struct Evaluation {
    /// The fields, in the definition's order.
    pub inputs: Vec<FieldAnswer>,
    /// The results, the primary one first.
    pub outputs: Vec<OutputAnswer>,
}

/// A result as the screen shows it.
#[derive(Debug, Clone)]
pub struct OutputAnswer {
    /// The result's id.
    pub id: &'static str,
    pub unit: Unit,
    pub outcome: Outcome,
    /// The model in use. `None` for a unit conversion.
    pub model: Option<ChosenModel>,
    /// What a unit conversion rests on. `None` for a formula, and for a conversion that is exact.
    pub conversion: Option<ConversionInfo>,
    /// The ranges the model or the conversion is validated over, each in the unit its subject is shown in.
    pub validated: Vec<Validated>,
    /// The scale, which is there without a value too (R-41). `None` for a result that has none.
    pub scale: Option<Scale>,
}

/// Whether a result has a value, and if not, why.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Value {
        /// Unrounded, in the result's unit.
        value: f64,
        /// The value as displayed, without its unit.
        number: String,
        warnings: Vec<OutputWarning>,
    },
    /// These inputs are empty (R-10). Others may be invalid as well, which their fields say.
    Missing(Vec<&'static str>),
    /// Nothing is missing, but these inputs are invalid (R-11).
    Blocked(Vec<&'static str>),
    /// Every input is valid, but there is no result for them.
    Failed(CalcError),
}

/// The model in use for a result.
#[derive(Debug, Clone, Copy)]
pub struct ChosenModel {
    pub model: &'static Model,
    /// Whether it is the recommended one.
    pub is_recommended: bool,
    /// The id of the brewer's default model, if they have one that is offered. It may not be the one in use (R-19).
    pub brewers_default: Option<&'static str>,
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

/// Evaluates `calculator` for `form`.
///
/// # Errors
/// Only for a mistake in the request or in the definition. What the brewer typed is never an error here: it is in the
/// answer.
pub fn evaluate(
    calculator: &'static Calculator,
    form: &Form,
    settings: &Settings<'_>,
) -> Result<Evaluation, EvaluateError> {
    reject_unknown_ids(calculator, form)?;
    let inputs = calculator
        .inputs
        .iter()
        .map(|input| FieldAnswer::read(input, form.inputs.get(input.id), settings))
        .collect::<Result<Vec<_>, _>>()?;
    let no_choice = OutputRequest::default();
    let mut outputs = Vec::new();
    for output in calculator.outputs() {
        let request = form.outputs.get(output.id).unwrap_or(&no_choice);
        outputs.push(evaluate_output(output, request, &inputs, settings)?);
    }
    if let Some(primary) = outputs.first_mut() {
        primary.scale = scale(calculator, primary, settings)?;
    }
    Ok(Evaluation { inputs, outputs })
}

fn reject_unknown_ids(calculator: &'static Calculator, form: &Form) -> Result<(), EvaluateError> {
    for id in form.inputs.keys() {
        if !calculator.inputs.iter().any(|input| input.id == id) {
            return Err(EvaluateError::UnknownInput(id.clone()));
        }
    }
    for id in form.outputs.keys() {
        if !calculator.outputs().any(|output| output.id == id) {
            return Err(EvaluateError::UnknownOutput(id.clone()));
        }
    }
    Ok(())
}

/// The answer for one result, without its scale.
fn evaluate_output(
    output: &'static Output,
    request: &OutputRequest,
    fields: &[FieldAnswer],
    settings: &Settings<'_>,
) -> Result<OutputAnswer, EvaluateError> {
    let unit = request
        .unit
        .or(output.fixed_unit)
        .unwrap_or_else(|| settings.preferences.unit_for(output.kind));
    if !output.units().contains(&unit) {
        return Err(EvaluateError::UnitNotOffered {
            id: output.id,
            unit,
        });
    }
    let screen = Screen {
        fields,
        output,
        unit,
    };
    let model = choose_model(output, request, settings)?;
    let conversion = conversion(output, unit, fields);
    let stated = stated_ranges(output, model, conversion);
    Ok(OutputAnswer {
        id: output.id,
        unit,
        outcome: outcome(screen, model, &stated, settings)?,
        model,
        conversion,
        validated: stated
            .into_iter()
            .map(|range| screen.range(range))
            .collect(),
        scale: None,
    })
}

/// The validated ranges, as the model or the conversion states them.
fn stated_ranges(
    output: &'static Output,
    model: Option<ChosenModel>,
    conversion: Option<ConversionInfo>,
) -> Vec<Validated> {
    match (&output.method, model, conversion) {
        (_, Some(chosen), _) => chosen.model.validated.to_vec(),
        (Method::Conversion { input }, None, Some(info)) => vec![Validated {
            subject: Subject::Input(input),
            limits: info.validity,
            unit: info.validity_unit,
        }],
        _ => Vec::new(),
    }
}

/// The model the form asks for, or else the brewer's default, or else the recommended one (R-17, R-19).
fn choose_model(
    output: &'static Output,
    request: &OutputRequest,
    settings: &Settings<'_>,
) -> Result<Option<ChosenModel>, EvaluateError> {
    let unknown = |id: &String| EvaluateError::UnknownModel(id.clone());
    let Method::Formula {
        recommended,
        alternatives,
        ..
    } = &output.method
    else {
        return request
            .model
            .as_ref()
            .map_or(Ok(None), |id| Err(unknown(id)));
    };
    let find = |id: &String| {
        std::iter::once(recommended)
            .chain(*alternatives)
            .find(|model| model.id == id)
    };
    let brewers_default = settings.default_models.get(output.id).and_then(find);
    let model = match &request.model {
        Some(id) => find(id).ok_or_else(|| unknown(id))?,
        None => brewers_default.unwrap_or(recommended),
    };
    Ok(Some(ChosenModel {
        model,
        is_recommended: model.id == recommended.id,
        brewers_default: brewers_default.map(|model| model.id),
    }))
}

fn outcome(
    screen: Screen<'_>,
    model: Option<ChosenModel>,
    stated: &[Validated],
    settings: &Settings<'_>,
) -> Result<Outcome, EvaluateError> {
    let Screen {
        fields,
        output,
        unit,
    } = screen;
    let mut missing = Vec::new();
    let mut invalid = Vec::new();
    let mut valid = Vec::new();
    for &id in output.depends_on() {
        let field = fields
            .iter()
            .find(|field| field.id == id)
            .ok_or_else(|| EvaluateError::UnknownInput(id.to_owned()))?;
        match &field.state {
            FieldState::Missing => missing.push(id),
            FieldState::Invalid(_) => invalid.push(id),
            FieldState::Valid(quantity) => valid.push((id, *quantity)),
        }
    }
    if !missing.is_empty() {
        return Ok(Outcome::Missing(missing));
    }
    if !invalid.is_empty() {
        return Ok(Outcome::Blocked(invalid));
    }
    match compute(output, model, unit, &Values::new(valid)) {
        Ok(result) => Ok(Outcome::Value {
            value: result.value,
            number: format_number(result.value, unit, settings.number_format),
            warnings: result
                .warnings
                .into_iter()
                .map(|warning| screen.warning(warning, result.value, stated))
                .collect(),
        }),
        Err(ComputeError::Calc(error)) => Ok(Outcome::Failed(error)),
        Err(ComputeError::NotAnInput(id)) => Err(EvaluateError::UnknownInput(id.to_owned())),
    }
}

/// The result in `unit`, with the warnings of the calculation and of the conversion to `unit`.
fn compute(
    output: &'static Output,
    model: Option<ChosenModel>,
    unit: Unit,
    values: &Values,
) -> Result<Calculated<f64>, ComputeError> {
    let mut result = match (&output.method, model) {
        (_, Some(chosen)) => (chosen.model.compute)(values)?,
        (Method::Formula { recommended, .. }, None) => (recommended.compute)(values)?,
        (Method::Conversion { input }, None) => Calculated::new(values.get(input)?.into()),
    };
    let RawQuantity { value, unit: from } = result.value;
    // A result may be a rounding error beyond the limits an input would have, so it isn't checked against them here.
    let shown = if from == unit {
        Calculated::new(value)
    } else {
        convert(output.kind, value, from, unit)?
    };
    if !shown.value.is_finite() {
        return Err(UnitsError::NotFinite { unit }.into());
    }
    result.warnings.extend(shown.warnings);
    // Reading an input and computing with it can each warn about the same range.
    let mut warnings: Vec<CalcWarning> = Vec::new();
    for warning in result.warnings {
        if !warnings.contains(&warning) {
            warnings.push(warning);
        }
    }
    Ok(Calculated {
        value: shown.value,
        warnings,
    })
}

/// The metadata of a unit conversion, from the unit its input was entered in, or else the field's unit.
fn conversion(
    output: &'static Output,
    unit: Unit,
    fields: &[FieldAnswer],
) -> Option<ConversionInfo> {
    let Method::Conversion { input } = &output.method else {
        return None;
    };
    let field = fields.iter().find(|field| field.id == *input)?;
    let from = field.quantity().map_or(field.unit, |entered| entered.unit);
    // Both units are of the result's kind, or `compute` has already failed.
    conversion_info(output.kind, from, unit).ok().flatten()
}

/// The primary result's scale: always the one for the result's unit, with a marker only for a value.
fn scale(
    calculator: &'static Calculator,
    primary: &OutputAnswer,
    settings: &Settings<'_>,
) -> Result<Option<Scale>, EvaluateError> {
    let OutputScale::PerUnit(specs) = &calculator.scale else {
        return Ok(None);
    };
    let unit = primary.unit;
    let no_scale = CalcError::InvalidScale {
        unit,
        reason: "the result has no scale for this unit",
    };
    let spec = specs
        .iter()
        .find(|spec| spec.unit == unit)
        .ok_or(EvaluateError::Scale(no_scale))?;
    let value = match primary.outcome {
        Outcome::Value { value, .. } => Some(value),
        _ => None,
    };
    let validity = match (&primary.model, &primary.conversion) {
        (Some(chosen), _) => chosen.model.output_validity(),
        // A conversion's input and result are the same quantity (R-40).
        (None, Some(info)) => Some((info.validity, info.validity_unit)),
        (None, None) => None,
    };
    spec.scale(
        calculator.primary.kind,
        value,
        validity,
        settings.number_format,
    )
    .map(Some)
    .map_err(EvaluateError::Scale)
}
