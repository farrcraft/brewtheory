//! Gravity scale conversions that are models, not exact factors (SPEC-0001 § Gravity).

use bt_units::{Gravity, Plato, Unit, ValidatedRange};

use crate::{CalcError, CalcWarning, Calculated};

/// The coefficients `[c0, c1, c2, c3]` of Buhl's third-order fit
/// °P = c0 + c1·SG + c2·SG² + c3·SG³.
///
/// # Source
/// Buhl, J. "Physical Equations Relating Extract and Relative Density." *Journal of the American
/// Society of Brewing Chemists* (2023), doi:10.1080/03610470.2023.2267947, eq. 41 [SPEC-0001 S2].
/// A fit to the ASBC extract tables (Table 1, from Domke, Harting & Plato 1900) [SPEC-0001 S1].
///
/// # Validity
/// Fitted up to SG 1.083 (about 20 °P). Checked against NBS C440 Table 114 over 0–30 °Bx
/// (SG 1.00000–1.12913), where it is within 0.026 °P (SPEC-0001 Q6 check, 2026-12-15). See
/// [`PLATO_VALIDATED_MIN_SG`] and [`PLATO_VALIDATED_MAX_SG`].
pub const BUHL_SG_TO_PLATO: [f64; 4] = [-613.9427, 1102.9079, -622.5576, 133.5892];

/// The lowest SG at which [`gravity_to_plato`] is validated: 0 °Bx in NBS C440 Table 114.
///
/// # Source
/// Bates et al., *Polarimetry, Saccharimetry and the Sugars*, NBS Circular C440 (1942), Table 114,
/// p. 632, apparent specific gravity 20°/20 °C at 0.0 °Bx [SPEC-0001 S3].
///
/// # Validity
/// The lower end of SPEC-0001's 0–30 °P tolerance range. Below it the conversion still runs, with
/// a warning (SPEC-0001 R-12).
pub const PLATO_VALIDATED_MIN_SG: f64 = 1.000_00;

/// The highest SG at which [`gravity_to_plato`] is validated: 30 °Bx in NBS C440 Table 114.
///
/// # Source
/// Bates et al., *Polarimetry, Saccharimetry and the Sugars*, NBS Circular C440 (1942), Table 114,
/// p. 634, apparent specific gravity 20°/20 °C at 30.0 °Bx [SPEC-0001 S3].
///
/// # Validity
/// The upper end of SPEC-0001's 0–30 °P tolerance range. Above it the conversion still runs, with
/// a warning (SPEC-0001 R-12).
pub const PLATO_VALIDATED_MAX_SG: f64 = 1.129_13;

/// The SG range [`gravity_to_plato`] is validated over (SPEC-0001 § Gravity, Validity).
#[must_use]
pub const fn plato_validated_range() -> ValidatedRange {
    ValidatedRange::new(PLATO_VALIDATED_MIN_SG, PLATO_VALIDATED_MAX_SG, Unit::Sg)
}

