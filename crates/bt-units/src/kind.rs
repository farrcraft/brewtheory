//! Quantity kinds: what a field measures, which units it can be shown in, its default units, and
//! its physical limits (SPEC-0001 R-1, R-2, R-11, § Supported units, § Default units).
//!
//! This one table is what the unit pickers, the preferences (PLAN-0003 T5), and input validation
//! all read, so a unit can't be offered for a kind that rejects it.

use std::fmt;

use crate::quantity::{ABSOLUTE_ZERO_CELSIUS, ABSOLUTE_ZERO_FAHRENHEIT};
use crate::{Gravity, Unit, UnitsError};

/// The lowest accepted color in degrees Lovibond.
///
/// # Source
/// SPEC-0001 § Color: SRM = 1.3546 × °L − 0.76 gives a negative SRM below about 0.56 °L, so inputs
/// below 0.6 °L are rejected (SPEC-0001 § Supported units).
///
/// # Validity
/// A product limit, not a formula: inputs below it are rejected (SPEC-0001 R-11).
pub const MIN_LOVIBOND: f64 = 0.6;

/// The highest accepted percentage.
///
/// # Source
/// SPEC-0001 § Supported units: percentages are 0–100 unless a calculator's spec says otherwise.
///
/// # Validity
/// A product limit, not a formula: inputs above it are rejected (SPEC-0001 R-11).
pub const MAX_PERCENT: f64 = 100.0;

/// What a value measures. Volume and mass have a *size class* (SPEC-0001 R-2): batch and grain
/// amounts are large, and sample, hop, and sugar amounts are small. An absolute temperature and a
/// temperature difference are different kinds (R-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum QuantityKind {
    /// Batch, kettle, and fermenter volumes.
    VolumeLarge,
    /// Bottle and sample volumes.
    VolumeSmall,
    /// Grain and extract masses.
    MassLarge,
    /// Hop and priming-sugar masses.
    MassSmall,
    /// An absolute temperature.
    Temperature,
    /// A temperature rise or drop.
    TemperatureDifference,
    /// A duration.
    Time,
    /// A volume per unit of time, such as a boil-off rate.
    VolumeRate,
    /// A gauge pressure (SPEC-0001 R-5).
    Pressure,
    /// A wort, must, or beer gravity.
    Gravity,
    /// A beer, wort, or malt color.
    Color,
    /// Dissolved CO₂.
    Carbonation,
    /// A percentage, such as ABV or attenuation.
    Percentage,
}

/// A kind's accepted input range in one unit. A missing bound means no limit on that side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// The lowest accepted value, if any.
    pub min: Option<f64>,
    /// The highest accepted value, if any.
    pub max: Option<f64>,
}

impl Limits {
    /// No limit on either side.
    const NONE: Self = Self {
        min: None,
        max: None,
    };
    /// Zero or more.
    const NON_NEGATIVE: Self = Self::at_least(0.0);

    const fn at_least(min: f64) -> Self {
        Self {
            min: Some(min),
            max: None,
        }
    }

    const fn between(min: f64, max: f64) -> Self {
        Self {
            min: Some(min),
            max: Some(max),
        }
    }

    /// Whether `value` is within the limits (bounds included). NaN never is.
    #[must_use]
    pub fn contains(self, value: f64) -> bool {
        !value.is_nan()
            && self.min.is_none_or(|min| value >= min)
            && self.max.is_none_or(|max| value <= max)
    }
}

impl QuantityKind {
    /// Every kind, for table-driven tests and lookups.
    pub const ALL: [Self; 13] = [
        Self::VolumeLarge,
        Self::VolumeSmall,
        Self::MassLarge,
        Self::MassSmall,
        Self::Temperature,
        Self::TemperatureDifference,
        Self::Time,
        Self::VolumeRate,
        Self::Pressure,
        Self::Gravity,
        Self::Color,
        Self::Carbonation,
        Self::Percentage,
    ];

