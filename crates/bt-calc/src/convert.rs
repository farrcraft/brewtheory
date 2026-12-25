//! The single conversion entry point for every unit of every kind, and the metadata of the
//! conversions that rest on a model or a measured constant (SPEC-0001 R-6, R-9; PLAN-0003
//! § Conversions).

use bt_units::quantity::convert_exact;
use bt_units::{Gravity, Limits, MIN_LOVIBOND, Plato, Quantity, QuantityKind, Unit, UnitsError};

use crate::color::{lovibond_to_srm, srm_to_lovibond};
use crate::{
    CalcError, Calculated, PLATO_VALIDATED_MAX_SG, PLATO_VALIDATED_MIN_SG, gravity_to_plato,
    plato_to_gravity,
};

/// Converts `value`, a `kind` in `from`, to `to`. Exact conversions come from `bt-units`; gravity
/// scales and °Lovibond go through their cited models, whose results carry a warning outside the
/// model's validated range (SPEC-0001 R-12).
///
/// °Bx is numerically equal to °P (SPEC-0001 § Gravity), so °P ↔ °Bx returns the value unchanged,
/// with the same warning as °P → SG.
///
/// # Source
/// Exact pairs: [`convert_exact`] (NIST SP 811; the ASBC and EBC color method definitions; NIST's
/// density of CO₂). Gravity: Buhl (2023), eq. 41, and its inverse [SPEC-0001 S2], with °Bx = °P
/// [SPEC-0001 S4]. °Lovibond: Wikipedia, "Standard Reference Method" [SPEC-0001 S7].
///
/// # Validity
/// Any value within the kind's physical limits in `from` (SPEC-0001 § Supported units). Gravity
/// results are validated for SG 1.00000–1.12913 and warn outside it; the °L fit is best for pale
/// colors ([`conversion_info`] states each range).
///
/// # Errors
/// - [`CalcError::Units`] if `from` or `to` isn't one of the kind's units, or `value` isn't finite
///   or is outside the kind's physical limits in `from` (SPEC-0001 R-10, R-11).
/// - [`CalcError::NoConversion`] if no conversion is defined for the pair. Every pair in the unit
///   table has one.
pub fn convert(
    kind: QuantityKind,
    value: f64,
    from: Unit,
    to: Unit,
) -> Result<Calculated<f64>, CalcError> {
    let quantity = Quantity::new(kind, value, from)?;
    if let Some(exact) = convert_exact(quantity, to)? {
        return Ok(Calculated::new(exact));
    }
    match kind {
        QuantityKind::Gravity => convert_gravity(value, from, to),
        QuantityKind::Color => {
            convert_color(quantity, to)?.ok_or(CalcError::NoConversion { kind, from, to })
        }
        _ => Err(CalcError::NoConversion { kind, from, to }),
    }
}

/// Converts between two different gravity scales through SG.
fn convert_gravity(value: f64, from: Unit, to: Unit) -> Result<Calculated<f64>, CalcError> {
    let no_conversion = CalcError::NoConversion {
        kind: QuantityKind::Gravity,
        from,
        to,
    };
    let gravity = match from {
        Unit::Sg => Calculated::new(Gravity::from_sg(value)?),
        Unit::Plato | Unit::Brix => plato_to_gravity(Plato::from_degrees(value)?)?,
        _ => return Err(no_conversion),
    };
    match (from, to) {
        (_, Unit::Sg) => Ok(gravity.map(Gravity::sg)),
        // °Bx = °P, so the value is unchanged; the inverse gave the warning.
        (Unit::Plato | Unit::Brix, Unit::Plato | Unit::Brix) => Ok(gravity.map(|_| value)),
        (_, Unit::Plato | Unit::Brix) => Ok(gravity_to_plato(gravity.value)?.map(Plato::degrees)),
        _ => Err(no_conversion),
    }
}

/// Converts a color to or from °L through SRM. `None` if neither unit is °L.
fn convert_color(quantity: Quantity, to: Unit) -> Result<Option<Calculated<f64>>, CalcError> {
    if quantity.unit() == Unit::Lovibond {
        let srm = lovibond_to_srm(quantity.value());
        let srm = Quantity::new(QuantityKind::Color, srm, Unit::Srm)?;
        return Ok(convert_exact(srm, to)?.map(Calculated::new));
    }
    if to == Unit::Lovibond {
        let srm = convert_exact(quantity, Unit::Srm)?;
        return Ok(srm.map(|srm| Calculated::new(srm_to_lovibond(srm))));
    }
    Ok(None)
}