/// Converts a gravity to degrees Plato with Buhl's third-order fit:
/// °P = −613.9427 + 1102.9079·SG − 622.5576·SG² + 133.5892·SG³ ([`BUHL_SG_TO_PLATO`]).
///
/// SG is apparent specific gravity at 20 °C/20 °C. Below SG 1.000 the result is negative, an
/// "apparent extract" (SPEC-0001 § Gravity).
///
/// # Source
/// Buhl (2023), eq. 41 [SPEC-0001 S2], chosen by SPEC-0001's Q6 check as the cited fit within
/// ±0.05 °P of NBS C440 Table 114 [SPEC-0001 S3].
///
/// # Validity
/// Within 0.026 °P of NBS C440 Table 114 for SG 1.00000–1.12913 (0–30 °P). Outside that range
/// the result carries [`CalcWarning::OutsideValidatedRange`] (SPEC-0001 R-12). Gravities outside
/// the physical limits (0.950–1.300 SG) can't be constructed, so they never reach this function.
///
/// # Errors
/// [`CalcError::Units`] if the result isn't a finite number. A valid [`Gravity`] always gives a
/// finite result, so this guards the model rather than the input.
pub fn gravity_to_plato(gravity: Gravity) -> Result<Calculated<Plato>, CalcError> {
    let sg = gravity.sg();
    let [c0, c1, c2, c3] = BUHL_SG_TO_PLATO;
    let plato = Plato::from_degrees(c0 + sg * (c1 + sg * (c2 + sg * c3)))?;
    let warning = CalcWarning::from_range_check(plato_validated_range().check(sg));
    Ok(Calculated::new(plato).with_warning(warning))
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use bt_units::UnitsError;
    use proptest::prelude::*;

    /// SPEC-0001 PC-3 and AC-8: the result agrees with the golden table within ±0.05 °P.
    const TOLERANCE_PLATO: f64 = 0.05;

    /// `(°Bx, apparent specific gravity 20°/20 °C)` from Bates et al., *Polarimetry,
    /// Saccharimetry and the Sugars*, NBS Circular C440 (1942), Table 114, pp. 632–634, column 3
    /// [SPEC-0001 S3], every 2 °Bx from 0 to 30. °Bx and °P differ by less than ±0.0005 here, and by
    /// about 0.002 near 0 [SPEC-0001 S4], far inside the tolerance.
    const NBS_C440_TABLE_114: [(f64, f64); 16] = [
        (0.0, 1.000_00),
        (2.0, 1.007_80),
        (4.0, 1.015_69),
        (6.0, 1.023_69),
        (8.0, 1.031_80),
        (10.0, 1.040_03),
        (12.0, 1.048_37),
        (14.0, 1.056_83),
        (16.0, 1.065_42),
        (18.0, 1.074_13),
        (20.0, 1.082_97),
        (22.0, 1.091_94),
        (24.0, 1.101_04),
        (26.0, 1.110_27),
        (28.0, 1.119_63),
        (30.0, 1.129_13),
    ];

    fn plato(sg: f64) -> Calculated<Plato> {
        gravity_to_plato(Gravity::from_sg(sg).unwrap()).unwrap()
    }

    #[test]
    fn agrees_with_nbs_c440_table_114_from_0_to_30_brix() {
        for (brix, sg) in NBS_C440_TABLE_114 {
            let result = plato(sg);
            assert_abs_diff_eq!(result.value.degrees(), brix, epsilon = TOLERANCE_PLATO);
            assert!(result.warnings.is_empty(), "{sg} SG warned");
        }
    }

    #[test]
    fn above_the_validated_range_returns_a_value_with_a_warning() {
        // SPEC-0001 AC-16: 1.140 SG is above 30 °P.
        let result = plato(1.140);
        assert_abs_diff_eq!(result.value.degrees(), 32.214_7, epsilon = 1e-3);
        assert_eq!(
            result.warnings,
            [CalcWarning::OutsideValidatedRange {
                range: plato_validated_range(),
                actual: 1.140,
            }]
        );
    }

    #[test]
    fn below_the_validated_range_returns_negative_apparent_extract_with_a_warning() {
        for sg in [0.990, 0.996] {
            let result = plato(sg);
            assert!(result.value.degrees() < 0.0, "{sg} SG");
            assert_eq!(
                result.warnings,
                [CalcWarning::OutsideValidatedRange {
                    range: plato_validated_range(),
                    actual: sg,
                }]
            );
            assert_eq!(result.warnings[0].code(), "calc.outside_validated_range");
        }
    }

    #[test]
    fn the_plato_input_limits_are_the_sg_limits_through_this_model() {
        // bt-units can't call this crate, so it keeps the °P limits as constants (PLAN-0003 T1).
        // They must stay equal to the model at the SG limits, so a value valid in °P is valid in SG.
        assert_abs_diff_eq!(
            plato(Gravity::MIN_SG).value.degrees(),
            Gravity::MIN_PLATO,
            epsilon = 1e-9
        );
        assert_abs_diff_eq!(
            plato(Gravity::MAX_SG).value.degrees(),
            Gravity::MAX_PLATO,
            epsilon = 1e-9
        );
    }

    #[test]
    fn the_validated_range_states_the_table_bounds_in_sg() {
        let range = plato_validated_range();
        assert_eq!(range.unit, Unit::Sg);
        assert_abs_diff_eq!(range.min, 1.0);
        assert_abs_diff_eq!(range.max, 1.129_13);
    }

    #[test]
    fn gravities_outside_the_physical_limits_are_rejected_with_a_code() {
        // PC-3: outside 0.950–1.300 SG there is no gravity to convert.
        for sg in [0.949, 1.301] {
            let error = CalcError::from(Gravity::from_sg(sg).unwrap_err());
            assert!(matches!(
                error,
                CalcError::Units(UnitsError::OutOfRange { .. })
            ));
            assert_eq!(error.code(), "units.out_of_range");
        }
    }

    proptest! {
        /// More extract means a higher gravity: °P strictly increases with SG over the whole
        /// accepted range (ADR-0003 Decision 4, monotonicity).
        #[test]
        fn plato_increases_with_gravity(
            a in Gravity::MIN_SG..=Gravity::MAX_SG,
            b in Gravity::MIN_SG..=Gravity::MAX_SG,
        ) {
            prop_assume!((a - b).abs() > 1e-9);
            let (low, high) = if a < b { (a, b) } else { (b, a) };
            prop_assert!(plato(low).value.degrees() < plato(high).value.degrees());
        }

        /// Every accepted gravity converts to a finite value, so the error path never fires for a
        /// valid input.
        #[test]
        fn every_accepted_gravity_converts(sg in Gravity::MIN_SG..=Gravity::MAX_SG) {
            let gravity = Gravity::from_sg(sg).unwrap();
            prop_assert!(gravity_to_plato(gravity).is_ok());
        }
    }
}
