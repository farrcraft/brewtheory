//! Physical quantities (ADR-0003 Decision 1, option 1B): hand-written newtypes, stored as `f64` in
//! SI base units.
//!
//! PLAN-0002 T1 measured `uom` and the owner took ADR-0003's fallback (2026-12-16): `uom`'s type
//! errors didn't name the quantities involved, and its US customary factors are rounded. Here a
//! mix-up reads "expected `Mass`, found `Volume`", and every factor is exact and cited
//! ([`factors`]).
//!
//! - Each type has a constructor and a read-out per unit (`Volume::from_us_gallons`,
//!   `Volume::liters`). Constructors don't check physical limits; the input functions at the
//!   boundary do (SPEC-0001 R-10, R-11), as [`temperature`] does for temperatures.
//! - Same-kind arithmetic (`+`, `-`, negation, scaling by `f64`, and the `f64` ratio of two values
//!   of one kind) comes from the `linear_quantity!` macro. Cross-kind operators exist only where a
//!   calculation needs them: [`VolumeRate`] × [`Time`] = [`Volume`], and [`Volume`] ÷ [`Time`] =
//!   [`VolumeRate`].
//! - An absolute [`Temperature`] and a [`TemperatureDelta`] are different types (SPEC-0001 R-4):
//!   two temperatures subtract to a delta, a delta adds to a temperature, and two temperatures
//!   never add.

use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::{TemperatureUnit, UnitsError};

/// Exact conversion factors to SI base units (SPEC-0001 § Linear conversions). SI prefixes
/// (milli-, kilo-) and the minute, hour, and day are applied inline: they are exact by the SI's
/// own definitions (BIPM, *The International System of Units*, 9th edition, 2019, Tables 7 and 8).
pub mod factors {
    /// One litre in cubic metres.
    ///
    /// # Source
    /// BIPM, *The International System of Units*, 9th edition (2019), Table 8: 1 L = 1 dm³.
    ///
    /// # Validity
    /// Exact by definition.
    pub const LITER_M3: f64 = 1.0e-3;

    /// One US gallon in cubic metres: 231 in³ with the international inch (0.0254 m).
    ///
    /// # Source
    /// NIST Special Publication 811 (2008), Appendix B.8, "gallon [U.S.]"; the 1959 international
    /// yard and pound agreement (SPEC-0001 § Linear conversions).
    ///
    /// # Validity
    /// Exact by definition.
    pub const US_GALLON_M3: f64 = 3.785_411_784e-3;

    /// One US fluid ounce in cubic metres: 1/128 US gallon.
    ///
    /// # Source
    /// NIST Special Publication 811 (2008), Appendix B.8, "ounce [U.S. fluid]".
    ///
    /// # Validity
    /// Exact by definition.
    pub const US_FLUID_OUNCE_M3: f64 = US_GALLON_M3 / 128.0;

    /// One avoirdupois pound in kilograms.
    ///
    /// # Source
    /// The 1959 international yard and pound agreement; NIST Special Publication 811 (2008),
    /// Appendix B.8, "pound (avoirdupois)".
    ///
    /// # Validity
    /// Exact by definition.
    pub const POUND_KG: f64 = 0.453_592_37;

    /// One avoirdupois ounce in kilograms: 1/16 pound.
    ///
    /// # Source
    /// NIST Special Publication 811 (2008), Appendix B.8, "ounce (avoirdupois)".
    ///
    /// # Validity
    /// Exact by definition.
    pub const OUNCE_KG: f64 = POUND_KG / 16.0;

    /// One bar in pascals.
    ///
    /// # Source
    /// NIST Special Publication 811 (2008), Appendix B.8, "bar": 1 bar = 100 kPa.
    ///
    /// # Validity
    /// Exact by definition.
    pub const BAR_PA: f64 = 1.0e5;

