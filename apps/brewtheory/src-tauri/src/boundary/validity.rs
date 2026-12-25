//! The range a model or a conversion is validated over.

use bt_units::{Limits, NumberFormat, Unit, format::format};
use serde::Serialize;
use specta::Type;

/// A validated range. A `null` bound means no limit on that side.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ValidityDto {
    /// The unit code of the bounds.
    pub unit: String,
    /// The lowest validated value.
    pub min: Option<f64>,
    /// The highest validated value.
    pub max: Option<f64>,
    /// `min`, formatted for display.
    pub min_display: Option<String>,
    /// `max`, formatted for display.
    pub max_display: Option<String>,
}

impl ValidityDto {
    /// `limits` in `unit`, formatted by `number_format`.
    #[must_use]
    pub fn new(limits: Limits, unit: Unit, number_format: NumberFormat) -> Self {
        let show = |bound: f64| format(bound, unit, number_format);
        Self {
            unit: unit.code().to_owned(),
            min: limits.min,
            max: limits.max,
            min_display: limits.min.map(show),
            max_display: limits.max.map(show),
        }
    }
}
