//! Degrees Plato, a brewing scale (ADR-0003 Decision 1): a hand-written newtype.

use crate::{Unit, UnitsError};

/// An extract reading in degrees Plato (°P): percent extract by mass, as defined by the ASBC
/// tables (SPEC-0001 § Gravity).
///
/// Gravity is canonical in SG ([`crate::Gravity`]); a `Plato` is the result of `bt-calc`'s cited
/// SG → °P model. It can be negative: below SG 1.000 the model gives an "apparent extract"
/// (SPEC-0001 § Gravity, Validity). Physical limits for °P *input* arrive with the °P → SG
/// inverse in SPEC-0001's plan.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Plato(f64);

impl Plato {
    /// A reading of `degrees` °P.
    ///
    /// # Errors
    /// [`UnitsError::NotFinite`] if `degrees` is NaN or infinite.
    pub fn from_degrees(degrees: f64) -> Result<Self, UnitsError> {
        if degrees.is_finite() {
            Ok(Self(degrees))
        } else {
            Err(UnitsError::NotFinite { unit: Unit::Plato })
        }
    }

    /// The reading, in °P.
    #[must_use]
    pub const fn degrees(self) -> f64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_finite_values_including_negative_apparent_extract() {
        for degrees in [-13.5, 0.0, 12.0, 61.2] {
            approx::assert_relative_eq!(Plato::from_degrees(degrees).unwrap().degrees(), degrees);
        }
    }

    #[test]
    fn rejects_non_finite_values() {
        for degrees in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Plato::from_degrees(degrees),
                Err(UnitsError::NotFinite { unit: Unit::Plato })
            );
        }
    }
}
