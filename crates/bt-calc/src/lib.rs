//! Pure brewing calculations, models, and warnings.
//!
//! Depends only on `bt-units` (ADR-0003 Decision 5). Every public calculation is a pure function
//! that returns `Result<Calculated<T>, CalcError>`, cites its source, and states its validity range
//! (ADR-0003 Decision 4). `cargo xtask check-citations` enforces the citations.
//!
//! - [`Calculated`]: a computed value and its [`CalcWarning`]s.
//! - [`CalcError`]: why a calculation can't produce a value, with a stable code.
//! - [`convert`]: every conversion between units of a kind, exact or through a model, and
//!   [`conversion_info`], the source and validated range of each model (PLAN-0003 T3).
//! - [`gravity_to_plato`] and [`plato_to_gravity`]: SG ↔ °P with Buhl's cubic and its inverse.
//! - [`ScaleSpec`] and [`Scale`]: where a result falls on its graduated scale (SPEC-0002 R-36).
//! - SRM ↔ °Lovibond with the maltsters' fit ([`SRM_PER_LOVIBOND`]).

#![cfg_attr(test, allow(clippy::too_many_lines))] // ADR-0008 exempts tests from the limit.

mod calc_error;
mod calc_warning;
mod calculated;
mod color;
mod convert;
mod gravity;
mod scale;

pub use calc_error::CalcError;
pub use calc_warning::CalcWarning;
pub use calculated::Calculated;
pub use color::{SRM_OFFSET_LOVIBOND, SRM_PER_LOVIBOND};
pub use convert::{ConversionInfo, conversion_info, convert};
pub use gravity::{
    BUHL_SG_TO_PLATO, PLATO_INVERSE_TOLERANCE_SG, PLATO_VALIDATED_MAX_SG, PLATO_VALIDATED_MIN_SG,
    gravity_to_plato, plato_to_gravity, plato_validated_range,
};
pub use scale::{Graduation, Marker, MarkerPlace, Scale, ScaleSpec, UntestedRegion};

/// The versions of the core crates this build links, as `(bt-units, bt-calc)`.
#[must_use]
pub const fn core_versions() -> (&'static str, &'static str) {
    (bt_units::version(), env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_both_core_versions() {
        let (units, calc) = core_versions();
        assert_eq!(units, bt_units::version());
        assert_eq!(calc, env!("CARGO_PKG_VERSION"));
    }
}
