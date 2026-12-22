//! Tauri commands and the DTOs they exchange with the UI (ADR-0003 Decision 5).
//!
//! Every command here must also be listed in `build.rs` (`APP_COMMANDS`) and granted in a capability, and
//! registered in [`crate::specta_builder`]. The TypeScript bindings are generated from these signatures;
//! run `cargo run -p brewtheory --example export_bindings` after changing one.

use bt_calc::gravity_to_plato;
use bt_units::{Gravity, GravityUnit, NumberFormat, Unit, format::format};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::PackageInfo;

use crate::dto::{ErrorDto, QuantityDto, WarningDto, params};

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

/// The scale `convert_gravity` converts to. Serialized as the unit's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum GravityUnitDto {
    /// Specific gravity (`"sg"`).
    #[serde(rename = "sg")]
    Sg,
    /// Degrees Plato (`"plato"`).
    #[serde(rename = "plato")]
    Plato,
}

impl From<GravityUnitDto> for GravityUnit {
    fn from(unit: GravityUnitDto) -> Self {
        match unit {
            GravityUnitDto::Sg => Self::Sg,
            GravityUnitDto::Plato => Self::Plato,
        }
    }
}

/// A converted gravity.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct GravityResultDto {
    /// The converted value, unrounded.
    pub value: QuantityDto,
    /// The value as the core formats it for display (SPEC-0001 R-13, R-14), e.g. `"12.4 °P"`.
    pub display: String,
    /// Why the value needs care, if it does. Empty otherwise.
    pub warnings: Vec<WarningDto>,
    /// The id of the cited model the conversion used, or `null` when no model was needed (SPEC-0001 R-9).
    pub source: Option<String>,
}

/// The source id of `bt_calc::gravity_to_plato`: Buhl (2023), eq. 41 (SPEC-0001 S2).
pub const SOURCE_BUHL_2023: &str = "buhl-2023-eq41";

/// The error code for a unit the command knows but can't convert from. Only SG input is supported until
/// SPEC-0001's plan adds the °P → SG inverse.
pub const UNSUPPORTED_UNIT: &str = "app.unsupported_unit";

/// Converts a gravity reading to `to`. The input must be in SG for now (PLAN-0002's hello calculator).
///
/// # Errors
/// An [`ErrorDto`] with a stable code: `units.unknown_unit` for an unknown unit code, `app.unsupported_unit`
/// for a known unit that isn't SG, `units.out_of_range` or `units.not_finite` for an SG outside the
/// physical limits, and `app.internal` for anything else.
#[tauri::command]
pub fn convert_gravity(
    input: QuantityDto,
    to: GravityUnitDto,
) -> Result<GravityResultDto, ErrorDto> {
    let unit = Unit::from_code(&input.unit).map_err(|error| ErrorDto::from(&error))?;
    if unit != Unit::Sg {
        return Err(ErrorDto::new(
            UNSUPPORTED_UNIT,
            params([("unit", unit.code().into())]),
        ));
    }
    let gravity = Gravity::from_sg(input.value).map_err(|error| ErrorDto::from(&error))?;
    match GravityUnit::from(to) {
        GravityUnit::Sg => Ok(GravityResultDto {
            value: QuantityDto {
                value: gravity.sg(),
                unit: Unit::Sg.code().to_owned(),
            },
            display: format(gravity.sg(), Unit::Sg, NumberFormat::default()),
            warnings: Vec::new(),
            source: None,
        }),
        GravityUnit::Plato => {
            let calculated = gravity_to_plato(gravity).map_err(|error| ErrorDto::from(&error))?;
            let degrees = calculated.value.degrees();
            Ok(GravityResultDto {
                value: QuantityDto {
                    value: degrees,
                    unit: Unit::Plato.code().to_owned(),
                },
                display: format(degrees, Unit::Plato, NumberFormat::default()),
                warnings: calculated.warnings.iter().map(WarningDto::from).collect(),
                source: Some(SOURCE_BUHL_2023.to_owned()),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sg(value: f64) -> QuantityDto {
        QuantityDto {
            value,
            unit: "sg".into(),
        }
    }

    #[test]
    fn converts_sg_to_plato_with_the_cited_model() {
        let result = convert_gravity(sg(1.050), GravityUnitDto::Plato).expect("converts");
        assert_eq!(result.value.unit, "plato");
        assert!(
            (result.value.value - 12.39).abs() < 0.05,
            "{}",
            result.value.value
        );
        assert_eq!(result.display, "12.4 °P");
        assert!(result.warnings.is_empty());
        assert_eq!(result.source.as_deref(), Some(SOURCE_BUHL_2023));
    }

    #[test]
    fn sg_to_sg_needs_no_model() {
        let result = convert_gravity(sg(1.05), GravityUnitDto::Sg).expect("converts");
        assert_eq!(result.value, sg(1.05));
        assert_eq!(result.display, "1.050");
        assert_eq!(result.source, None);
    }

    #[test]
    fn outside_the_validated_range_warns_with_a_code() {
        let result = convert_gravity(sg(1.140), GravityUnitDto::Plato).expect("converts");
        assert_eq!(result.display, "32.2 °P");
        let codes: Vec<_> = result.warnings.iter().map(|w| w.code.as_str()).collect();
        assert_eq!(codes, ["calc.outside_validated_range"]);
    }

    #[test]
    fn outside_the_physical_limits_is_a_coded_error() {
        let error = convert_gravity(sg(1.400), GravityUnitDto::Plato).expect_err("rejected");
        assert_eq!(error.code, "units.out_of_range");
    }

    #[test]
    fn unknown_and_unsupported_units_are_coded_errors() {
        let unknown = QuantityDto {
            value: 1.05,
            unit: "xyz".into(),
        };
        assert_eq!(
            convert_gravity(unknown, GravityUnitDto::Plato)
                .expect_err("rejected")
                .code,
            "units.unknown_unit"
        );
        let plato = QuantityDto {
            value: 12.0,
            unit: "plato".into(),
        };
        assert_eq!(
            convert_gravity(plato, GravityUnitDto::Sg).expect_err("rejected"),
            ErrorDto::new(UNSUPPORTED_UNIT, params([("unit", "plato".into())]))
        );
    }

    #[test]
    fn gravity_units_serialize_as_their_core_codes() {
        for unit in [GravityUnitDto::Sg, GravityUnitDto::Plato] {
            let json = serde_json::to_value(unit).expect("serializes");
            assert_eq!(json, Unit::from(GravityUnit::from(unit)).code());
        }
    }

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
