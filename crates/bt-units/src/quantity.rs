//! Physical quantities (ADR-0003 Decision 1): short aliases for the `uom` types M1 uses, stored as
//! `f64` in SI base units. Code outside this module uses the aliases and never spells out `uom`
//! generics, which keeps ADR-0003's option-1B fallback a swap of this module only.
//!
//! Temperatures are the one kind the boundary needs in PLAN-0002, so they have constructors and
//! read-outs in [`TemperatureUnit`]s here. An absolute temperature ([`Temperature`]) and a
//! temperature difference ([`TemperatureDelta`]) are different types (SPEC-0001 R-4).

use uom::si::{f64 as si, temperature_interval as interval, thermodynamic_temperature as absolute};

use crate::{TemperatureUnit, UnitsError};

/// A mass.
pub type Mass = si::Mass;
/// A volume.
pub type Volume = si::Volume;
/// An absolute temperature.
pub type Temperature = si::ThermodynamicTemperature;
/// A temperature difference (a rise or a drop), distinct from an absolute temperature.
pub type TemperatureDelta = si::TemperatureInterval;
/// A duration.
pub type Time = si::Time;
/// A pressure. M1 pressures are gauge pressures (SPEC-0001 R-5).
pub type Pressure = si::Pressure;
/// A volume per unit of time, such as a boil-off rate.
pub type VolumeRate = si::VolumeRate;

/// US customary units with **exact** factors, and the per-hour volume rates.
///
/// `uom` rounds its US customary factors to seven significant digits (its `volume::gallon` is
/// 3.785412 L), which fails SPEC-0001 R-6 and AC-1/AC-2 (exact, within 10⁻⁹). It also has no
/// L/h or gal/h. These units replace them; code outside this crate must not use `uom`'s US
/// customary units directly. Each factor's source is in [`exact_factors`].
pub mod exact {
    /// Volume units.
    pub mod volume {
        unit! {
            system: uom::si;
            quantity: uom::si::volume;

            @us_gallon: crate::quantity::exact_factors::US_GALLON_M3; "gal", "US gallon", "US gallons";
            @us_fluid_ounce: crate::quantity::exact_factors::US_GALLON_M3 / 128.0;
                "fl oz", "US fluid ounce", "US fluid ounces";
        }
    }

    /// Mass units.
    pub mod mass {
        unit! {
            system: uom::si;
            quantity: uom::si::mass;

            @avoirdupois_pound: crate::quantity::exact_factors::POUND_KG; "lb", "pound", "pounds";
            @avoirdupois_ounce: crate::quantity::exact_factors::POUND_KG / 16.0; "oz", "ounce", "ounces";
        }
    }

    /// Pressure units.
    pub mod pressure {
        unit! {
            system: uom::si;
            quantity: uom::si::pressure;

            @psi: crate::quantity::exact_factors::PSI_PA; "psi", "pound-force per square inch",
                "pounds-force per square inch";
        }
    }

    /// Volume-rate units.
    pub mod volume_rate {
        unit! {
            system: uom::si;
            quantity: uom::si::volume_rate;

            @liter_per_hour: 1.0E-3 / 3600.0; "L/h", "liter per hour", "liters per hour";
            @us_gallon_per_hour: crate::quantity::exact_factors::US_GALLON_M3 / 3600.0;
                "gal/h", "US gallon per hour", "US gallons per hour";
        }
    }
}

/// The exact factors behind [`exact`], in SI base units.
pub mod exact_factors {
    /// One US gallon in cubic metres: 231 in³ with the international inch (0.0254 m).
    ///
    /// # Source
    /// NIST Special Publication 811 (2008), Appendix B.8, "gallon [U.S.]"; the 1959 international
    /// yard and pound agreement (SPEC-0001 § Linear conversions).
    ///
    /// # Validity
    /// Exact by definition.
    pub const US_GALLON_M3: f64 = 3.785_411_784E-3;

    /// One avoirdupois pound in kilograms.
    ///
    /// # Source
    /// The 1959 international yard and pound agreement; NIST Special Publication 811 (2008),
    /// Appendix B.8, "pound (avoirdupois)".
    ///
    /// # Validity
    /// Exact by definition.
    pub const POUND_KG: f64 = 0.453_592_37;

    /// One pound-force per square inch in pascals: 0.45359237 kg × 9.80665 m/s² ÷ 0.0254² m².
    ///
    /// # Source
    /// Derived from the exact pound, standard gravity (9.80665 m/s², 3rd CGPM, 1901), and the
    /// international inch; NIST Special Publication 811 (2008), Appendix B.8 lists
    /// 6.894757 E+03 rounded.
    ///
    /// # Validity
    /// Exact by definition (to f64 precision).
    pub const PSI_PA: f64 = 0.453_592_37 * 9.806_65 / (0.0254 * 0.0254);
}

