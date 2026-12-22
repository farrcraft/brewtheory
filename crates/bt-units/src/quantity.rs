//! Physical quantities (ADR-0006): hand-written newtypes, stored as `f64` in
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

use crate::{Quantity, QuantityKind, TemperatureUnit, Unit, UnitsError};

/// Conversion factors: to SI base units (SPEC-0001 § Linear conversions), and between the color
/// and carbonation scales that convert by a fixed factor. SI prefixes (milli-, kilo-) and the
/// minute, hour, and day are applied inline: they are exact by the SI's own definitions (BIPM,
/// *The International System of Units*, 9th edition, 2019, Tables 7 and 8).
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

    /// EBC per SRM: 25 / 12.7 (≈ 1.9685). Both scales are absorbance at 430 nm: SRM is 10 × A₄₃₀
    /// in a ½-inch (12.7 mm) cell, so 12.7 × A₄₃₀ per cm, and EBC is 25 × A₄₃₀ per cm.
    ///
    /// # Source
    /// ASBC Methods of Analysis, Beer-10 "Color", Part A [SPEC-0001 S5]; Analytica-EBC method 9.6
    /// and MEBAK B-400.03.110 [SPEC-0001 S6]. The unrounded factor is the owner's choice
    /// (SPEC-0001 Q7); brewing references often round it to 1.97, 0.08 % higher.
    ///
    /// # Validity
    /// Exact by the two method definitions, for any color of 0 SRM or more.
    pub const EBC_PER_SRM: f64 = 25.0 / 12.7;

    /// Grams of CO₂ per litre in one volume of CO₂: the density of CO₂ at 0 °C and 101.325 kPa,
    /// the reference conditions of a "volume" [SPEC-0001 S8].
    ///
    /// # Source
    /// NIST Chemistry WebBook, SRD 69, carbon dioxide at 273.15 K and 1 atm: 1.9768 kg/m³, from the
    /// Span & Wagner equation of state [SPEC-0001 S9]. The real-gas value is the owner's choice
    /// (SPEC-0001 Q9); many guides use the ideal-gas 1.96, 0.9 % lower.
    ///
    /// # Validity
    /// A measured constant with an uncertainty of 0.03–0.05 %, for any carbonation of 0 vol or
    /// more. It converts by a fixed factor, so a round trip is exact to `f64` precision.
    pub const CO2_GRAMS_PER_LITER_PER_VOLUME: f64 = 1.9768;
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