/// What a conversion rests on, for the formula detail (SPEC-0001 R-9, SPEC-0002 R-13).
///
/// The core owns the model ids and the citation text, next to the `# Source` doc comments, so
/// there is one place to fix them (PLAN-0003 § Conversions). Notes are stable codes, which the UI
/// renders as text, as it does for errors and warnings (ADR-0003 Decision 3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConversionInfo {
    /// The model's stable id, such as `gravity.buhl_2023_eq41`.
    pub model: &'static str,
    /// The model's name, shown next to a result that uses it (SPEC-0002 R-18). Like the citation, it
    /// isn't localized.
    pub name: &'static str,
    /// The source citation. Bibliographic text isn't localized.
    pub source: &'static str,
    /// Codes of the notes the formula detail shows, in order.
    pub notes: &'static [&'static str],
    /// The range the conversion is validated over, in [`Self::validity_unit`]. A missing bound
    /// means no limit on that side.
    pub validity: Limits,
    /// The unit of [`Self::validity`].
    pub validity_unit: Unit,
}

/// The metadata of the conversion from `from` to `to` for `kind`: every pair of gravity, color,
/// and carbonation units (SPEC-0001 R-9). `None` for a unit to itself, and for the other kinds,
/// whose conversions are exact SI definitions.
///
/// # Errors
/// [`UnitsError::UnitNotAllowed`] if `from` or `to` isn't one of the kind's units.
pub fn conversion_info(
    kind: QuantityKind,
    from: Unit,
    to: Unit,
) -> Result<Option<ConversionInfo>, UnitsError> {
    for unit in [from, to] {
        if !kind.allows(unit) {
            return Err(UnitsError::UnitNotAllowed { kind, unit });
        }
    }
    if from == to {
        return Ok(None);
    }
    let involves = |unit: Unit| from == unit || to == unit;
    Ok(match kind {
        QuantityKind::Gravity if !involves(Unit::Sg) => Some(BRIX_EQUALS_PLATO),
        QuantityKind::Gravity if involves(Unit::Brix) => Some(BUHL_BRIX),
        QuantityKind::Gravity => Some(BUHL),
        QuantityKind::Color if involves(Unit::Lovibond) => Some(SRM_LOVIBOND),
        QuantityKind::Color => Some(EBC_SRM),
        QuantityKind::Carbonation => Some(CO2_DENSITY),
        _ => None,
    })
}

const BUHL_SOURCE: &str = "Buhl, J. \"Physical Equations Relating Extract and Relative Density.\" \
    Journal of the American Society of Brewing Chemists (2023), eq. 41, \
    doi:10.1080/03610470.2023.2267947. Checked against Bates et al., NBS Circular C440 (1942), \
    Table 114.";

const GRAVITY_VALIDITY: Limits = Limits {
    min: Some(PLATO_VALIDATED_MIN_SG),
    max: Some(PLATO_VALIDATED_MAX_SG),
};

/// SG ↔ °P: Buhl's cubic and its numerical inverse.
const BUHL: ConversionInfo = ConversionInfo {
    model: "gravity.buhl_2023_eq41",
    name: "Buhl cubic",
    source: BUHL_SOURCE,
    notes: &["conversion.apparent_extract_below_1000"],
    validity: GRAVITY_VALIDITY,
    validity_unit: Unit::Sg,
};

/// SG ↔ °Bx: Buhl's cubic, with °Bx = °P.
const BUHL_BRIX: ConversionInfo = ConversionInfo {
    notes: &[
        "conversion.apparent_extract_below_1000",
        "conversion.brix_equals_plato",
        "conversion.brix_not_refractometer",
    ],
    ..BUHL
};

/// °P ↔ °Bx: numerically equal for density-based values.
const BRIX_EQUALS_PLATO: ConversionInfo = ConversionInfo {
    model: "gravity.brix_equals_plato",
    name: "°Bx equals °P",
    source: "Wikipedia, \"Brix\" (revision 1366665179, 2026-07-29), section \"Specific gravity\".",
    notes: &[
        "conversion.brix_equals_plato",
        "conversion.brix_not_refractometer",
    ],
    validity: GRAVITY_VALIDITY,
    validity_unit: Unit::Sg,
};

