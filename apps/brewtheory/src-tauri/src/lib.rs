//! The BrewTheory app crate: Tauri commands, DTOs, and (later) adapters. Domain logic and units live in the
//! `bt-*` core crates (ADR-0003); this crate only maps between them and the UI.
//!
//! It is organized by feature (ADR-0008). A feature such as [`units`] holds its commands, DTOs, and logic, and never
//! imports another feature. What features share is in [`boundary`], [`calculator`], [`session`], and [`storage`], and this
//! file composes them.

#![cfg_attr(test, allow(clippy::too_many_lines))] // ADR-0008 exempts tests from the limit.

mod app_info;
pub mod boundary;
pub mod calculator;
pub mod calculators;
pub mod preferences;
#[cfg(debug_assertions)]
mod reference;
pub mod session;
pub mod storage;
pub mod units;

use std::path::Path;

use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands};

use calculator::{Calculator, Registry};
use session::Session;

/// Where the generated bindings live, relative to this crate's manifest directory.
pub const BINDINGS_PATH: &str = "../src/bindings/commands.ts";

const BINDINGS_HEADER: &str = "\
// GENERATED FILE. DO NOT EDIT.
// Generated from the Rust commands in apps/brewtheory/src-tauri by tauri-specta.
// Regenerate with: cargo run -p brewtheory --example export_bindings
/* eslint-disable */";

/// The single registry of commands exposed to the UI. Both the running app and the bindings export use it,
/// so the generated TypeScript can't describe a different set of commands than the app handles.
fn specta_builder() -> Builder<tauri::Wry> {
    Builder::new().commands(collect_commands![
        app_info::app_info,
        units::commands::parse_quantity,
        units::commands::convert_quantity,
        units::commands::conversion_info,
        preferences::commands::load_preferences,
        preferences::commands::set_unit_system,
        preferences::commands::set_unit_override,
        preferences::commands::clear_unit_override,
        preferences::commands::reset_unit_overrides,
        calculators::commands::list_calculators,
        calculators::commands::evaluate_calculator,
        calculators::commands::load_calculators,
        calculators::commands::save_calculator_inputs,
        calculators::commands::set_default_model,
        calculators::commands::reset_default_model
    ])
}

/// Every calculator of this build. Each calculator feature adds its own here (SPEC-0002 R-1).
#[must_use]
pub fn registry() -> Registry {
    let features: &[&[&'static Calculator]] = &[
        #[cfg(debug_assertions)]
        reference::CALCULATORS,
    ];
    Registry::new(features.concat())
}

/// Writes the TypeScript bindings for every command to `path`.
///
/// # Errors
/// Fails if the types can't be exported or the file can't be written.
pub fn export_bindings(path: &Path) -> Result<(), specta_typescript::Error> {
    specta_builder().export(Typescript::default().header(BINDINGS_HEADER), path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();
    tauri::Builder::default()
        .manage(Session::default())
        .manage(registry())
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::registry;
    use crate::calculator::Group;

    /// `cargo test --release` checks the release half (PLAN-0004/T5).
    #[test]
    fn only_debug_builds_have_the_reference_calculators() {
        let has_reference = registry()
            .calculators()
            .any(|calculator| calculator.group == Group::Development);
        assert_eq!(has_reference, cfg!(debug_assertions));
    }
}
