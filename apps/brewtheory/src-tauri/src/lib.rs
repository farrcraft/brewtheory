//! The BrewTheory app crate: Tauri commands, DTOs, and (later) adapters. Domain logic and units live in the
//! `bt-*` core crates (ADR-0003); this crate only maps between them and the UI.

mod commands;
mod dto;

use std::path::Path;

use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands};

pub use commands::{AppInfo, GravityResultDto, GravityUnitDto, convert_gravity};
pub use dto::{ErrorDto, ParamDto, QuantityDto, WarningDto};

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
        commands::app_info,
        commands::convert_gravity
    ])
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
    // TEMPORARY (PLAN-0002/T6): a crash on launch, to show the mobile launch smoke failing. Reverted.
    panic!("deliberate crash on launch (PLAN-0002/T6)");
    let builder = specta_builder();
    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
