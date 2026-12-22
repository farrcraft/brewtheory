//! Tauri commands and the DTOs they exchange with the UI (ADR-0003 Decision 5).
//!
//! Every command here must also be listed in `build.rs` (`APP_COMMANDS`) and granted in a capability, and
//! registered in [`crate::specta_builder`]. The TypeScript bindings are generated from these signatures;
//! run `cargo run -p brewtheory --example export_bindings` after changing one.

use serde::Serialize;
use specta::Type;
use tauri::{PackageInfo, State};

use crate::Session;
use crate::dto::{
    ConversionInfoDto, ConvertedQuantityDto, ErrorDto, ParsedQuantityDto, QuantityDto,
};

/// What the UI shows about the running app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    /// The product name, from `tauri.conf.json`.
    pub name: String,
    /// The app version (semver).
    pub version: String,
}

impl From<&PackageInfo> for AppInfo {
    fn from(package: &PackageInfo) -> Self {
        Self {
            name: package.name.clone(),
            version: package.version.to_string(),
        }
    }
}

/// The line a debug build prints to stdout when it serves `app_info`. The UI calls `app_info` as soon as it mounts, so
/// the line shows that the WebView loaded the UI and reached Rust. The `mobile` workflow's iOS launch smoke waits for
/// it in the unified log, where Tauri's iOS entry point forwards stdout (`tools/repo-tools/src/mobile-smoke.ts`),
/// because WKWebView exposes neither its console nor its accessibility tree to a command-line tool.
const UI_READY_MARKER: &str = "brewtheory: ui-ready";

/// Returns the app's name and version.
#[tauri::command]
pub fn app_info(app: tauri::AppHandle) -> AppInfo {
    if cfg!(debug_assertions) {
        println!("{UI_READY_MARKER}");
    }
    AppInfo::from(app.package_info())
}

/// Reads the text of an input field as a `kind` in `unit`. Both "." and "," are decimal separators (SPEC-0001 R-23).
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.not_a_number`, `units.not_finite`, or `units.out_of_range` for the
/// text, and `units.unknown_kind`, `units.unknown_unit`, or `units.unit_not_allowed` for the other arguments.
#[tauri::command]
pub fn parse_quantity(
    session: State<'_, Session>,
    text: &str,
    kind: &str,
    unit: &str,
) -> Result<ParsedQuantityDto, ErrorDto> {
    session.parse_quantity(text, kind, unit)
}

/// Converts `value`, a `kind`, to the unit `to`, and formats it for display.
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.not_finite` or `units.out_of_range` for the value, and
/// `units.unknown_kind`, `units.unknown_unit`, or `units.unit_not_allowed` for the other arguments.
#[tauri::command]
pub fn convert_quantity(
    session: State<'_, Session>,
    value: QuantityDto,
    kind: &str,
    to: &str,
) -> Result<ConvertedQuantityDto, ErrorDto> {
    session.convert_quantity(&value, kind, to)
}

/// What the conversion of a `kind` between two units rests on: its model, source, and validated range (SPEC-0001
/// R-9). `null` for a unit to itself and for exact SI conversions.
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.unknown_kind`, `units.unknown_unit`, or `units.unit_not_allowed`.
#[tauri::command]
pub fn conversion_info(
    session: State<'_, Session>,
    kind: &str,
    from: &str,
    to: &str,
) -> Result<Option<ConversionInfoDto>, ErrorDto> {
    session.conversion_info(kind, from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_comes_from_package_info() {
        let package = PackageInfo {
            name: "BrewTheory".into(),
            version: "1.2.3".parse().expect("valid semver"),
            authors: "",
            description: "",
            crate_name: "brewtheory",
        };
        assert_eq!(
            AppInfo::from(&package),
            AppInfo {
                name: "BrewTheory".into(),
                version: "1.2.3".into(),
            }
        );
    }
}