    /// One pound-force per square inch in pascals: 0.45359237 kg × 9.80665 m/s² ÷ (0.0254 m)².
    ///
    /// # Source
    /// Derived from the exact pound, standard gravity (9.80665 m/s², 3rd CGPM, 1901), and the
    /// international inch. NIST Special Publication 811 (2008), Appendix B.8 lists 6.894757 E+03,
    /// rounded.
    ///
    /// # Validity
    /// Exact by definition (to `f64` precision).
    pub const PSI_PA: f64 = POUND_KG * 9.806_65 / (0.0254 * 0.0254);
}

/// Defines a linear quantity: a newtype over `f64` in an SI base unit, with same-kind arithmetic.
/// Every operator is written for the named type, so a mismatch names both types.
macro_rules! linear_quantity {
    ($(#[$meta:meta])* $name:ident, $base:literal) => {
        $(#[$meta])*
        #[doc = ""]
        #[doc = concat!("Stored in ", $base, ".")]
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
        pub struct $name(f64);

        impl $name {
            #[doc = concat!("A value in ", $base, ", the SI base unit.")]
            #[must_use]
            pub const fn from_si(value: f64) -> Self {
                Self(value)
            }

            #[doc = concat!("The value in ", $base, ", the SI base unit.")]
            #[must_use]
            pub const fn si(self) -> f64 {
                self.0
            }
        }

        impl Add for $name {
            type Output = Self;
            fn add(self, other: Self) -> Self {
                Self(self.0 + other.0)
            }
        }

        impl Sub for $name {
            type Output = Self;
            fn sub(self, other: Self) -> Self {
                Self(self.0 - other.0)
            }
        }

        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self(-self.0)
            }
        }

        impl Mul<f64> for $name {
            type Output = Self;
            fn mul(self, factor: f64) -> Self {
                Self(self.0 * factor)
            }
        }

        impl Mul<$name> for f64 {
            type Output = $name;
            fn mul(self, quantity: $name) -> $name {
                $name(self * quantity.0)
            }
        }

        impl Div<f64> for $name {
            type Output = Self;
            fn div(self, divisor: f64) -> Self {
                Self(self.0 / divisor)
            }
        }

        /// The ratio of two values of the same kind.
        impl Div for $name {
            type Output = f64;
            fn div(self, other: Self) -> f64 {
                self.0 / other.0
            }
        }
    };
}

linear_quantity!(
    /// A mass.
    Mass,
    "kilograms"
);
linear_quantity!(
    /// A volume.
    Volume,
    "cubic metres"
);
linear_quantity!(
    /// A temperature difference (a rise or a drop), distinct from an absolute [`Temperature`].
    TemperatureDelta,
    "kelvins"
);
linear_quantity!(
    /// A duration.
    Time,
    "seconds"
);
linear_quantity!(
    /// A pressure. M1 pressures are gauge pressures (SPEC-0001 R-5).
    Pressure,
    "pascals"
);
linear_quantity!(
    /// A volume per unit of time, such as a boil-off rate.
    VolumeRate,
    "cubic metres per second"
);

impl Mass {
    /// A mass in kilograms.
    #[must_use]
    pub const fn from_kilograms(value: f64) -> Self {
        Self(value)
    }
    /// A mass in grams.
    #[must_use]
    pub fn from_grams(value: f64) -> Self {
        Self(value / 1_000.0)
    }
    /// A mass in avoirdupois pounds.
    #[must_use]
    pub fn from_pounds(value: f64) -> Self {
        Self(value * factors::POUND_KG)
    }
    /// A mass in avoirdupois ounces.
    #[must_use]
    pub fn from_ounces(value: f64) -> Self {
        Self(value * factors::OUNCE_KG)
    }
    /// The mass in kilograms.
    #[must_use]
    pub const fn kilograms(self) -> f64 {
        self.0
    }
    /// The mass in grams.
    #[must_use]
    pub fn grams(self) -> f64 {
        self.0 * 1_000.0
    }
    /// The mass in avoirdupois pounds.
    #[must_use]
    pub fn pounds(self) -> f64 {
        self.0 / factors::POUND_KG
    }
    /// The mass in avoirdupois ounces.
    #[must_use]
    pub fn ounces(self) -> f64 {
        self.0 / factors::OUNCE_KG
    }
}

