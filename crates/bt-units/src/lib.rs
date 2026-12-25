//! Quantities, brewing scales, unit conversions, and display formatting.
//!
//! This is the lowest layer of the BrewTheory core (ADR-0003 Decision 5). It must stay pure: no
//! I/O, clocks, randomness, async runtimes, or panics.
//!
//! - [`quantity`]: newtypes for the physical quantities M1 uses (ADR-0006),
//!   with exact, cited unit factors and temperature input and read-out in unit codes; and
//!   [`quantity::convert_exact`], every conversion that needs no model (PLAN-0003 T2).
//! - [`Gravity`]: the hand-written brewing-scale newtype for gravity, canonical in SG.
//! - [`Plato`]: an extract reading in °P, the result of `bt-calc`'s SG → °P model.
//! - [`Unit`]: the stable unit codes that cross the app boundary (BeerJSON identifiers).
//! - [`QuantityKind`]: what a field measures: its units, default units, and physical limits; and
//!   [`Quantity`], a value checked against them.
//! - [`ValidatedRange`] and [`RangeCheck`]: a model's validated range, which `bt-calc` turns into
//!   warnings (PLAN-0002 Approach).
//! - [`format`]: display formatting at each unit's precision (SPEC-0001 R-13), with the locale's
//!   decimal separator from a [`NumberFormat`] (R-23), with or without the unit's label.
//! - [`parse_quantity`]: reading the text of an input field into a [`Quantity`] (R-10, R-23), and
//!   [`parse_number`], the same without the physical limits.
//! - [`UnitPreferences`]: the unit each kind is shown in: a [`UnitSystem`] plus overrides (R-16,
//!   R-17), and the first-launch default for a region (R-20).
//!
//! PLAN-0003 completes it for SPEC-0001.

#![cfg_attr(test, allow(clippy::too_many_lines))] // ADR-0008 exempts tests from the limit.

pub mod format;
mod gravity;
mod kind;
mod parse;
mod plato;
mod preferences;
pub mod quantity;
mod range;
mod unit;
mod units_error;

pub use format::NumberFormat;
pub use gravity::Gravity;
pub use kind::{Limits, MAX_PERCENT, MIN_LOVIBOND, Quantity, QuantityKind};
pub use parse::{parse_number, parse_quantity};
pub use plato::Plato;
pub use preferences::{UnitPreferences, UnitSystem, default_system_for_region};
pub use range::{RangeCheck, ValidatedRange};
pub use unit::{GravityUnit, TemperatureUnit, Unit};
pub use units_error::{LimitsDisplay, UnitsError};

/// The version of this crate, as declared in its manifest.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_manifest() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }
}