/// Absolute zero in degrees Celsius.
///
/// # Source
/// The definition of the Celsius scale: t/°C = T/K − 273.15 (BIPM, *The International System of
/// Units*, 9th edition, 2019, § 2.3.1).
///
/// # Validity
/// Exact by definition.
pub const ABSOLUTE_ZERO_CELSIUS: f64 = -273.15;

/// Absolute zero in degrees Fahrenheit.
///
/// # Source
/// −273.15 °C × 9/5 + 32, from the Fahrenheit definition t/°F = t/°C × 9/5 + 32 (NIST Special
/// Publication 811, 2008, Appendix B.9).
///
/// # Validity
/// Exact by definition.
pub const ABSOLUTE_ZERO_FAHRENHEIT: f64 = -459.67;

/// An absolute temperature from a value in `unit`.
///
/// # Source
/// `uom`'s kelvin-based conversion, which applies the Celsius and Fahrenheit definitions (NIST
/// Special Publication 811, 2008, Appendix B.9).
///
/// # Validity
/// Exact by definition, for any temperature at or above absolute zero.
///
/// # Errors
/// - [`UnitsError::NotFinite`] if `value` is NaN or infinite.
/// - [`UnitsError::OutOfRange`] if `value` is below absolute zero (SPEC-0001 § Supported units).
pub fn temperature(value: f64, unit: TemperatureUnit) -> Result<Temperature, UnitsError> {
    if !value.is_finite() {
        return Err(UnitsError::NotFinite { unit: unit.into() });
    }
    let absolute_zero = match unit {
        TemperatureUnit::Celsius => ABSOLUTE_ZERO_CELSIUS,
        TemperatureUnit::Fahrenheit => ABSOLUTE_ZERO_FAHRENHEIT,
    };
    if value < absolute_zero {
        return Err(UnitsError::OutOfRange {
            unit: unit.into(),
            min: Some(absolute_zero),
            max: None,
            actual: value,
        });
    }
    Ok(match unit {
        TemperatureUnit::Celsius => Temperature::new::<absolute::degree_celsius>(value),
        TemperatureUnit::Fahrenheit => Temperature::new::<absolute::degree_fahrenheit>(value),
    })
}

/// The value of an absolute temperature in `unit`.
///
/// # Source
/// As for [`temperature`].
///
/// # Validity
/// Exact by definition.
#[must_use]
pub fn temperature_value(temperature: Temperature, unit: TemperatureUnit) -> f64 {
    match unit {
        TemperatureUnit::Celsius => temperature.get::<absolute::degree_celsius>(),
        TemperatureUnit::Fahrenheit => temperature.get::<absolute::degree_fahrenheit>(),
    }
}

/// A temperature difference from a value in `unit`. Any finite value is accepted, including
/// negative ones (a drop).
///
/// # Source
/// Δ°F = Δ°C × 9/5 (NIST Special Publication 811, 2008, Appendix B.9); `uom` applies it without
/// the 32-degree offset of absolute temperatures.
///
/// # Validity
/// Exact by definition, for any finite value.
///
/// # Errors
/// [`UnitsError::NotFinite`] if `value` is NaN or infinite.
pub fn temperature_delta(
    value: f64,
    unit: TemperatureUnit,
) -> Result<TemperatureDelta, UnitsError> {
    if !value.is_finite() {
        return Err(UnitsError::NotFinite { unit: unit.into() });
    }
    Ok(match unit {
        TemperatureUnit::Celsius => TemperatureDelta::new::<interval::degree_celsius>(value),
        TemperatureUnit::Fahrenheit => TemperatureDelta::new::<interval::degree_fahrenheit>(value),
    })
}

