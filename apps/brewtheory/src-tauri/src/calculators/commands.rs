//! The calculators commands. They only forward with the registry, the session, and the store (ADR-0008). See
//! `units/commands.rs` for where else a command must be listed.
//!
//! Those that use the file are `async`, so that waiting for the disk doesn't block the main thread, and with it the UI.

use std::collections::BTreeMap;

use tauri::{AppHandle, State};

use super::dto::{CalculatorGroupDto, EvaluationDto, FormDto, SavedInputsDto};
use super::store::CalculatorsStore;
use super::{saved, service};
use crate::boundary::ErrorDto;
use crate::calculator::Registry;
use crate::session::Session;
use crate::storage;

/// The store in the app's config directory.
fn store(app: &AppHandle) -> Result<CalculatorsStore, ErrorDto> {
    storage::directory(app).map(CalculatorsStore::new)
}

/// Every calculator, by group, in the order of the home screen (SPEC-0002 R-1).
#[tauri::command]
pub fn list_calculators(registry: State<'_, Registry>) -> Vec<CalculatorGroupDto> {
    service::list_calculators(&registry)
}

/// Evaluates a calculator for a whole form, and answers with everything its screen shows (SPEC-0002 R-9 to R-11). What
/// the brewer typed is never an error of the command: each field and each result has its own state.
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `calculators.unknown_calculator`, or `units.unknown_unit` for a unit in the form.
/// `app.internal` for any other mistake in the form, or if the preferences or the saved state aren't loaded yet.
#[tauri::command]
pub fn evaluate_calculator(
    registry: State<'_, Registry>,
    session: State<'_, Session>,
    calculator: &str,
    form: FormDto,
) -> Result<EvaluationDto, ErrorDto> {
    service::evaluate_calculator(&registry, &session, calculator, &form)
}

/// Loads what is kept of each calculator, and answers with the inputs, by calculator id. A calculator with nothing usable
/// stored isn't there, and starts with its defaults (SPEC-0002 R-15, R-35). The default models stay in the session, for
/// `evaluate_calculator`. The UI calls this once, before it evaluates or saves anything.
///
/// # Errors
/// `app.internal` if the platform gives the app no config directory.
#[tauri::command(async)]
pub fn load_calculators(
    app: AppHandle,
    registry: State<'_, Registry>,
    session: State<'_, Session>,
) -> Result<BTreeMap<String, SavedInputsDto>, ErrorDto> {
    Ok(saved::load_calculators(&registry, &session, &store(&app)?))
}

/// Replaces the saved inputs of a calculator. An input that isn't in `inputs` starts at its default again, and one that is
/// `null` stays empty. A value outside the limits is kept (SPEC-0002 R-34).
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `calculators.unknown_calculator`, `units.unknown_unit`, or
/// `units.unit_not_allowed`, or `calculators.save_failed` if the inputs couldn't be stored. The saved ones are then
/// unchanged. `app.internal` for an unknown input, or if `load_calculators` hasn't run yet.
#[tauri::command(async)]
pub fn save_calculator_inputs(
    app: AppHandle,
    registry: State<'_, Registry>,
    session: State<'_, Session>,
    calculator: &str,
    inputs: SavedInputsDto,
) -> Result<(), ErrorDto> {
    saved::save_calculator_inputs(&registry, &session, &store(&app)?, calculator, &inputs)
}

/// Makes a model the brewer's default for a result of a calculator (SPEC-0002 R-19). Evaluate again to see it.
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `calculators.unknown_calculator`, or `calculators.save_failed` if the choice
/// couldn't be stored. The default is then unchanged. `app.internal` for an unknown result or model, or if
/// `load_calculators` hasn't run yet.
#[tauri::command(async)]
pub fn set_default_model(
    app: AppHandle,
    registry: State<'_, Registry>,
    session: State<'_, Session>,
    calculator: &str,
    output: &str,
    model: &str,
) -> Result<(), ErrorDto> {
    let store = store(&app)?;
    saved::set_default_model(&registry, &session, &store, calculator, output, model)
}

/// Returns a result of a calculator to its recommended model (SPEC-0002 R-19). Evaluate again to see it.
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `calculators.unknown_calculator`, or `calculators.save_failed` if the choice
/// couldn't be stored. The default is then unchanged. `app.internal` if `load_calculators` hasn't run yet.
#[tauri::command(async)]
pub fn reset_default_model(
    app: AppHandle,
    registry: State<'_, Registry>,
    session: State<'_, Session>,
    calculator: &str,
    output: &str,
) -> Result<(), ErrorDto> {
    saved::reset_default_model(&registry, &session, &store(&app)?, calculator, output)
}