/// SRM ↔ EBC: both are absorbance at 430 nm, in different cells.
const EBC_SRM: ConversionInfo = ConversionInfo {
    model: "color.ebc_srm_definition",
    name: "EBC and SRM definitions",
    source: "ASBC Methods of Analysis, Beer-10 \"Color\", Part A, doi:10.1094/ASBCMethod-Beer10; \
        Analytica-EBC method 9.6 \"Colour of Beer: Spectrophotometric Method\"; \
        MEBAK B-400.03.110.",
    notes: &["conversion.ebc_factor_often_1_97"],
    validity: Limits {
        min: Some(0.0),
        max: None,
    },
    validity_unit: Unit::Srm,
};

/// SRM ↔ °L: the maltsters' fit.
const SRM_LOVIBOND: ConversionInfo = ConversionInfo {
    model: "color.srm_lovibond",
    name: "Maltsters' linear fit",
    source: "Wikipedia, \"Standard Reference Method\" (revision 1352701504, 2026-05-05).",
    notes: &[
        "conversion.lovibond_primary_source_unknown",
        "conversion.lovibond_worse_for_dark_colors",
        "conversion.lovibond_is_a_malt_scale",
    ],
    validity: Limits {
        min: Some(MIN_LOVIBOND),
        max: None,
    },
    validity_unit: Unit::Lovibond,
};

