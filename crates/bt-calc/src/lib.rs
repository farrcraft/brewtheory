//! Pure brewing calculations, models, and warnings.
//!
//! Depends only on `bt-units` (ADR-0003 Decision 5). Every public calculation is a pure function
//! that returns `Result<Calculated<T>, CalcError>`, cites its source, and states its validity range
//! (ADR-0003 Decision 4). `cargo xtask check-citations` enforces the citations.
//!
//! - [`Calculated`]: a computed value and its [`CalcWarning`]s.
//! - [`CalcError`]: why a calculation can't produce a value, with a stable code.
//! - [`gravity_to_plato`]: SG → °P with Buhl's cubic (PLAN-0002's hello calculation).

mod calc_error;
mod calc_warning;
mod calculated;
mod gravity;

pub use calc_error::CalcError;
pub use calc_warning::CalcWarning;
pub use calculated::Calculated;
pub use gravity::{
    BUHL_SG_TO_PLATO, PLATO_VALIDATED_MAX_SG, PLATO_VALIDATED_MIN_SG, gravity_to_plato,
    plato_validated_range,
};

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