impl Volume {
    /// A volume in litres.
    #[must_use]
    pub fn from_liters(value: f64) -> Self {
        Self(value * factors::LITER_M3)
    }
    /// A volume in millilitres.
    #[must_use]
    pub fn from_milliliters(value: f64) -> Self {
        Self(value * factors::LITER_M3 / 1_000.0)
    }
    /// A volume in US gallons.
    #[must_use]
    pub fn from_us_gallons(value: f64) -> Self {
        Self(value * factors::US_GALLON_M3)
    }
    /// A volume in US fluid ounces.
    #[must_use]
    pub fn from_us_fluid_ounces(value: f64) -> Self {
        Self(value * factors::US_FLUID_OUNCE_M3)
    }
    /// The volume in litres.
    #[must_use]
    pub fn liters(self) -> f64 {
        self.0 / factors::LITER_M3
    }
    /// The volume in millilitres.
    #[must_use]
    pub fn milliliters(self) -> f64 {
        self.0 / factors::LITER_M3 * 1_000.0
    }
    /// The volume in US gallons.
    #[must_use]
    pub fn us_gallons(self) -> f64 {
        self.0 / factors::US_GALLON_M3
    }
    /// The volume in US fluid ounces.
    #[must_use]
    pub fn us_fluid_ounces(self) -> f64 {
        self.0 / factors::US_FLUID_OUNCE_M3
    }
}

impl Time {
    /// A duration in seconds.
    #[must_use]
    pub const fn from_seconds(value: f64) -> Self {
        Self(value)
    }
    /// A duration in minutes.
    #[must_use]
    pub fn from_minutes(value: f64) -> Self {
        Self(value * 60.0)
    }
    /// A duration in hours.
    #[must_use]
    pub fn from_hours(value: f64) -> Self {
        Self(value * 3_600.0)
    }
    /// A duration in days.
    #[must_use]
    pub fn from_days(value: f64) -> Self {
        Self(value * 86_400.0)
    }
    /// The duration in seconds.
    #[must_use]
    pub const fn seconds(self) -> f64 {
        self.0
    }
    /// The duration in minutes.
    #[must_use]
    pub fn minutes(self) -> f64 {
        self.0 / 60.0
    }
    /// The duration in hours.
    #[must_use]
    pub fn hours(self) -> f64 {
        self.0 / 3_600.0
    }
    /// The duration in days.
    #[must_use]
    pub fn days(self) -> f64 {
        self.0 / 86_400.0
    }
}

impl Pressure {
    /// A pressure in kilopascals.
    #[must_use]
    pub fn from_kilopascals(value: f64) -> Self {
        Self(value * 1_000.0)
    }
    /// A pressure in bar.
    #[must_use]
    pub fn from_bar(value: f64) -> Self {
        Self(value * factors::BAR_PA)
    }
    /// A pressure in pounds-force per square inch.
    #[must_use]
    pub fn from_psi(value: f64) -> Self {
        Self(value * factors::PSI_PA)
    }
    /// The pressure in kilopascals.
    #[must_use]
    pub fn kilopascals(self) -> f64 {
        self.0 / 1_000.0
    }
    /// The pressure in bar.
    #[must_use]
    pub fn bar(self) -> f64 {
        self.0 / factors::BAR_PA
    }
    /// The pressure in pounds-force per square inch.
    #[must_use]
    pub fn psi(self) -> f64 {
        self.0 / factors::PSI_PA
    }
}

impl VolumeRate {
    /// A rate in litres per hour.
    #[must_use]
    pub fn from_liters_per_hour(value: f64) -> Self {
        Self(value * factors::LITER_M3 / 3_600.0)
    }
    /// A rate in US gallons per hour.
    #[must_use]
    pub fn from_us_gallons_per_hour(value: f64) -> Self {
        Self(value * factors::US_GALLON_M3 / 3_600.0)
    }
    /// The rate in litres per hour.
    #[must_use]
    pub fn liters_per_hour(self) -> f64 {
        self.0 * 3_600.0 / factors::LITER_M3
    }
    /// The rate in US gallons per hour.
    #[must_use]
    pub fn us_gallons_per_hour(self) -> f64 {
        self.0 * 3_600.0 / factors::US_GALLON_M3
    }
}

