//! The linear quantity types, their constructors and read-outs per unit, and their arithmetic.

use std::ops::{Add, Div, Mul, Neg, Sub};

use super::factors;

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
    /// A temperature difference (a rise or a drop), distinct from an absolute
    /// [`Temperature`](super::Temperature).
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

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn linear_units_use_exact_factors() {
        // The types carry exact units. SPEC-0001's ACs are tested through `convert_exact` below.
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
