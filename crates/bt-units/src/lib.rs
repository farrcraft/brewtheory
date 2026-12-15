//! Quantities, brewing scales, unit conversions, and display formatting.
//!
//! This is the lowest layer of the BrewTheory core (ADR-0003 Decision 5). It must stay pure: no
//! I/O, clocks, randomness, async runtimes, or panics. Quantity types arrive with PLAN-0002.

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
