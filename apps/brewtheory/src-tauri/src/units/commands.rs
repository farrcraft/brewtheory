//! The units commands. They only forward to the service with what they need from the session (ADR-0008).
//!
//! Every command here must also be listed in `build.rs` (`APP_COMMANDS`) and granted in a capability, and
//! registered in the app's command registry (`specta_builder` in `lib.rs`). The TypeScript bindings are generated from
//! these signatures; run `just bindings` after changing one.

use tauri::State;

use super::dto::{ConversionInfoDto, ConvertedQuantityDto, ParsedQuantityDto};
use super::service;
use crate::boundary::{ErrorDto, QuantityDto};
use crate::session::Session;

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
    service::parse_quantity(session.number_format(), text, kind, unit)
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
    service::convert_quantity(session.number_format(), &value, kind, to)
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
    service::conversion_info(session.number_format(), kind, from, to)
}
