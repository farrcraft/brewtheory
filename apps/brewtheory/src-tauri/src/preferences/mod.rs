//! The preferences feature: keeping the brewer's unit preferences on the device (SPEC-0001 R-21, R-22). The rules for
//! preferences are `bt-units`'; this feature stores them.

mod document;
mod store;

pub use store::PreferencesStore;