    /// The kind's stable code. The stored preferences use it (PLAN-0003 § Persistence), so a code
    /// is never renamed.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::VolumeLarge => "volume_large",
            Self::VolumeSmall => "volume_small",
            Self::MassLarge => "mass_large",
            Self::MassSmall => "mass_small",
            Self::Temperature => "temperature",
            Self::TemperatureDifference => "temperature_difference",
            Self::Time => "time",
            Self::VolumeRate => "volume_rate",
            Self::Pressure => "pressure",
            Self::Gravity => "gravity",
            Self::Color => "color",
            Self::Carbonation => "carbonation",
            Self::Percentage => "percentage",
        }
    }

    /// Looks up a kind by its code.
    ///
    /// # Errors
    /// [`UnitsError::UnknownKind`] if no kind has this code.
    pub fn from_code(code: &str) -> Result<Self, UnitsError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
            .ok_or_else(|| UnitsError::UnknownKind(code.to_owned()))
    }

    /// The units this kind can be entered and shown in, in picker order (SPEC-0001 § Supported
    /// units).
    #[must_use]
    pub const fn units(self) -> &'static [Unit] {
        match self {
            Self::VolumeLarge => &[Unit::Liter, Unit::UsGallon],
            Self::VolumeSmall => &[Unit::Milliliter, Unit::Liter, Unit::UsFluidOunce],
            Self::MassLarge => &[Unit::Kilogram, Unit::Pound],
            Self::MassSmall => &[Unit::Gram, Unit::Ounce],
            Self::Temperature | Self::TemperatureDifference => &[Unit::Celsius, Unit::Fahrenheit],
            Self::Time => &[Unit::Minute, Unit::Hour, Unit::Day],
            Self::VolumeRate => &[Unit::LiterPerHour, Unit::UsGallonPerHour],
            Self::Pressure => &[Unit::Kilopascal, Unit::Bar, Unit::Psi],
            Self::Gravity => &[Unit::Sg, Unit::Plato, Unit::Brix],
            Self::Color => &[Unit::Srm, Unit::Ebc, Unit::Lovibond],
            Self::Carbonation => &[Unit::Volumes, Unit::GramsPerLiter],
            Self::Percentage => &[Unit::Percent],
        }
    }

    /// Whether `unit` is one of this kind's units.
    #[must_use]
    pub fn allows(self, unit: Unit) -> bool {
        self.units().contains(&unit)
    }

    /// The kind's unit in the Metric system (SPEC-0001 § Default units).
    #[must_use]
    pub const fn metric_default(self) -> Unit {
        match self {
            Self::VolumeLarge => Unit::Liter,
            Self::VolumeSmall => Unit::Milliliter,
            Self::MassLarge => Unit::Kilogram,
            Self::MassSmall => Unit::Gram,
            Self::Temperature | Self::TemperatureDifference => Unit::Celsius,
            Self::VolumeRate => Unit::LiterPerHour,
            Self::Pressure => Unit::Bar,
            Self::Color => Unit::Ebc,
            Self::Time | Self::Gravity | Self::Carbonation | Self::Percentage => {
                self.shared_default()
            }
        }
    }

    /// The kind's unit in the US system (SPEC-0001 § Default units).
    #[must_use]
    pub const fn us_default(self) -> Unit {
        match self {
            Self::VolumeLarge => Unit::UsGallon,
            Self::VolumeSmall => Unit::UsFluidOunce,
            Self::MassLarge => Unit::Pound,
            Self::MassSmall => Unit::Ounce,
            Self::Temperature | Self::TemperatureDifference => Unit::Fahrenheit,
            Self::VolumeRate => Unit::UsGallonPerHour,
            Self::Pressure => Unit::Psi,
            Self::Color => Unit::Srm,
            Self::Time | Self::Gravity | Self::Carbonation | Self::Percentage => {
                self.shared_default()
            }
        }
    }

    /// The default of a kind that doesn't follow the unit system. SPEC-0001 § Default units
    /// names SG and volumes of CO₂ for both systems, and says time and percentage are "the same in
    /// both" without naming the time unit: minutes are used (PLAN-0003 T1, for owner review).
    const fn shared_default(self) -> Unit {
        match self {
            Self::Gravity => Unit::Sg,
            Self::Carbonation => Unit::Volumes,
            Self::Percentage => Unit::Percent,
            _ => Unit::Minute,
        }
    }

    /// The kind's physical limits in `unit` (SPEC-0001 § Supported units, R-11).
    ///
    /// # Errors
    /// [`UnitsError::UnitNotAllowed`] if `unit` isn't one of this kind's units.
    pub fn limits(self, unit: Unit) -> Result<Limits, UnitsError> {
        if !self.allows(unit) {
            return Err(UnitsError::UnitNotAllowed { kind: self, unit });
        }
        Ok(match (self, unit) {
            (Self::Temperature, Unit::Fahrenheit) => Limits::at_least(ABSOLUTE_ZERO_FAHRENHEIT),
            (Self::Temperature, _) => Limits::at_least(ABSOLUTE_ZERO_CELSIUS),
            (Self::TemperatureDifference, _) => Limits::NONE,
            (Self::Gravity, Unit::Sg) => Limits::between(Gravity::MIN_SG, Gravity::MAX_SG),
            // °Bx equals °P for density-based values (SPEC-0001 § Gravity).
            (Self::Gravity, _) => Limits::between(Gravity::MIN_PLATO, Gravity::MAX_PLATO),
            (Self::Color, Unit::Lovibond) => Limits::at_least(MIN_LOVIBOND),
            (Self::Percentage, _) => Limits::between(0.0, MAX_PERCENT),
            _ => Limits::NON_NEGATIVE,
        })
    }
}

