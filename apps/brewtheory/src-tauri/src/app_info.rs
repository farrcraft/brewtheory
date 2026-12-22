//! What the UI shows about the running app.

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
