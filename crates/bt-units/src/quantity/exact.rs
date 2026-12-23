//! Every conversion that needs no model: [`convert_exact`] dispatches on the kind and unit.

use super::{
    Mass, Pressure, Temperature, TemperatureDelta, Time, Volume, VolumeRate, factors, temperature,
    temperature_delta, temperature_delta_value, temperature_value,
};
use crate::{Quantity, QuantityKind, TemperatureUnit, Unit, UnitsError};

/// The value of `quantity` in `to`, another unit of its kind, when the conversion is exact:
/// every pair of volume, mass, temperature, temperature difference, time, volume rate, and
/// pressure units, SRM ↔ EBC, and vol ↔ g/L. Converting to the quantity's own unit returns its value
/// unchanged, for every kind.
///
/// `Ok(None)` means the pair needs an empirical model with a validated range, so `bt-calc`
/// converts it: SG, °P, and °Bx, and °L with SRM or EBC (PLAN-0003 § Crates).
///
/// # Source
/// The factors in [`factors`] and the temperature definitions of [`temperature`] and
/// [`temperature_delta`] (NIST Special Publication 811, 2008, Appendix B); color from the ASBC and
/// EBC method definitions ([`factors::EBC_PER_SRM`]); carbonation from NIST's density of CO₂
/// ([`factors::CO2_GRAMS_PER_LITER_PER_VOLUME`]).
///
/// # Validity
/// Exact by definition, apart from the 0.03–0.05 % uncertainty of the CO₂ density, for any value
/// within the kind's physical limits (which [`Quantity`] guarantees). A round trip returns the
/// value within 1 part in 10⁹ (SPEC-0001 R-7).
///
/// # Errors
/// [`UnitsError::UnitNotAllowed`] if `to` isn't one of the quantity's kind's units.
pub fn convert_exact(quantity: Quantity, to: Unit) -> Result<Option<f64>, UnitsError> {
    let kind = quantity.kind();
    if !kind.allows(to) {
        return Err(UnitsError::UnitNotAllowed { kind, unit: to });
    }
    if quantity.unit() == to {
        return Ok(Some(quantity.value()));
    }
    let Some(base) = to_base(kind, quantity.unit(), quantity.value())? else {
        return Ok(None);
    };
    from_base(kind, to, base)
}

/// The temperature scale of a temperature unit, if it is one.
const fn temperature_unit(unit: Unit) -> Option<TemperatureUnit> {
    match unit {
        Unit::Celsius => Some(TemperatureUnit::Celsius),
        Unit::Fahrenheit => Some(TemperatureUnit::Fahrenheit),
        _ => None,
    }
}

/// `value` in `unit` as the kind's base value: SI for physical quantities, SRM for color, volumes
/// for carbonation, and percent for percentages. `None` if `unit` converts only through a model.
fn to_base(kind: QuantityKind, unit: Unit, value: f64) -> Result<Option<f64>, UnitsError> {
    if let Some(scale) = temperature_unit(unit) {
        return Ok(Some(if kind == QuantityKind::Temperature {
            temperature(value, scale)?.kelvin()
        } else {
            temperature_delta(value, scale)?.si()
        }));
    }
    Ok(Some(match unit {
        Unit::Liter => Volume::from_liters(value).si(),
        Unit::Milliliter => Volume::from_milliliters(value).si(),
        Unit::UsGallon => Volume::from_us_gallons(value).si(),
        Unit::UsFluidOunce => Volume::from_us_fluid_ounces(value).si(),
        Unit::Kilogram => Mass::from_kilograms(value).si(),
        Unit::Gram => Mass::from_grams(value).si(),
        Unit::Pound => Mass::from_pounds(value).si(),
        Unit::Ounce => Mass::from_ounces(value).si(),
        Unit::Minute => Time::from_minutes(value).si(),
        Unit::Hour => Time::from_hours(value).si(),
        Unit::Day => Time::from_days(value).si(),
        Unit::LiterPerHour => VolumeRate::from_liters_per_hour(value).si(),
        Unit::UsGallonPerHour => VolumeRate::from_us_gallons_per_hour(value).si(),
        Unit::Kilopascal => Pressure::from_kilopascals(value).si(),
        Unit::Bar => Pressure::from_bar(value).si(),
        Unit::Psi => Pressure::from_psi(value).si(),
        Unit::Srm | Unit::Volumes | Unit::Percent => value,
        Unit::Ebc => value / factors::EBC_PER_SRM,
        Unit::GramsPerLiter => value / factors::CO2_GRAMS_PER_LITER_PER_VOLUME,
        Unit::Celsius | Unit::Fahrenheit | Unit::Sg | Unit::Plato | Unit::Brix | Unit::Lovibond => {
            return Ok(None);
        }
    }))
}

