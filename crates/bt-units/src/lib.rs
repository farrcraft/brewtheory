//! Quantities, brewing scales, unit conversions, and display formatting.
//!
//! This is the lowest layer of the BrewTheory core (ADR-0003 Decision 5). It must stay pure: no
//! I/O, clocks, randomness, async runtimes, or panics.
//!
//! - [`quantity`]: short aliases for the `uom` physical quantities M1 uses, and temperature
//!   construction and read-out in unit codes (ADR-0003 Decision 1).
//! - [`Gravity`]: the hand-written brewing-scale newtype for gravity, canonical in SG.
//! - [`Unit`]: the stable unit codes that cross the app boundary (BeerJSON identifiers).
//! - [`ValidatedRange`] and [`RangeCheck`]: a model's validated range, which `bt-calc` turns into
//!   warnings (PLAN-0002 Approach).
//! - [`format`]: display formatting at each unit's precision (SPEC-0001 R-13).
//!
//! PLAN-0002 T1 builds only the slice the hello calculator needs. SPEC-0001's plan completes it.

// uom's `unit!` macro calls helper macros by bare name, so it needs crate-level `macro_use`
// (quantity::exact).
#[macro_use]
extern crate uom;

pub mod format;
mod gravity;
pub mod quantity;
mod range;
mod unit;
mod units_error;

pub use gravity::Gravity;
pub use range::{RangeCheck, ValidatedRange};
pub use unit::{GravityUnit, TemperatureUnit, Unit};
pub use units_error::UnitsError;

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
