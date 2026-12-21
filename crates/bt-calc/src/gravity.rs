//! Gravity scale conversions that are models, not exact factors (SPEC-0001 § Gravity).

use bt_units::{Gravity, Plato, Unit, UnitsError, ValidatedRange};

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
    let plato = Plato::from_degrees(buhl(sg))?;
    Ok(Calculated::new(plato).with_warning(validated_range_warning(sg)))
}

/// How close two successive estimates of [`plato_to_gravity`]'s root must be for it to stop.
///
/// # Source
/// Chosen for this solver (PLAN-0003 T3): eight orders of magnitude below SPEC-0001 AC-9's
/// round-trip tolerance of 1 × 10⁻⁶ SG, and about 50 ulp of an SG near 1.3, so it is reachable in
/// `f64`.
///
/// # Validity
/// For SG between [`Gravity::MIN_SG`] and [`Gravity::MAX_SG`], where Buhl's cubic is strictly
/// increasing, so Newton's method converges in a few steps.
pub const PLATO_INVERSE_TOLERANCE_SG: f64 = 1e-14;

/// The most steps [`plato_to_gravity`] takes. Bisection alone halves the 0.35 SG bracket each step,
/// so 100 steps are far more than `f64` can resolve; Newton's method converges in about five.
const PLATO_INVERSE_MAX_STEPS: usize = 100;

/// Converts degrees Plato to a gravity by inverting Buhl's third-order fit ([`BUHL_SG_TO_PLATO`])
/// numerically: Newton's method, kept inside a bracket that shrinks each step, with a bisection
/// step whenever Newton's would leave it.
///
/// It inverts the same cubic [`gravity_to_plato`] uses rather than a second published fit, so
/// SG → °P → SG returns the gravity within 1 × 10⁻⁶ SG (SPEC-0001 R-7, AC-9; PLAN-0003
/// § Conversions). The cubic strictly increases over the accepted SG range, so the root is unique.
///
/// # Source
/// The inverse of Buhl (2023), eq. 41 [SPEC-0001 S2].
///
/// # Validity
/// The same as [`gravity_to_plato`]: within 0.05 °P of NBS C440 Table 114 for SG 1.00000–1.12913
/// (0–30 °P); outside it the result carries [`CalcWarning::OutsideValidatedRange`], stated in SG.
///
/// # Errors
/// [`CalcError::Units`] with [`bt_units::UnitsError::OutOfRange`] if `plato` is outside
/// [`Gravity::MIN_PLATO`] to [`Gravity::MAX_PLATO`], the accepted SG range through this model.
pub fn plato_to_gravity(plato: Plato) -> Result<Calculated<Gravity>, CalcError> {
    let degrees = plato.degrees();
    if !(Gravity::MIN_PLATO..=Gravity::MAX_PLATO).contains(&degrees) {
        return Err(UnitsError::OutOfRange {
            unit: Unit::Plato,
            min: Some(Gravity::MIN_PLATO),
            max: Some(Gravity::MAX_PLATO),
            actual: degrees,
        }
        .into());
    }
    let sg = solve_buhl(degrees);
    let gravity = Gravity::from_sg(sg)?;
    Ok(Calculated::new(gravity).with_warning(validated_range_warning(sg)))
}

/// Buhl's cubic at `sg`, in °P.
fn buhl(sg: f64) -> f64 {
    let [c0, c1, c2, c3] = BUHL_SG_TO_PLATO;
    c0 + sg * (c1 + sg * (c2 + sg * c3))
}

/// The slope of Buhl's cubic at `sg`, in °P per SG. Positive over the accepted SG range.
fn buhl_slope(sg: f64) -> f64 {
    let [_, c1, c2, c3] = BUHL_SG_TO_PLATO;
    c1 + sg * (2.0 * c2 + 3.0 * c3 * sg)
}