/// A rate over a duration is a volume (e.g. boil-off over the boil).
impl Mul<Time> for VolumeRate {
    type Output = Volume;
    fn mul(self, time: Time) -> Volume {
        Volume(self.0 * time.0)
    }
}

/// A volume over a duration is a rate.
impl Div<Time> for Volume {
    type Output = VolumeRate;
    fn div(self, time: Time) -> VolumeRate {
        VolumeRate(self.0 / time.0)
    }
}

/// An absolute temperature, distinct from a [`TemperatureDelta`].
///
/// Stored in kelvins.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Temperature(f64);

impl Temperature {
    /// A temperature in kelvins.
    #[must_use]
    pub const fn from_kelvin(value: f64) -> Self {
        Self(value)
    }
    /// The temperature in kelvins.
    #[must_use]
    pub const fn kelvin(self) -> f64 {
        self.0
    }
}

/// Two temperatures differ by a delta.
impl Sub for Temperature {
    type Output = TemperatureDelta;
    fn sub(self, other: Self) -> TemperatureDelta {
        TemperatureDelta(self.0 - other.0)
    }
}

/// A temperature raised by a delta.
impl Add<TemperatureDelta> for Temperature {
    type Output = Self;
    fn add(self, delta: TemperatureDelta) -> Self {
        Self(self.0 + delta.0)
    }
}

/// A temperature lowered by a delta.
impl Sub<TemperatureDelta> for Temperature {
    type Output = Self;
    fn sub(self, delta: TemperatureDelta) -> Self {
        Self(self.0 - delta.0)
    }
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
/// T/K = t/°C + 273.15, and t/°F = t/°C × 9/5 + 32 (NIST Special Publication 811, 2008,
/// Appendix B.9).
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
    Ok(Temperature(match unit {
        TemperatureUnit::Celsius => value - ABSOLUTE_ZERO_CELSIUS,
        TemperatureUnit::Fahrenheit => (value - ABSOLUTE_ZERO_FAHRENHEIT) * 5.0 / 9.0,
    }))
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
        TemperatureUnit::Celsius => temperature.0 + ABSOLUTE_ZERO_CELSIUS,
        TemperatureUnit::Fahrenheit => temperature.0 * 9.0 / 5.0 + ABSOLUTE_ZERO_FAHRENHEIT,
    }
}

