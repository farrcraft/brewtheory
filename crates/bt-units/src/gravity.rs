//! Gravity, a brewing scale (ADR-0003 Decision 1): a hand-written newtype, canonical in SG.

use crate::{Unit, UnitsError};

/// A wort, must, or beer gravity, stored as apparent specific gravity at 20 °C/20 °C
/// (SPEC-0001 § Gravity). Once constructed it is finite and within the physical limits.
///
/// Conversions to °Plato are a cited model, so they live in `bt-calc` (PLAN-0002 T2).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Gravity(f64);

impl Gravity {
    /// The lowest accepted gravity, in SG.
    ///
    /// # Source
    /// SPEC-0001 § Supported units, physical limits for gravity (owner, Q1, 2026-12-15). Wide enough
    /// for dry wines (SG below 1.000).
    ///
    /// # Validity
    /// A product limit, not a formula: inputs below it are rejected (SPEC-0001 R-11).
    pub const MIN_SG: f64 = 0.950;

    /// The highest accepted gravity, in SG.
    ///
    /// # Source
    /// SPEC-0001 § Supported units, physical limits for gravity (owner, Q1, 2026-12-15). Wide enough
    /// for strong meads and dessert-wine musts.
    ///
    /// # Validity
    /// A product limit, not a formula: inputs above it are rejected (SPEC-0001 R-11).
    pub const MAX_SG: f64 = 1.300;

    /// The lowest accepted gravity in °P (and °Bx): [`Self::MIN_SG`] converted with the model the
    /// conversion uses, so a value valid in °P is valid in SG (PLAN-0003 § The unit table).
    ///
    /// # Source
    /// Buhl, J. "Physical Equations Relating Extract and Relative Density." *Journal of the
    /// American Society of Brewing Chemists* (2023), eq. 41 [SPEC-0001 S2], evaluated at SG 0.950.
    /// `bt-calc`'s tests check that it equals `gravity_to_plato(MIN_SG)`.
    ///
    /// # Validity
    /// A product limit derived from [`Self::MIN_SG`]: inputs below it are rejected (SPEC-0001 R-11).
    pub const MIN_PLATO: f64 = -13.502_388_65;

    /// The highest accepted gravity in °P (and °Bx): [`Self::MAX_SG`] converted with the model the
    /// conversion uses.
    ///
    /// # Source
    /// Buhl (2023), eq. 41 [SPEC-0001 S2], evaluated at SG 1.300. `bt-calc`'s tests check that it
    /// equals `gravity_to_plato(MAX_SG)`.
    ///
    /// # Validity
    /// A product limit derived from [`Self::MAX_SG`]: inputs above it are rejected (SPEC-0001 R-11).
    pub const MAX_PLATO: f64 = 61.210_698_4;

    /// A gravity from a specific gravity reading.
    ///
    /// # Errors
    /// - [`UnitsError::NotFinite`] if `sg` is NaN or infinite.
    /// - [`UnitsError::OutOfRange`] if `sg` is outside [`Self::MIN_SG`] to [`Self::MAX_SG`].
    pub fn from_sg(sg: f64) -> Result<Self, UnitsError> {
        if !sg.is_finite() {
            return Err(UnitsError::NotFinite { unit: Unit::Sg });
        }
        if !(Self::MIN_SG..=Self::MAX_SG).contains(&sg) {
            return Err(UnitsError::OutOfRange {
                unit: Unit::Sg,
                min: Some(Self::MIN_SG),
                max: Some(Self::MAX_SG),
                actual: sg,
            });
        }
        Ok(Self(sg))
    }

    /// The specific gravity.
    #[must_use]
    pub const fn sg(self) -> f64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_limits_and_values_between() {
        for sg in [0.950, 0.990, 1.000, 1.050, 1.300] {
            let gravity = Gravity::from_sg(sg).unwrap();
            approx::assert_relative_eq!(gravity.sg(), sg);
        }
    }

    #[test]
    fn rejects_non_finite_values() {
        for sg in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Gravity::from_sg(sg),
                Err(UnitsError::NotFinite { unit: Unit::Sg })
            );
        }
    }

    #[test]
    fn rejects_values_outside_the_limits() {
        for sg in [0.949, 1.301, 0.0, -1.0] {
            let error = Gravity::from_sg(sg).unwrap_err();
            assert_eq!(
                error,
                UnitsError::OutOfRange {
                    unit: Unit::Sg,
                    min: Some(0.950),
                    max: Some(1.300),
                    actual: sg,
                }
            );
            assert_eq!(error.code(), "units.out_of_range");
        }
    }
}
