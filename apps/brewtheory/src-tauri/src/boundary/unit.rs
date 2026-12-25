//! A unit to show or choose.

use bt_units::Unit;
use serde::Serialize;
use specta::Type;

/// A unit and its label, for a place that shows the unit apart from its number, or offers it as a choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct UnitDto {
    /// The unit code.
    pub unit: String,
    /// The unit's label, such as `"°P"`.
    pub label: String,
}

impl From<Unit> for UnitDto {
    fn from(unit: Unit) -> Self {
        Self {
            unit: unit.code().to_owned(),
            label: unit.label().to_owned(),
        }
    }
}
