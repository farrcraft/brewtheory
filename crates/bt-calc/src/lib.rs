//! Pure brewing calculations, models, and warnings.
//!
//! Depends only on `bt-units` (ADR-0003 Decision 5). Every calculation is a pure function with a
//! cited source and a stated validity range (ADR-0003 Decision 4). Calculations arrive with
//! PLAN-0002.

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