/// A base value from [`to_base`] in `unit`. `None` if `unit` converts only through a model.
fn from_base(kind: QuantityKind, unit: Unit, base: f64) -> Result<Option<f64>, UnitsError> {
    if let Some(scale) = temperature_unit(unit) {
        return Ok(Some(if kind == QuantityKind::Temperature {
            temperature_value(Temperature::from_kelvin(base), scale)
        } else {
            temperature_delta_value(TemperatureDelta::from_si(base), scale)
        }));
    }
    Ok(Some(match unit {
        Unit::Liter => Volume::from_si(base).liters(),
        Unit::Milliliter => Volume::from_si(base).milliliters(),
        Unit::UsGallon => Volume::from_si(base).us_gallons(),
        Unit::UsFluidOunce => Volume::from_si(base).us_fluid_ounces(),
        Unit::Kilogram => Mass::from_si(base).kilograms(),
        Unit::Gram => Mass::from_si(base).grams(),
        Unit::Pound => Mass::from_si(base).pounds(),
        Unit::Ounce => Mass::from_si(base).ounces(),
        Unit::Minute => Time::from_si(base).minutes(),
        Unit::Hour => Time::from_si(base).hours(),
        Unit::Day => Time::from_si(base).days(),
        Unit::LiterPerHour => VolumeRate::from_si(base).liters_per_hour(),
        Unit::UsGallonPerHour => VolumeRate::from_si(base).us_gallons_per_hour(),
        Unit::Kilopascal => Pressure::from_si(base).kilopascals(),
        Unit::Bar => Pressure::from_si(base).bar(),
        Unit::Psi => Pressure::from_si(base).psi(),
        Unit::Srm | Unit::Volumes | Unit::Percent => base,
        Unit::Ebc => base * factors::EBC_PER_SRM,
        Unit::GramsPerLiter => base * factors::CO2_GRAMS_PER_LITER_PER_VOLUME,
        Unit::Celsius | Unit::Fahrenheit | Unit::Sg | Unit::Plato | Unit::Brix | Unit::Lovibond => {
            return Ok(None);
        }
    }))
}

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;
    use proptest::prelude::*;

    use super::*;
    use crate::format::{NumberFormat, format};
    use QuantityKind as K;

    /// `value` of `kind` in `from`, converted exactly to `to`.
    fn convert(kind: QuantityKind, value: f64, from: Unit, to: Unit) -> f64 {
        let quantity = Quantity::new(kind, value, from).unwrap();
        convert_exact(quantity, to).unwrap().unwrap()
    }

    #[test]
    fn volumes_masses_and_pressures_golden_values() {
        // SPEC-0001 AC-1: 5 gal is 18.92705892 L, shown "18.93 L".
        let batch = convert(K::VolumeLarge, 5.0, Unit::UsGallon, Unit::Liter);
        assert_relative_eq!(batch, 18.927_058_92, max_relative = 1e-9);
        assert_eq!(
            format(batch, Unit::Liter, NumberFormat::default()),
            "18.93 L"
        );
        // AC-2: 1 lb is 453.59237 g, and 1 oz is 28.349523125 g. The pound is a large mass and the
        // gram a small one, so 1 lb converts to kilograms here.
        let grain = convert(K::MassLarge, 1.0, Unit::Pound, Unit::Kilogram);
        assert_relative_eq!(grain * 1_000.0, 453.592_37, max_relative = 1e-9);
        let hops = convert(K::MassSmall, 1.0, Unit::Ounce, Unit::Gram);
        assert_relative_eq!(hops, 28.349_523_125, max_relative = 1e-9);
        // AC-3: 12 fl oz is 354.88 mL, shown "355 mL".
        let bottle = convert(K::VolumeSmall, 12.0, Unit::UsFluidOunce, Unit::Milliliter);
        assert_relative_eq!(bottle, 354.88, epsilon = 0.01);
        assert_eq!(
            format(bottle, Unit::Milliliter, NumberFormat::default()),
            "355 mL"
        );
        // AC-4: 30 psi is 206.84 kPa and 2.07 bar.
        let keg = |to| convert(K::Pressure, 30.0, Unit::Psi, to);
        assert_relative_eq!(keg(Unit::Kilopascal), 206.84, epsilon = 0.01);
        assert_relative_eq!(keg(Unit::Bar), 2.07, epsilon = 0.01);
    }

    #[test]
    fn temperatures_golden_values() {
        // SPEC-0001 AC-5: 152 °F is 66.666… °C, and −40 °C is −40 °F.
        let mash = convert(K::Temperature, 152.0, Unit::Fahrenheit, Unit::Celsius);
        assert_relative_eq!(mash, 200.0 / 3.0, epsilon = 1e-9);
        let cold = convert(K::Temperature, -40.0, Unit::Celsius, Unit::Fahrenheit);
        assert_relative_eq!(cold, -40.0, epsilon = 1e-9);
        // AC-6: a difference of 5 °C is a difference of 9 °F, with no 32° offset.
        let rise = convert(
            K::TemperatureDifference,
            5.0,
            Unit::Celsius,
            Unit::Fahrenheit,
        );
        assert_relative_eq!(rise, 9.0, epsilon = 1e-9);
        // The same code in an absolute field does take the offset.
        let warm = convert(K::Temperature, 5.0, Unit::Celsius, Unit::Fahrenheit);
        assert_relative_eq!(warm, 41.0, epsilon = 1e-9);
    }

    #[test]
    fn color_and_carbonation_golden_values() {
        // SPEC-0001 AC-11: 10 SRM is 250 / 12.7 EBC, shown "20 EBC", and EBC → SRM is the inverse.
        let ebc = convert(K::Color, 10.0, Unit::Srm, Unit::Ebc);
        assert_relative_eq!(ebc, 19.685_039_37, max_relative = 1e-9);
        assert_relative_eq!(ebc, 250.0 / 12.7, max_relative = 1e-15);
        assert_eq!(format(ebc, Unit::Ebc, NumberFormat::default()), "20 EBC");
        let srm = convert(K::Color, 250.0 / 12.7, Unit::Ebc, Unit::Srm);
        assert_relative_eq!(srm, 10.0, max_relative = 1e-15);
        // AC-13: 2.5 vol of CO₂ is 4.942 g/L, shown "4.9 g/L".
        let co2 = convert(K::Carbonation, 2.5, Unit::Volumes, Unit::GramsPerLiter);
        assert_relative_eq!(co2, 4.942, max_relative = 1e-9);
        assert_eq!(
            format(co2, Unit::GramsPerLiter, NumberFormat::default()),
            "4.9 g/L"
        );
        let back = convert(K::Carbonation, 4.942, Unit::GramsPerLiter, Unit::Volumes);
        assert_relative_eq!(back, 2.5, max_relative = 1e-9);
    }

    #[test]
    fn model_conversions_are_left_to_bt_calc() {
        // Every pair of gravity scales, and °L with either color scale (PLAN-0003 § Crates).
        let model_pairs = [
            (K::Gravity, 1.050, Unit::Sg, Unit::Plato),
            (K::Gravity, 1.050, Unit::Sg, Unit::Brix),
            (K::Gravity, 12.0, Unit::Plato, Unit::Sg),
            (K::Gravity, 12.0, Unit::Plato, Unit::Brix),
            (K::Gravity, 12.0, Unit::Brix, Unit::Sg),
            (K::Gravity, 12.0, Unit::Brix, Unit::Plato),
            (K::Color, 10.0, Unit::Lovibond, Unit::Srm),
            (K::Color, 10.0, Unit::Lovibond, Unit::Ebc),
            (K::Color, 10.0, Unit::Srm, Unit::Lovibond),
            (K::Color, 10.0, Unit::Ebc, Unit::Lovibond),
        ];
        for (kind, value, from, to) in model_pairs {
            let quantity = Quantity::new(kind, value, from).unwrap();
            assert_eq!(convert_exact(quantity, to), Ok(None), "{from:?} → {to:?}");
        }
    }

    /// A value of `kind` that is within its limits in `unit`.
    fn sample(kind: QuantityKind, unit: Unit) -> f64 {
        match kind.limits(unit).unwrap() {
            crate::Limits {
                min: Some(min),
                max: Some(max),
            } => (min + max) / 2.0,
            limits => limits.min.unwrap_or(0.0) + 1.0,
        }
    }

    #[test]
    fn a_unit_converts_to_itself_unchanged() {
        // Including the scales that otherwise need a model.
        for kind in K::ALL {
            for &unit in kind.units() {
                let value = sample(kind, unit);
                assert_eq!(
                    convert_exact(Quantity::new(kind, value, unit).unwrap(), unit),
                    Ok(Some(value)),
                    "{kind:?} in {unit:?}"
                );
            }
        }
    }

    #[test]
    fn a_target_of_another_kind_is_rejected() {
        let batch = Quantity::new(K::VolumeLarge, 5.0, Unit::UsGallon).unwrap();
        assert_eq!(
            convert_exact(batch, Unit::Milliliter),
            Err(UnitsError::UnitNotAllowed {
                kind: K::VolumeLarge,
                unit: Unit::Milliliter,
            })
        );
        let mash = Quantity::new(K::Temperature, 66.0, Unit::Celsius).unwrap();
        assert!(convert_exact(mash, Unit::Kilogram).is_err());
    }

    /// Every ordered pair of different units that converts exactly, with its kind.
    fn exact_pairs() -> Vec<(QuantityKind, Unit, Unit)> {
        let mut pairs = Vec::new();
        for kind in K::ALL {
            for &from in kind.units() {
                for &to in kind.units() {
                    let quantity = Quantity::new(kind, sample(kind, from), from).unwrap();
                    if from != to && convert_exact(quantity, to).unwrap().is_some() {
                        pairs.push((kind, from, to));
                    }
                }
            }
        }
        pairs
    }

    #[test]
    fn every_linear_unit_pair_converts_exactly() {
        // Every ordered pair within each kind (34) except the 6 gravity and 4 °L model pairs.
        let pairs = exact_pairs();
        assert_eq!(pairs.len(), 34);
        assert!(!pairs.iter().any(|&(kind, ..)| kind == K::Gravity));
        assert!(
            !pairs
                .iter()
                .any(|&(_, from, to)| from == Unit::Lovibond || to == Unit::Lovibond)
        );
    }

    /// The largest magnitude the round-trip property samples where a kind has no upper limit.
    const SAMPLED_MAX: f64 = 1.0e6;

    proptest! {
        /// SPEC-0001 AC-7: every linear unit pair, there and back, across the physical range,
        /// within 1 part in 10⁹ (with an absolute floor of 10⁻⁹ for values near zero).
        #[test]
        fn every_linear_unit_pair_round_trips(pair in 0..34_usize, position in 0.0..=1.0_f64) {
            let pairs = exact_pairs();
            let (kind, from, to) = pairs[pair];
            let limits = kind.limits(from).unwrap();
            let low = limits.min.unwrap_or(-SAMPLED_MAX);
            let high = limits.max.unwrap_or(SAMPLED_MAX);
            let value = low + (high - low) * position;
            let there = convert(kind, value, from, to);
            let back = convert(kind, there, to, from);
            prop_assert!(
                approx::relative_eq!(back, value, epsilon = 1e-9, max_relative = 1e-9),
                "{kind:?}: {value} {from:?} → {there} {to:?} → {back}"
            );
        }
    }
}