impl fmt::Display for QuantityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A value of a quantity kind in one of its units, checked against the kind's physical limits
/// ("parse, don't validate", ADR-0006). This is the shape of a field's value before it is
/// converted: the value stays in the unit it was given in (SPEC-0001 R-8).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quantity {
    kind: QuantityKind,
    value: f64,
    unit: Unit,
}

impl Quantity {
    /// A `value` of `kind` in `unit`.
    ///
    /// # Errors
    /// - [`UnitsError::UnitNotAllowed`] if `unit` isn't one of the kind's units.
    /// - [`UnitsError::NotFinite`] if `value` is NaN or infinite (SPEC-0001 R-10).
    /// - [`UnitsError::OutOfRange`] if `value` is outside the kind's physical limits, which it
    ///   states in `unit` (SPEC-0001 R-11).
    pub fn new(kind: QuantityKind, value: f64, unit: Unit) -> Result<Self, UnitsError> {
        let limits = kind.limits(unit)?;
        if !value.is_finite() {
            return Err(UnitsError::NotFinite { unit });
        }
        if !limits.contains(value) {
            return Err(UnitsError::OutOfRange {
                unit,
                min: limits.min,
                max: limits.max,
                actual: value,
            });
        }
        Ok(Self { kind, value, unit })
    }

    /// What the value measures.
    #[must_use]
    pub const fn kind(self) -> QuantityKind {
        self.kind
    }

    /// The value, in [`Self::unit`].
    #[must_use]
    pub const fn value(self) -> f64 {
        self.value
    }