/// A temperature difference from a value in `unit`. Any finite value is accepted, including
/// negative ones (a drop).
///
/// # Source
/// Δ°F = Δ°C × 9/5 = ΔK × 9/5 (NIST Special Publication 811, 2008, Appendix B.9), without the
/// offset of absolute temperatures.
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
    Ok(TemperatureDelta(match unit {
        TemperatureUnit::Celsius => value,
        TemperatureUnit::Fahrenheit => value * 5.0 / 9.0,
    }))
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
        TemperatureUnit::Celsius => delta.0,
        TemperatureUnit::Fahrenheit => delta.0 * 9.0 / 5.0,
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
        assert_relative_eq!(boiling.kelvin(), 373.15, max_relative = 1e-12);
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
    fn temperatures_and_deltas_combine_correctly() {
        let strike = temperature(72.0, C).unwrap();
        let mash = temperature(66.0, C).unwrap();
        let drop = strike - mash;
        assert_relative_eq!(temperature_delta_value(drop, C), 6.0, max_relative = 1e-9);
        assert_relative_eq!(temperature_value(mash + drop, C), 72.0, max_relative = 1e-9);
        assert_relative_eq!(
            temperature_value(strike - drop, C),
            66.0,
            max_relative = 1e-9
        );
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
    fn linear_units_use_exact_factors() {
        // SPEC-0001 AC-1 to AC-4, as a check that the types carry exact units. The ACs themselves
        // belong to SPEC-0001's plan.
        assert_relative_eq!(
            Volume::from_us_gallons(5.0).liters(),
            18.927_058_92,
            max_relative = 1e-9
        );
        assert_relative_eq!(
            Volume::from_us_fluid_ounces(12.0).milliliters(),
            354.88,
            epsilon = 0.01
        );
        assert_relative_eq!(
            Mass::from_pounds(1.0).grams(),
            453.592_37,
            max_relative = 1e-9
        );
        assert_relative_eq!(
            Mass::from_ounces(1.0).grams(),
            28.349_523_125,
            max_relative = 1e-9
        );
        let keg = Pressure::from_psi(30.0);
        assert_relative_eq!(keg.kilopascals(), 206.84, epsilon = 0.01);
        assert_relative_eq!(keg.bar(), 2.07, epsilon = 0.01);
        assert_relative_eq!(Time::from_hours(1.5).minutes(), 90.0, max_relative = 1e-12);
        assert_relative_eq!(Time::from_days(1.0).hours(), 24.0, max_relative = 1e-12);
        assert_relative_eq!(
            VolumeRate::from_us_gallons_per_hour(1.0).liters_per_hour(),
            3.785_411_784,
            max_relative = 1e-9
        );
    }

    #[test]
    fn same_kind_arithmetic() {
        let a = Volume::from_liters(20.0);
        let b = Volume::from_liters(5.0);
        assert_relative_eq!((a + b).liters(), 25.0, max_relative = 1e-12);
        assert_relative_eq!((a - b).liters(), 15.0, max_relative = 1e-12);
        assert_relative_eq!((-b).liters(), -5.0, max_relative = 1e-12);
        assert_relative_eq!((a * 0.5).liters(), 10.0, max_relative = 1e-12);
        assert_relative_eq!((2.0 * b).liters(), 10.0, max_relative = 1e-12);
        assert_relative_eq!((a / 4.0).liters(), 5.0, max_relative = 1e-12);
        assert_relative_eq!(a / b, 4.0, max_relative = 1e-12);
        assert!(b < a);
    }

    #[test]
    fn rate_times_time_is_a_volume() {
        let boil_off = VolumeRate::from_liters_per_hour(4.0);
        let boil = Time::from_minutes(90.0);
        let lost: Volume = boil_off * boil;
        assert_relative_eq!(lost.liters(), 6.0, max_relative = 1e-9);
        let rate: VolumeRate = lost / boil;
        assert_relative_eq!(rate.liters_per_hour(), 4.0, max_relative = 1e-9);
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

        #[test]
        fn linear_units_round_trip(value in 0.0..1.0e6_f64) {
            // SPEC-0001 R-7: there and back within 1 part in 10⁹.
            let close = |a: f64, b: f64| approx::relative_eq!(a, b, epsilon = 1e-12, max_relative = 1e-9);
            prop_assert!(close(Volume::from_us_gallons(Volume::from_liters(value).us_gallons()).liters(), value));
            prop_assert!(close(Volume::from_us_fluid_ounces(Volume::from_milliliters(value).us_fluid_ounces()).milliliters(), value));
            prop_assert!(close(Mass::from_pounds(Mass::from_kilograms(value).pounds()).kilograms(), value));
            prop_assert!(close(Mass::from_ounces(Mass::from_grams(value).ounces()).grams(), value));
            prop_assert!(close(Pressure::from_psi(Pressure::from_kilopascals(value).psi()).kilopascals(), value));
            prop_assert!(close(Pressure::from_bar(Pressure::from_psi(value).bar()).psi(), value));
            prop_assert!(close(Time::from_hours(Time::from_minutes(value).hours()).minutes(), value));
            prop_assert!(close(
                VolumeRate::from_us_gallons_per_hour(VolumeRate::from_liters_per_hour(value).us_gallons_per_hour())
                    .liters_per_hour(),
                value
            ));
        }
    }
}
