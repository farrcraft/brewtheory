//! The color scale conversion that is a fit, not a definition: SRM ↔ °Lovibond (SPEC-0001
//! § Color). SRM ↔ EBC follows from the two methods' definitions, so it is exact and lives in
//! `bt-units`.

/// The slope of SRM = [`SRM_PER_LOVIBOND`] × °L − [`SRM_OFFSET_LOVIBOND`].
///
/// # Source
/// Wikipedia, "Standard Reference Method" (revision 1352701504, 2026-05-05), from "a comparison of
/// EBC and Lovibond data published by modern maltsters" [SPEC-0001 S7]. A secondary source: no
/// primary source was found (SPEC-0001 Q8). It agrees with the maltster convention
/// °L = 0.375 × EBC + 0.56 once SRM = EBC / 1.97 is substituted.
///
/// # Validity
/// Gives a positive SRM from about 0.56 °L, so inputs below [`bt_units::MIN_LOVIBOND`] are
/// rejected. Best for pale colors ("10 °L ~ 12.7 SRM"); it worsens for darker beers and worts
/// [SPEC-0001 S7].
pub const SRM_PER_LOVIBOND: f64 = 1.3546;

/// The offset of SRM = [`SRM_PER_LOVIBOND`] × °L − [`SRM_OFFSET_LOVIBOND`], in SRM.
///
/// # Source
/// Wikipedia, "Standard Reference Method" (revision 1352701504, 2026-05-05) [SPEC-0001 S7], as
/// for [`SRM_PER_LOVIBOND`].
///
/// # Validity
/// As for [`SRM_PER_LOVIBOND`].
pub const SRM_OFFSET_LOVIBOND: f64 = 0.76;

/// A color in °L as SRM: SRM = 1.3546 × °L − 0.76.
///
/// # Source
/// Wikipedia, "Standard Reference Method" [SPEC-0001 S7]; see [`SRM_PER_LOVIBOND`].
///
/// # Validity
/// For °L at or above [`bt_units::MIN_LOVIBOND`], which the caller checks. Best for pale colors.
pub(crate) fn lovibond_to_srm(lovibond: f64) -> f64 {
    SRM_PER_LOVIBOND * lovibond - SRM_OFFSET_LOVIBOND
}

/// A color in SRM as °L: °L = (SRM + 0.76) / 1.3546, the exact inverse of [`lovibond_to_srm`].
///
/// # Source
/// Wikipedia, "Standard Reference Method" [SPEC-0001 S7]; see [`SRM_PER_LOVIBOND`].
///
/// # Validity
/// For SRM at or above 0, which the caller checks. Best for pale colors. SRM 0 gives about
/// 0.56 °L, below the lowest °L accepted as input.
pub(crate) fn srm_to_lovibond(srm: f64) -> f64 {
    (srm + SRM_OFFSET_LOVIBOND) / SRM_PER_LOVIBOND
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use proptest::prelude::*;

    #[test]
    fn ten_lovibond_is_12_786_srm() {
        // SPEC-0001 AC-12.
        approx::assert_abs_diff_eq!(lovibond_to_srm(10.0), 12.786, epsilon = 1e-3);
    }

    proptest! {
        /// SPEC-0001 AC-12: °L → SRM → °L returns the value within 1 part in 10⁹.
        #[test]
        fn lovibond_round_trips(lovibond in bt_units::MIN_LOVIBOND..1_000.0) {
            let back = srm_to_lovibond(lovibond_to_srm(lovibond));
            assert_relative_eq!(back, lovibond, max_relative = 1e-9);
        }
    }
}