    /// The unit the value was given in.
    #[must_use]
    pub const fn unit(self) -> Unit {
        self.unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use QuantityKind as K;

    #[test]
    fn codes_round_trip_and_unknown_codes_are_rejected() {
        for kind in K::ALL {
            assert_eq!(K::from_code(kind.code()), Ok(kind));
        }
        assert_eq!(
            K::from_code("volume"),
            Err(UnitsError::UnknownKind("volume".into()))
        );
    }

    #[test]
    fn each_kind_has_the_spec_units() {
        // SPEC-0001 § Supported units.
        use Unit as U;
        let expected: [(K, &[Unit]); 13] = [
            (K::VolumeLarge, &[U::Liter, U::UsGallon]),
            (K::VolumeSmall, &[U::Milliliter, U::Liter, U::UsFluidOunce]),
            (K::MassLarge, &[U::Kilogram, U::Pound]),
            (K::MassSmall, &[U::Gram, U::Ounce]),
            (K::Temperature, &[U::Celsius, U::Fahrenheit]),
            (K::TemperatureDifference, &[U::Celsius, U::Fahrenheit]),
            (K::Time, &[U::Minute, U::Hour, U::Day]),
            (K::VolumeRate, &[U::LiterPerHour, U::UsGallonPerHour]),
            (K::Pressure, &[U::Kilopascal, U::Bar, U::Psi]),
            (K::Gravity, &[U::Sg, U::Plato, U::Brix]),
            (K::Color, &[U::Srm, U::Ebc, U::Lovibond]),
            (K::Carbonation, &[U::Volumes, U::GramsPerLiter]),
            (K::Percentage, &[U::Percent]),
        ];
        for (kind, units) in expected {
            assert_eq!(kind.units(), units, "{kind:?}");
        }
    }

    #[test]
    fn every_unit_belongs_to_some_kind() {
        for unit in Unit::ALL {
            assert!(K::ALL.iter().any(|k| k.allows(unit)), "{unit:?}");
        }
    }

    #[test]
    fn each_kind_has_the_spec_defaults() {
        // SPEC-0001 § Default units, as (kind, Metric, US).
        use Unit as U;
        let expected = [
            (K::VolumeLarge, U::Liter, U::UsGallon),
            (K::VolumeSmall, U::Milliliter, U::UsFluidOunce),
            (K::MassLarge, U::Kilogram, U::Pound),
            (K::MassSmall, U::Gram, U::Ounce),
            (K::Temperature, U::Celsius, U::Fahrenheit),
            (K::TemperatureDifference, U::Celsius, U::Fahrenheit),
            (K::Time, U::Minute, U::Minute),
            (K::VolumeRate, U::LiterPerHour, U::UsGallonPerHour),
            (K::Pressure, U::Bar, U::Psi),
            (K::Gravity, U::Sg, U::Sg),
            (K::Color, U::Ebc, U::Srm),
            (K::Carbonation, U::Volumes, U::Volumes),
            (K::Percentage, U::Percent, U::Percent),
        ];
        assert_eq!(expected.len(), K::ALL.len());
        for (kind, metric, us) in expected {
            assert_eq!(kind.metric_default(), metric, "{kind:?}");
            assert_eq!(kind.us_default(), us, "{kind:?}");
            assert!(kind.allows(metric) && kind.allows(us), "{kind:?}");
        }
    }

    #[test]
    fn each_kind_has_the_spec_limits() {
        // SPEC-0001 § Supported units, "Physical limits (input)".
        let at_least = |min| Limits::at_least(min);
        let expected = [
            (K::VolumeLarge, Unit::UsGallon, at_least(0.0)),
            (K::VolumeSmall, Unit::Milliliter, at_least(0.0)),
            (K::MassSmall, Unit::Ounce, at_least(0.0)),
            (K::Temperature, Unit::Celsius, at_least(-273.15)),
            (K::Temperature, Unit::Fahrenheit, at_least(-459.67)),
            (K::TemperatureDifference, Unit::Fahrenheit, Limits::NONE),
            (K::Time, Unit::Day, at_least(0.0)),
            (K::VolumeRate, Unit::LiterPerHour, at_least(0.0)),
            (K::Pressure, Unit::Psi, at_least(0.0)),
            (K::Gravity, Unit::Sg, Limits::between(0.950, 1.300)),
            (
                K::Gravity,
                Unit::Brix,
                Limits::between(Gravity::MIN_PLATO, Gravity::MAX_PLATO),
            ),
            (K::Color, Unit::Srm, at_least(0.0)),
            (K::Color, Unit::Ebc, at_least(0.0)),
            (K::Color, Unit::Lovibond, at_least(0.6)),
            (K::Carbonation, Unit::GramsPerLiter, at_least(0.0)),
            (K::Percentage, Unit::Percent, Limits::between(0.0, 100.0)),
        ];
        for (kind, unit, limits) in expected {
            assert_eq!(kind.limits(unit), Ok(limits), "{kind:?} in {unit:?}");
        }
    }

    #[test]
    fn a_unit_of_another_kind_is_rejected() {
        let error = UnitsError::UnitNotAllowed {
            kind: K::MassSmall,
            unit: Unit::UsFluidOunce,
        };
        assert_eq!(K::MassSmall.limits(Unit::UsFluidOunce), Err(error.clone()));
        assert_eq!(
            Quantity::new(K::MassSmall, 1.0, Unit::UsFluidOunce),
            Err(error)
        );
        assert_eq!(
            Quantity::new(K::VolumeLarge, 5.0, Unit::Milliliter),
            Err(UnitsError::UnitNotAllowed {
                kind: K::VolumeLarge,
                unit: Unit::Milliliter
            })
        );
    }

    #[test]
    fn valid_values_keep_their_kind_value_and_unit() {
        let batch = Quantity::new(K::VolumeLarge, 5.0, Unit::UsGallon).unwrap();
        assert_eq!(batch.kind(), K::VolumeLarge);
        assert_eq!(batch.unit(), Unit::UsGallon);
        approx::assert_relative_eq!(batch.value(), 5.0);
        // Bounds are included, and a temperature difference may be negative.
        assert!(Quantity::new(K::VolumeLarge, 0.0, Unit::Liter).is_ok());
        assert!(Quantity::new(K::Temperature, -459.67, Unit::Fahrenheit).is_ok());
        assert!(Quantity::new(K::TemperatureDifference, -40.0, Unit::Celsius).is_ok());
        assert!(Quantity::new(K::Color, 0.6, Unit::Lovibond).is_ok());
        assert!(Quantity::new(K::Gravity, 1.300, Unit::Sg).is_ok());
    }

    #[test]
    fn non_finite_values_are_rejected() {
        // SPEC-0001 R-10, the core half of AC-14 ("NaN", "Infinity").
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Quantity::new(K::TemperatureDifference, value, Unit::Celsius),
                Err(UnitsError::NotFinite {
                    unit: Unit::Celsius
                })
            );
        }
    }

    #[test]
    fn values_outside_the_limits_state_the_limit_in_their_unit() {
        // SPEC-0001 R-11, the core half of AC-15: −1 L, −300 °C, 1.350 SG, 0.3 °L, and the °F limit.
        let cases = [
            (K::VolumeLarge, -1.0, Unit::Liter, Some(0.0), None),
            (K::Temperature, -300.0, Unit::Celsius, Some(-273.15), None),
            (
                K::Temperature,
                -460.0,
                Unit::Fahrenheit,
                Some(-459.67),
                None,
            ),
            (K::Gravity, 1.350, Unit::Sg, Some(0.950), Some(1.300)),
            (K::Color, 0.3, Unit::Lovibond, Some(0.6), None),
            (K::Percentage, 100.5, Unit::Percent, Some(0.0), Some(100.0)),
        ];
        for (kind, actual, unit, min, max) in cases {
            let error = Quantity::new(kind, actual, unit).unwrap_err();
            assert_eq!(
                error,
                UnitsError::OutOfRange {
                    unit,
                    min,
                    max,
                    actual
                },
                "{kind:?}"
            );
            assert_eq!(error.code(), "units.out_of_range");
        }
    }
}