/// The SG at which Buhl's cubic equals `degrees`, which the caller keeps within the cubic's values
/// at the SG limits. Always returns an SG within the limits.
fn solve_buhl(degrees: f64) -> f64 {
    let (mut low, mut high) = (Gravity::MIN_SG, Gravity::MAX_SG);
    // `MIN_PLATO` and `MAX_PLATO` are the cubic at the limits, rounded to 10 digits, so a limit
    // value may fall a rounding error outside the bracket: it is the limit itself.
    if buhl(low) >= degrees {
        return low;
    }
    if buhl(high) <= degrees {
        return high;
    }
    let mut sg = 0.5 * (low + high);
    for _ in 0..PLATO_INVERSE_MAX_STEPS {
        let excess = buhl(sg) - degrees;
        if excess < 0.0 {
            low = sg;
        } else {
            high = sg;
        }
        let newton = sg - excess / buhl_slope(sg);
        let next = if low < newton && newton < high {
            newton
        } else {
            0.5 * (low + high)
        };
        if (next - sg).abs() <= PLATO_INVERSE_TOLERANCE_SG {
            return next;
        }
        sg = next;
    }
    sg
}

/// The warning for an SG outside the range Buhl's cubic is validated over, if it is.
fn validated_range_warning(sg: f64) -> Option<CalcWarning> {
    CalcWarning::from_range_check(plato_validated_range().check(sg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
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

    fn gravity(degrees: f64) -> Calculated<Gravity> {
        plato_to_gravity(Plato::from_degrees(degrees).unwrap()).unwrap()
    }

    #[test]
    fn the_inverse_returns_each_table_gravity_from_its_plato() {
        for (_, sg) in NBS_C440_TABLE_114 {
            let result = gravity(plato(sg).value.degrees());
            assert_abs_diff_eq!(result.value.sg(), sg, epsilon = 1e-9);
            // At the table's ends the round trip may land a few ulp outside the validated range.
            let interior = PLATO_VALIDATED_MIN_SG < sg && sg < PLATO_VALIDATED_MAX_SG;
            assert!(!interior || result.warnings.is_empty(), "{sg} SG warned");
        }
    }

    #[test]
    fn the_plato_limits_invert_to_the_sg_limits() {
        assert_abs_diff_eq!(
            gravity(Gravity::MIN_PLATO).value.sg(),
            Gravity::MIN_SG,
            epsilon = 1e-9
        );
        assert_abs_diff_eq!(
            gravity(Gravity::MAX_PLATO).value.sg(),
            Gravity::MAX_SG,
            epsilon = 1e-9
        );
    }

    #[test]
    fn the_inverse_warns_outside_the_validated_range_in_sg() {
        // SPEC-0001 AC-16, in the °P → SG direction: 32.2 °P is above 30 °P.
        let high = gravity(32.2);
        assert_abs_diff_eq!(high.value.sg(), 1.14, epsilon = 1e-3);
        assert!(matches!(
            high.warnings.as_slice(),
            [CalcWarning::OutsideValidatedRange { range, .. }] if *range == plato_validated_range()
        ));
        assert_eq!(gravity(-1.0).warnings.len(), 1);
    }

    #[test]
    fn plato_outside_the_limits_is_rejected_with_the_limits_in_plato() {
        for degrees in [Gravity::MIN_PLATO - 0.01, Gravity::MAX_PLATO + 0.01] {
            let error = plato_to_gravity(Plato::from_degrees(degrees).unwrap()).unwrap_err();
            assert_eq!(
                error,
                CalcError::Units(UnitsError::OutOfRange {
                    unit: Unit::Plato,
                    min: Some(Gravity::MIN_PLATO),
                    max: Some(Gravity::MAX_PLATO),
                    actual: degrees,
                })
            );
        }
    }

    proptest! {
        /// SPEC-0001 AC-9: SG → °P → SG returns the gravity within 1 × 10⁻⁶ SG over the whole
        /// accepted range.
        #[test]
        fn sg_to_plato_and_back_round_trips(sg in Gravity::MIN_SG..=Gravity::MAX_SG) {
            let back = gravity(plato(sg).value.degrees()).value.sg();
            prop_assert!((back - sg).abs() <= 1e-6, "{sg} SG came back as {back}");
        }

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
