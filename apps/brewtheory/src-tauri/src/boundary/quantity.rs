//! A value and its unit.

use bt_units::Unit;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A value and its unit code, the boundary shape of every quantity (SPEC-0001 § Data & interoperability).
/// `unit` is a BeerJSON unit code such as `"sg"` or `"plato"`. It is a string, not an enum, because the core
/// owns the code table: an unknown code comes back as a `units.unknown_unit` error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct QuantityDto {
    /// The number, in `unit`.
    pub value: f64,
    /// The unit code.
    pub unit: String,
}

impl QuantityDto {
    /// `value` in `unit`.
    #[must_use]
    pub fn new(value: f64, unit: Unit) -> Self {
        Self {
            value,
            unit: unit.code().to_owned(),
        }
    }
}
