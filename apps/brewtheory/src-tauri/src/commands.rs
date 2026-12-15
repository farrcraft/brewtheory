//! Tauri commands and the DTOs they exchange with the UI (ADR-0003 Decision 5).
//!
//! Every command here must also be listed in `build.rs` (`APP_COMMANDS`) and granted in a capability, and
//! registered in [`crate::specta_builder`]. The TypeScript bindings are generated from these signatures;
//! run `cargo run -p brewtheory --example export_bindings` after changing one.

use serde::Serialize;
use specta::Type;
use tauri::PackageInfo;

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

/// Returns the app's name and version.
#[tauri::command]
pub fn app_info(app: tauri::AppHandle) -> AppInfo {
    AppInfo::from(app.package_info())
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
