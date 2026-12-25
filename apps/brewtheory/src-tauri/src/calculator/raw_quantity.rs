//! The plain quantity that definitions, forms, and models share.

use bt_units::{Quantity, Unit};

/// A number and its unit, not checked against any limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawQuantity {
    pub value: f64,
    pub unit: Unit,
}

impl RawQuantity {
    #[must_use]
    pub const fn new(value: f64, unit: Unit) -> Self {
        Self { value, unit }
    }
}

impl From<Quantity> for RawQuantity {
    fn from(quantity: Quantity) -> Self {
        Self::new(quantity.value(), quantity.unit())
    }
}
