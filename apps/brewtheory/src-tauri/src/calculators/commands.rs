//! The calculators commands. They only forward to the service with the registry and the session (ADR-0008). See
//! `units/commands.rs` for where else a command must be listed.

use tauri::State;

use super::dto::{CalculatorGroupDto, EvaluationDto, FormDto};
use super::service;
use crate::boundary::ErrorDto;
use crate::calculator::Registry;
use crate::session::Session;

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
/// `app.internal` for any other mistake in the form, or if the preferences aren't loaded yet.
#[tauri::command]
pub fn evaluate_calculator(
    registry: State<'_, Registry>,
    session: State<'_, Session>,
    calculator: &str,
    form: FormDto,
) -> Result<EvaluationDto, ErrorDto> {
    service::evaluate_calculator(&registry, &session, calculator, &form)
}
