//! Absolute temperatures, and reading temperatures and differences in and out of unit codes.

use std::ops::{Add, Sub};

use super::TemperatureDelta;
use crate::{TemperatureUnit, UnitsError};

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
        TemperatureDelta::from_si(self.0 - other.0)
    }
}

/// A temperature raised by a delta.
impl Add<TemperatureDelta> for Temperature {
    type Output = Self;
    fn add(self, delta: TemperatureDelta) -> Self {
        Self(self.0 + delta.si())
    }
}

/// A temperature lowered by a delta.
impl Sub<TemperatureDelta> for Temperature {
    type Output = Self;
    fn sub(self, delta: TemperatureDelta) -> Self {
        Self(self.0 - delta.si())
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
    Ok(TemperatureDelta::from_si(match unit {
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
        TemperatureUnit::Celsius => delta.si(),
        TemperatureUnit::Fahrenheit => delta.si() * 9.0 / 5.0,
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