/// vol ↔ g/L: the measured density of CO₂ at 0 °C and 101.325 kPa.
const CO2_DENSITY: ConversionInfo = ConversionInfo {
    model: "carbonation.co2_density_stp",
    name: "CO₂ density at 0 °C",
    source: "NIST Chemistry WebBook, SRD 69, \"Thermophysical Properties of Fluid Systems\": \
        carbon dioxide at 273.15 K and 1 atm, 1.9768 kg/m³.",
    notes: &["conversion.co2_factor_often_1_96"],
    validity: Limits {
        min: Some(0.0),
        max: None,
    },
    validity_unit: Unit::Volumes,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CalcWarning, plato_validated_range};
    use QuantityKind as K;
    use approx::{assert_abs_diff_eq, assert_relative_eq};
    use bt_units::{UnitPreferences, UnitSystem};
    use proptest::prelude::*;

    fn value_of(kind: K, value: f64, from: Unit, to: Unit) -> f64 {
        convert(kind, value, from, to).unwrap().value
    }

    #[test]
    fn a_preference_change_redisplays_the_same_quantities() {
        // The core half of SPEC-0001 AC-24: a US calculator's values, after the brewer switches to
        // Metric with gravity in °P, as (kind, US value, new unit, new value, tolerance).
        let us = UnitPreferences::new(UnitSystem::Us);
        let mut changed = us.clone();
        changed.set_system(UnitSystem::Metric);
        changed.set_override(K::Gravity, Unit::Plato).unwrap();
        let cases = [
            (K::VolumeLarge, 5.0, Unit::Liter, 18.927_058_92, 1e-7),
            (K::VolumeSmall, 12.0, Unit::Milliliter, 354.88, 0.01),
            (K::MassLarge, 1.0, Unit::Kilogram, 0.453_592_37, 1e-9),
            (K::MassSmall, 1.0, Unit::Gram, 28.349_523_125, 1e-7),
            (K::Temperature, 152.0, Unit::Celsius, 200.0 / 3.0, 1e-9),
            (K::TemperatureDifference, 9.0, Unit::Celsius, 5.0, 1e-9),
            (K::Time, 60.0, Unit::Minute, 60.0, 1e-9),
            (K::VolumeRate, 1.0, Unit::LiterPerHour, 3.785_411_784, 1e-9),
            (K::Pressure, 30.0, Unit::Bar, 2.0684, 1e-3),
            (K::Gravity, 1.050, Unit::Plato, 12.39, 0.05),
            (K::Color, 10.0, Unit::Ebc, 250.0 / 12.7, 1e-9),
            (K::Carbonation, 2.5, Unit::Volumes, 2.5, 1e-9),
            (K::Percentage, 5.0, Unit::Percent, 5.0, 1e-9),
        ];
        assert_eq!(cases.len(), K::ALL.len());
        for (kind, value, unit, expected, tolerance) in cases {
            assert_eq!(changed.unit_for(kind), unit, "{kind:?}");
            let shown = value_of(kind, value, us.unit_for(kind), unit);
            assert_abs_diff_eq!(shown, expected, epsilon = tolerance);
            // Changing the preference back shows the original values.
            let back = value_of(kind, shown, unit, us.unit_for(kind));
            assert_abs_diff_eq!(back, value, epsilon = 1e-6);
        }
    }

    /// A value inside `kind`'s physical limits in `unit`.
    fn valid_value(kind: K, unit: Unit) -> f64 {
        match kind.limits(unit).unwrap() {
            Limits {
                min: Some(min),
                max: Some(max),
            } => 0.5 * (min + max),
            Limits { min: Some(min), .. } => min + 1.0,
            _ => 1.0,
        }
    }

    /// Every ordered pair of units of every kind, the same unit included.
    fn every_pair() -> impl Iterator<Item = (K, Unit, Unit)> {
        K::ALL.into_iter().flat_map(|kind| {
            kind.units()
                .iter()
                .flat_map(move |&from| kind.units().iter().map(move |&to| (kind, from, to)))
        })
    }

    #[test]
    fn every_pair_in_the_unit_table_converts() {
        for (kind, from, to) in every_pair() {
            let result = convert(kind, valid_value(kind, from), from, to);
            assert!(result.is_ok(), "{kind}: {from} → {to}: {result:?}");
        }
    }

    #[test]
    fn exact_pairs_match_bt_units_without_warnings() {
        // SPEC-0001 AC-11: 10 SRM is 250 / 12.7 EBC.
        let ebc = convert(K::Color, 10.0, Unit::Srm, Unit::Ebc).unwrap();
        assert_relative_eq!(ebc.value, 250.0 / 12.7, max_relative = 1e-9);
        assert!(ebc.warnings.is_empty());
        assert_relative_eq!(
            value_of(K::VolumeLarge, 5.0, Unit::UsGallon, Unit::Liter),
            18.927_058_92,
            max_relative = 1e-9
        );
    }

    #[test]
    fn twelve_plato_is_twelve_brix_and_sg_to_brix_equals_sg_to_plato() {
        // SPEC-0001 AC-10.
        assert_abs_diff_eq!(value_of(K::Gravity, 12.0, Unit::Plato, Unit::Brix), 12.0);
        assert_abs_diff_eq!(value_of(K::Gravity, 12.0, Unit::Brix, Unit::Plato), 12.0);
        for sg in [0.990, 1.000, 1.048, 1.100, 1.250] {
            let plato = value_of(K::Gravity, sg, Unit::Sg, Unit::Plato);
            let brix = value_of(K::Gravity, sg, Unit::Sg, Unit::Brix);
            assert_abs_diff_eq!(brix, plato);
        }
    }

    #[test]
    fn ten_lovibond_is_12_786_srm_and_its_ebc() {
        // SPEC-0001 AC-12.
        let srm = convert(K::Color, 10.0, Unit::Lovibond, Unit::Srm).unwrap();
        assert_abs_diff_eq!(srm.value, 12.786, epsilon = 1e-3);
        assert!(srm.warnings.is_empty());
        assert_relative_eq!(
            value_of(K::Color, 10.0, Unit::Lovibond, Unit::Ebc),
            srm.value * 25.0 / 12.7,
            max_relative = 1e-9
        );
    }

    #[test]
    fn gravity_outside_the_validated_range_warns_in_every_direction() {
        // SPEC-0001 AC-16: 1.140 SG is above 30 °P; 0.996 SG gives a negative °P.
        let high = convert(K::Gravity, 1.140, Unit::Sg, Unit::Plato).unwrap();
        assert_abs_diff_eq!(high.value, 32.214_7, epsilon = 1e-3);
        let expected = [CalcWarning::OutsideValidatedRange {
            range: plato_validated_range(),
            actual: 1.140,
        }];
        assert_eq!(high.warnings, expected);
        let dry = convert(K::Gravity, 0.996, Unit::Sg, Unit::Brix).unwrap();
        assert!(dry.value < 0.0);
        assert_eq!(dry.warnings.len(), 1);
        // The other directions warn once, too: °P → SG, and °P → °Bx through the same check.
        for (from, to) in [(Unit::Plato, Unit::Sg), (Unit::Plato, Unit::Brix)] {
            assert_eq!(
                convert(K::Gravity, 40.0, from, to).unwrap().warnings.len(),
                1
            );
        }
        assert!(
            convert(K::Gravity, 12.0, Unit::Plato, Unit::Sg)
                .unwrap()
                .warnings
                .is_empty()
        );
    }

    #[test]
    fn invalid_inputs_and_units_are_rejected_with_their_codes() {
        let cases = [
            (
                K::Gravity,
                1.350,
                Unit::Sg,
                Unit::Plato,
                "units.out_of_range",
            ),
            (K::Gravity, 62.0, Unit::Brix, Unit::Sg, "units.out_of_range"),
            (
                K::Color,
                0.3,
                Unit::Lovibond,
                Unit::Srm,
                "units.out_of_range",
            ),
            (
                K::Color,
                f64::NAN,
                Unit::Srm,
                Unit::Lovibond,
                "units.not_finite",
            ),
            (
                K::Color,
                10.0,
                Unit::Srm,
                Unit::Plato,
                "units.unit_not_allowed",
            ),
            (
                K::MassSmall,
                1.0,
                Unit::Gram,
                Unit::Pound,
                "units.unit_not_allowed",
            ),
        ];
        for (kind, value, from, to, code) in cases {
            let error = convert(kind, value, from, to).unwrap_err();
            assert_eq!(error.code(), code, "{kind}: {value} {from} → {to}");
        }
    }

    #[test]
    fn every_non_linear_pair_has_a_citation_and_a_validated_range() {
        // SPEC-0001 AC-17 and R-9: gravity and color scales, and CO₂ units.
        let non_linear = [K::Gravity, K::Color, K::Carbonation];
        for (kind, from, to) in every_pair() {
            let info = conversion_info(kind, from, to).unwrap();
            if from == to || !non_linear.contains(&kind) {
                assert_eq!(info, None, "{kind}: {from} → {to}");
                continue;
            }
            let info = info.unwrap();
            assert!(!info.model.is_empty() && !info.source.is_empty());
            assert!(!info.name.is_empty());
            assert!(info.validity.min.is_some() || info.validity.max.is_some());
            assert!(kind.allows(info.validity_unit), "{}", info.model);
            assert!(
                info.notes
                    .iter()
                    .all(|note| note.starts_with("conversion."))
            );
        }
    }

    #[test]
    fn the_gravity_metadata_states_the_range_the_warning_uses() {
        let info = conversion_info(K::Gravity, Unit::Sg, Unit::Plato)
            .unwrap()
            .unwrap();
        let range = plato_validated_range();
        assert_eq!(info.validity_unit, range.unit);
        assert_eq!(info.validity.min, Some(range.min));
        assert_eq!(info.validity.max, Some(range.max));
        assert_eq!(info.model, "gravity.buhl_2023_eq41");
        let lovibond = conversion_info(K::Color, Unit::Ebc, Unit::Lovibond)
            .unwrap()
            .unwrap();
        assert_eq!(lovibond.model, "color.srm_lovibond");
        assert_eq!(lovibond.validity.min, Some(MIN_LOVIBOND));
    }

    #[test]
    fn conversion_info_rejects_units_outside_the_kind() {
        assert_eq!(
            conversion_info(K::Gravity, Unit::Sg, Unit::Srm),
            Err(UnitsError::UnitNotAllowed {
                kind: K::Gravity,
                unit: Unit::Srm
            })
        );
    }

    proptest! {
        /// SPEC-0001 AC-9 through the entry point, for both °P and °Bx.
        #[test]
        fn gravity_round_trips_within_a_millionth(
            sg in Gravity::MIN_SG..=Gravity::MAX_SG,
            to_brix in any::<bool>(),
        ) {
            let scale = if to_brix { Unit::Brix } else { Unit::Plato };
            let degrees = value_of(K::Gravity, sg, Unit::Sg, scale);
            let back = value_of(K::Gravity, degrees, scale, Unit::Sg);
            prop_assert!((back - sg).abs() <= 1e-6, "{sg} SG came back as {back}");
        }

        /// SPEC-0001 AC-12 and R-7: °L → SRM or EBC → °L returns the value within 1 part in 10⁹.
        #[test]
        fn lovibond_round_trips_through_srm_and_ebc(
            lovibond in MIN_LOVIBOND..1_000.0,
            through_ebc in any::<bool>(),
        ) {
            let other = if through_ebc { Unit::Ebc } else { Unit::Srm };
            let color = value_of(K::Color, lovibond, Unit::Lovibond, other);
            let back = value_of(K::Color, color, other, Unit::Lovibond);
            prop_assert!((back - lovibond).abs() <= 1e-9 * lovibond);
        }
    }
}
