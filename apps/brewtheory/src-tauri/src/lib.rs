//! The BrewTheory app crate: Tauri commands, DTOs, and (later) adapters. Domain logic and units live in the
//! `bt-*` core crates (ADR-0003); this crate only maps between them and the UI.
//!
//! It is organized by feature (ADR-0008). A feature such as [`units`] holds its commands, DTOs, and logic, and never
//! imports another feature. What features share is in [`boundary`] and [`session`], and this file composes them.

#![cfg_attr(test, allow(clippy::too_many_lines))] // ADR-0008 exempts tests from the limit.

mod app_info;
pub mod boundary;
pub mod preferences;
pub mod session;
pub mod units;

use std::path::Path;

use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands};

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
        preferences::commands::reset_unit_overrides
    ])
}

/// Writes the TypeScript bindings for every command to `path`.
///
/// # Errors
/// Fails if the types can't be exported or the file can't be written.
pub fn export_bindings(path: &Path) -> Result<(), specta_typescript::Error> {
    specta_builder().export(Typescript::default().header(BINDINGS_HEADER), path)
}

#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
fn enable_swipe(window: &tauri::WebviewWindow, on: bool, report: std::path::PathBuf) {
    let result = window.with_webview(move |webview| {
        let view: *mut objc2::runtime::AnyObject = webview.inner().cast();
        // SAFETY: probe only; the pointer is the live WKWebView, on the main thread.
        let now: bool = unsafe {
            let () = objc2::msg_send![view, setAllowsBackForwardNavigationGestures: on];
            objc2::msg_send![view, allowsBackForwardNavigationGestures]
        };
        let _ = std::fs::write(&report, format!("\"swipe={now}\""));
    });
    if let Err(error) = result {
        eprintln!("probe: with_webview failed: {error}");
    }
}

/// Probe only: runs `<n>.js` files from a folder in the page and writes each answer to `<n>.out`.
fn probe_channel(app: &tauri::App) {
    use tauri::Manager as _;
    let base = std::env::var("BT_PROBE").or_else(|_| std::env::var("HOME").map(|home| format!("{home}/tmp")));
    let (Some(window), Ok(base)) = (app.get_webview_window("main"), base) else { return };
    let dir = std::path::PathBuf::from(base).join("bt-probe");
    let _ = std::fs::create_dir_all(&dir);
    std::thread::spawn(move || {
        let mut next = 1_u32;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let Ok(js) = std::fs::read_to_string(dir.join(format!("{next}.js"))) else { continue };
            let out = dir.join(format!("{next}.out"));
            next += 1;
            #[cfg(target_os = "ios")]
            if let Some(on) = js.strip_prefix("//swipe ") {
                enable_swipe(&window, on.trim() == "on", out);
                continue;
            }
            let _ = window.eval_with_callback(js, move |answer| {
                let partial = out.with_extension("part");
                let _ = std::fs::write(&partial, answer);
                let _ = std::fs::rename(&partial, &out);
            });
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();
    tauri::Builder::default()
        .manage(Session::default())
        .setup(|app| {
            probe_channel(app);
            Ok(())
        })
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
