//! The preferences commands. They only forward to the service with the session and the store (ADR-0008). See
//! `units/commands.rs` for where else a command must be listed.

use tauri::{AppHandle, Manager, State};

use super::dto::PreferencesDto;
use super::locale::LocaleDto;
use super::service;
use super::store::PreferencesStore;
use crate::boundary::ErrorDto;
use crate::session::Session;

/// The store in the app's config directory. It isn't managed state, because Tauri opens the window before the app's
/// `setup` hook could register it, and the UI loads the preferences as soon as it mounts.
fn store(app: &AppHandle) -> Result<PreferencesStore, ErrorDto> {
    let directory = app.path().app_config_dir();
    directory
        .map(PreferencesStore::new)
        .map_err(|error| ErrorDto::internal(&error))
}

/// Starts the session with the device's locale and the stored unit preferences. With nothing usable stored, the
/// preferences are the defaults of the locale's region (SPEC-0001 R-20, R-21). The UI calls this once, before any
/// other command that formats a number or reads a preference.
///
/// # Errors
/// `app.internal` if the platform gives the app no config directory.
#[tauri::command]
pub fn load_preferences(
    app: AppHandle,
    session: State<'_, Session>,
    locale: LocaleDto,
) -> Result<PreferencesDto, ErrorDto> {
    Ok(service::load_preferences(&session, &store(&app)?, &locale))
}

/// Changes the unit system. The overrides stay (SPEC-0001 R-17).
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.unknown_system`, or `preferences.save_failed` if the change couldn't be
/// stored. The preferences are then unchanged.
#[tauri::command]
pub fn set_unit_system(
    app: AppHandle,
    session: State<'_, Session>,
    system: &str,
) -> Result<PreferencesDto, ErrorDto> {
    service::set_unit_system(&session, &store(&app)?, system)
}

/// Shows every quantity of a `kind` in `unit`, whatever the system (SPEC-0001 R-17).
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.unknown_kind`, `units.unknown_unit`, or `units.unit_not_allowed`, or
/// `preferences.save_failed` if the change couldn't be stored. The preferences are then unchanged.
#[tauri::command]
pub fn set_unit_override(
    app: AppHandle,
    session: State<'_, Session>,
    kind: &str,
    unit: &str,
) -> Result<PreferencesDto, ErrorDto> {
    service::set_unit_override(&session, &store(&app)?, kind, unit)
}

/// Returns a `kind` to the system's default unit.
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.unknown_kind`, or `preferences.save_failed` if the change couldn't be
/// stored. The preferences are then unchanged.
#[tauri::command]
pub fn clear_unit_override(
    app: AppHandle,
    session: State<'_, Session>,
    kind: &str,
) -> Result<PreferencesDto, ErrorDto> {
    service::clear_unit_override(&session, &store(&app)?, kind)
}

/// Returns every kind to the system's default unit.
///
/// # Errors
/// `preferences.save_failed` if the change couldn't be stored. The preferences are then unchanged.
#[tauri::command]
pub fn reset_unit_overrides(
    app: AppHandle,
    session: State<'_, Session>,
) -> Result<PreferencesDto, ErrorDto> {
    service::reset_unit_overrides(&session, &store(&app)?)
}
