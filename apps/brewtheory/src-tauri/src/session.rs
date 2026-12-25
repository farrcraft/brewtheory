//! The running app's session: what commands need to know about the device and the brewer. It only holds state; each
//! feature owns its logic (ADR-0008).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use bt_units::{NumberFormat, UnitPreferences};

use crate::calculator::SavedCalculator;

/// The session, managed by Tauri. Commands can run at the same time, so its state is behind a lock.
#[derive(Debug, Default)]
pub struct Session {
    state: Mutex<SessionState>,
    calculators_file: Mutex<()>,
}

/// What the session holds. The default is the state before the UI has loaded anything.
#[derive(Debug, Default)]
pub struct SessionState {
    /// How numbers are written for the device's locale.
    pub number_format: NumberFormat,
    /// The brewer's unit preferences, or `None` until they are loaded.
    pub preferences: Option<UnitPreferences>,
    /// What is saved of each calculator, by calculator id, or `None` until it is loaded.
    pub calculators: Option<BTreeMap<String, SavedCalculator>>,
}

impl Session {
    /// Locks the state, to change it or to read more than one part of it.
    pub fn lock(&self) -> MutexGuard<'_, SessionState> {
        // Each field is replaced whole, so a panic elsewhere can't have left the state half changed.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for its turn to use the calculators' file. It is a lock of its own, so that evaluating a calculator doesn't
    /// wait for the disk after every keystroke. Take it before [`Self::lock`], never while holding that.
    pub fn lock_calculators_file(&self) -> MutexGuard<'_, ()> {
        let file = self.calculators_file.lock();
        file.unwrap_or_else(PoisonError::into_inner)
    }

    /// How numbers are written for the device's locale.
    #[must_use]
    pub fn number_format(&self) -> NumberFormat {
        self.lock().number_format
    }
}
