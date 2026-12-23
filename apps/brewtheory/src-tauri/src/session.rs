//! The running app's session: what commands need to know about the device and the brewer. It only holds state; each
//! feature owns its logic (ADR-0008).

use std::sync::{Mutex, MutexGuard, PoisonError};

use bt_units::{NumberFormat, UnitPreferences};

/// The session, managed by Tauri. Commands can run at the same time, so its state is behind a lock.
#[derive(Debug, Default)]
pub struct Session {
    state: Mutex<SessionState>,
}

/// What the session holds. The default is the state before the UI has loaded the preferences.
#[derive(Debug, Default)]
pub struct SessionState {
    /// How numbers are written for the device's locale.
    pub number_format: NumberFormat,
    /// The brewer's unit preferences, or `None` until they are loaded.
    pub preferences: Option<UnitPreferences>,
}

impl Session {
    /// Locks the state, to change it or to read more than one part of it.
    pub fn lock(&self) -> MutexGuard<'_, SessionState> {
        // Each field is replaced whole, so a panic elsewhere can't have left the state half changed.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How numbers are written for the device's locale.
    #[must_use]
    pub fn number_format(&self) -> NumberFormat {
        self.lock().number_format
    }
}
