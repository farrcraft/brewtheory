//! Loading and saving the calculators' inputs and default models, in the session and the store (SPEC-0002 R-15, R-19, R-33
//! to R-35). The functions take both as arguments, so tests can run them without an app.

use std::collections::BTreeMap;

use super::dto::SavedInputsDto;
use super::dto::saved::{from_core, to_core};
use super::service::find_calculator;
use super::store::CalculatorsStore;
use crate::boundary::{ErrorDto, ParamsDto};
use crate::calculator::{Registry, SavedCalculator, SavedInputError};
use crate::session::Session;

/// The code for a change that couldn't be stored.
pub const SAVE_FAILED: &str = "calculators.save_failed";

/// Puts what is in `store` in the session, and returns the inputs by calculator id. Writes nothing.
pub fn load_calculators(
    registry: &Registry,
    session: &Session,
    store: &CalculatorsStore,
) -> BTreeMap<String, SavedInputsDto> {
    // The UI can load again while a save is still running, when the page reloads.
    let _file = session.lock_calculators_file();
    let calculators = store.load(registry);
    let inputs = calculators
        .iter()
        .map(|(id, saved)| (id.clone(), from_core(&saved.inputs)))
        .collect();
    session.lock().calculators = Some(calculators);
    inputs
}

/// Replaces the saved inputs of `calculator`.
///
/// # Errors
/// As the `save_calculator_inputs` command.
pub fn save_calculator_inputs(
    registry: &Registry,
    session: &Session,
    store: &CalculatorsStore,
    calculator: &str,
    inputs: &SavedInputsDto,
) -> Result<(), ErrorDto> {
    let calculator = find_calculator(registry, calculator)?;
    let units_error = |error| ErrorDto::from_units(&error, session.number_format());
    let inputs = to_core(inputs).map_err(units_error)?;
    calculator
        .check_saved(&inputs)
        .map_err(|error| match error {
            SavedInputError::Unit(error) => units_error(error),
            SavedInputError::UnknownInput(_) => ErrorDto::internal(&error),
        })?;
    change(session, store, calculator.id, |saved| saved.inputs = inputs)
}

/// Makes `model` the brewer's default for the result `output` of `calculator`.
///
/// # Errors
/// As the `set_default_model` command.
pub fn set_default_model(
    registry: &Registry,
    session: &Session,
    store: &CalculatorsStore,
    calculator: &str,
    output: &str,
    model: &str,
) -> Result<(), ErrorDto> {
    let calculator = find_calculator(registry, calculator)?;
    let offered = calculator
        .outputs()
        .filter(|offered| offered.id == output)
        .any(|output| output.models().any(|offered| offered.id == model));
    if !offered {
        return Err(ErrorDto::internal(&format!(
            "{} has no model {model} for {output}",
            calculator.id
        )));
    }
    change(session, store, calculator.id, |saved| {
        saved
            .default_models
            .insert(output.to_owned(), model.to_owned());
    })
}

/// Returns the result `output` of `calculator` to its recommended model.
///
/// # Errors
/// As the `reset_default_model` command.
pub fn reset_default_model(
    registry: &Registry,
    session: &Session,
    store: &CalculatorsStore,
    calculator: &str,
    output: &str,
) -> Result<(), ErrorDto> {
    let calculator = find_calculator(registry, calculator)?;
    change(session, store, calculator.id, |saved| {
        saved.default_models.remove(output);
    })
}

/// Applies `edit` to what is saved of `calculator`, stores the result, and only then puts it in effect, so the session never
/// has a choice that a restart would lose.
fn change(
    session: &Session,
    store: &CalculatorsStore,
    calculator: &str,
    edit: impl FnOnce(&mut SavedCalculator),
) -> Result<(), ErrorDto> {
    // Held from reading the state to replacing it, so that two changes can't undo each other.
    let _file = session.lock_calculators_file();
    let calculators = session.lock().calculators.clone();
    // Starting from nothing instead would overwrite stored calculators that were never read.
    let mut calculators = calculators.ok_or_else(|| {
        ErrorDto::internal(&"the calculators' state was changed before it was loaded")
    })?;
    edit(calculators.entry(calculator.to_owned()).or_default());
    store.save(&calculators).map_err(|error| {
        eprintln!("couldn't save the calculators: {error}");
        ErrorDto::new(SAVE_FAILED, ParamsDto::new())
    })?;
    session.lock().calculators = Some(calculators);
    Ok(())
}