/// The value of a temperature difference in `unit`.
///
/// # Source
/// As for [`temperature_delta`].
///
/// # Validity
/// Exact by definition.
#[must_use]
pub fn temperature_delta_value(delta: TemperatureDelta, unit: TemperatureUnit) -> f64 {
    match unit {
        TemperatureUnit::Celsius => delta.get::<interval::degree_celsius>(),
        TemperatureUnit::Fahrenheit => delta.get::<interval::degree_fahrenheit>(),
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;
    use proptest::prelude::*;

    use super::*;
    use crate::Unit;

    const C: TemperatureUnit = TemperatureUnit::Celsius;
    const F: TemperatureUnit = TemperatureUnit::Fahrenheit;

    #[test]
    fn fahrenheit_to_celsius_golden_values() {
        // SPEC-0001 AC-5: 152 °F is 66.666… °C; −40 °C is −40 °F.
        let mash = temperature(152.0, F).unwrap();
        assert_relative_eq!(temperature_value(mash, C), 200.0 / 3.0, max_relative = 1e-9);
        let cold = temperature(-40.0, C).unwrap();
        assert_relative_eq!(temperature_value(cold, F), -40.0, max_relative = 1e-9);
        let boiling = temperature(100.0, C).unwrap();
        assert_relative_eq!(temperature_value(boiling, F), 212.0, max_relative = 1e-9);
    }

    #[test]
    fn a_difference_converts_without_the_offset() {
        // SPEC-0001 AC-6: a 5 °C rise is a 9 °F rise, not 41 °F.
        let rise = temperature_delta(5.0, C).unwrap();
        assert_relative_eq!(temperature_delta_value(rise, F), 9.0, max_relative = 1e-9);
        let drop = temperature_delta(-9.0, F).unwrap();
        assert_relative_eq!(temperature_delta_value(drop, C), -5.0, max_relative = 1e-9);
    }

    #[test]
    fn absolute_zero_is_the_lower_limit() {
        assert!(temperature(ABSOLUTE_ZERO_CELSIUS, C).is_ok());
        assert!(temperature(ABSOLUTE_ZERO_FAHRENHEIT, F).is_ok());
        assert_eq!(
            temperature(-273.16, C),
            Err(UnitsError::OutOfRange {
                unit: Unit::Celsius,
                min: Some(-273.15),
                max: None,
                actual: -273.16,
            })
        );
        assert!(matches!(
            temperature(-459.68, F),
            Err(UnitsError::OutOfRange {
                unit: Unit::Fahrenheit,
                ..
            })
        ));
    }

    #[test]
    fn non_finite_values_are_rejected() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                temperature(value, C),
                Err(UnitsError::NotFinite {
                    unit: Unit::Celsius
                })
            );
            assert_eq!(
                temperature_delta(value, F),
                Err(UnitsError::NotFinite {
                    unit: Unit::Fahrenheit
                })
            );
        }
    }

    #[test]
    fn uom_rounds_its_us_gallon() {
        // Why `exact` exists: uom's own gallon is 3.785412 L, off by 5.7 × 10⁻⁸ relative.
        use uom::si::volume;
        let rounded = Volume::new::<volume::gallon>(1.0).get::<volume::liter>();
        assert!((rounded - 3.785_411_784).abs() > 1e-7);
    }

    #[test]
    fn the_other_aliases_convert_through_uom() {
        use uom::si::{mass, pressure, time, volume};
        // SPEC-0001 AC-1, AC-2, and AC-4, as a check that the aliases carry real, exact units.
        let batch = Volume::new::<exact::volume::us_gallon>(5.0);
        assert_relative_eq!(
            batch.get::<volume::liter>(),
            18.927_058_92,
            max_relative = 1e-9
        );
        let can = Volume::new::<exact::volume::us_fluid_ounce>(12.0);
        assert_relative_eq!(can.get::<volume::milliliter>(), 354.88, epsilon = 0.01);
        let grain = Mass::new::<exact::mass::avoirdupois_pound>(1.0);
        assert_relative_eq!(grain.get::<mass::gram>(), 453.592_37, max_relative = 1e-9);
        let hops = Mass::new::<exact::mass::avoirdupois_ounce>(1.0);
        assert_relative_eq!(
            hops.get::<mass::gram>(),
            28.349_523_125,
            max_relative = 1e-9
        );
        let keg = Pressure::new::<exact::pressure::psi>(30.0);
        assert_relative_eq!(keg.get::<pressure::kilopascal>(), 206.84, epsilon = 0.01);
        assert_relative_eq!(keg.get::<pressure::bar>(), 2.07, epsilon = 0.01);
        let boil = Time::new::<time::hour>(1.5);
        assert_relative_eq!(boil.get::<time::minute>(), 90.0, max_relative = 1e-9);
        let boil_off = VolumeRate::new::<exact::volume_rate::liter_per_hour>(4.0);
        assert_relative_eq!(
            (boil_off * boil).get::<volume::liter>(),
            6.0,
            max_relative = 1e-9
        );
        let us_boil_off = VolumeRate::new::<exact::volume_rate::us_gallon_per_hour>(1.0);
        assert_relative_eq!(
            us_boil_off.get::<exact::volume_rate::liter_per_hour>(),
            3.785_411_784,
            max_relative = 1e-9
        );
    }

    proptest! {
        #[test]
        fn absolute_temperatures_round_trip(celsius in ABSOLUTE_ZERO_CELSIUS..10_000.0_f64) {
            let there = temperature_value(temperature(celsius, C).unwrap(), F);
            let back = temperature_value(temperature(there, F).unwrap(), C);
            prop_assert!(approx::relative_eq!(back, celsius, epsilon = 1e-9, max_relative = 1e-9));
        }

        #[test]
        fn differences_round_trip(celsius in -1_000.0..1_000.0_f64) {
            let there = temperature_delta_value(temperature_delta(celsius, C).unwrap(), F);
            let back = temperature_delta_value(temperature_delta(there, F).unwrap(), C);
            prop_assert!(approx::relative_eq!(back, celsius, epsilon = 1e-9, max_relative = 1e-9));
        }
    }
}
