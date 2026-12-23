//! Physical quantities (ADR-0006): hand-written newtypes, stored as `f64` in
//! SI base units.
//!
//! PLAN-0002 T1 measured `uom` and the owner took ADR-0003's fallback (2026-12-16): `uom`'s type
//! errors didn't name the quantities involved, and its US customary factors are rounded. Here a
//! mix-up reads "expected `Mass`, found `Volume`", and every factor is exact and cited
//! ([`factors`]).
//!
//! - Each type has a constructor and a read-out per unit (`Volume::from_us_gallons`,
//!   `Volume::liters`). Constructors don't check physical limits; the input functions at the
//!   boundary do (SPEC-0001 R-10, R-11), as [`temperature`] does for temperatures.
//! - Same-kind arithmetic (`+`, `-`, negation, scaling by `f64`, and the `f64` ratio of two values
//!   of one kind) comes from the `linear_quantity!` macro. Cross-kind operators exist only where a
//!   calculation needs them: [`VolumeRate`] × [`Time`] = [`Volume`], and [`Volume`] ÷ [`Time`] =
//!   [`VolumeRate`].
//! - An absolute [`Temperature`] and a [`TemperatureDelta`] are different types (SPEC-0001 R-4):
//!   two temperatures subtract to a delta, a delta adds to a temperature, and two temperatures
//!   never add.
//!
//! The types are in `types.rs`, temperatures in `temperature.rs`, and the dispatch between unit codes
//! in `exact.rs`. Import everything from this module; the files behind it are private.

mod exact;
pub mod factors;
mod temperature;
mod types;

pub use exact::convert_exact;
pub use temperature::{
    ABSOLUTE_ZERO_CELSIUS, ABSOLUTE_ZERO_FAHRENHEIT, Temperature, temperature, temperature_delta,
    temperature_delta_value, temperature_value,
};
pub use types::{Mass, Pressure, TemperatureDelta, Time, Volume, VolumeRate};
