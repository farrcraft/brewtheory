//! Declares the app's own commands to Tauri's ACL. A declared command is callable only when a capability
//! grants its `allow-<command>` permission (see `capabilities/default.json`), so the webview gets least
//! privilege instead of every registered command.

const APP_COMMANDS: &[&str] = &[
    "app_info",
    "parse_quantity",
    "convert_quantity",
    "conversion_info",
    "load_preferences",
    "set_unit_system",
    "set_unit_override",
    "clear_unit_override",
    "reset_unit_overrides",
    "list_calculators",
    "evaluate_calculator",
    "load_calculators",
    "save_calculator_inputs",
    "set_default_model",
    "reset_default_model",
];

fn main() {
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS));
    if let Err(error) = tauri_build::try_build(attributes) {
        // A build script reports failure by panicking; there is no other channel back to Cargo.
        panic!("tauri-build failed: {error:#}");
    }
}
