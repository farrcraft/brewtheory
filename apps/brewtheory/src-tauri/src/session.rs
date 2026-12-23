//! The running app's session: what commands need to know about the device and the brewer. It only holds state; each
//! feature owns its logic (ADR-0008). For now that is the locale's number format; PLAN-0003 T7 adds the unit
//! preferences and their store.

use bt_units::NumberFormat;

/// The session state, managed by Tauri. The default writes numbers with ".".
#[derive(Debug, Clone, Default)]
pub struct Session {
    number_format: NumberFormat,
}

impl Session {
    /// How numbers are written for the device's locale.
    #[must_use]
    pub const fn number_format(&self) -> NumberFormat {
        self.number_format
    }
}
