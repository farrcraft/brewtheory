//! The preferences feature: the brewer's unit preferences, kept on the device (SPEC-0001 R-16 to R-22). The rules for
//! preferences are `bt-units`'; this feature loads, changes, and stores them.

pub(crate) mod commands;
mod document;
mod dto;
mod locale;
mod service;
mod store;

pub use dto::{KindPreferenceDto, PreferencesDto};
pub use locale::LocaleDto;
pub use service::{
    SAVE_FAILED, clear_unit_override, load_preferences, reset_unit_overrides, set_unit_override,
    set_unit_system,
};
pub use store::PreferencesStore;
