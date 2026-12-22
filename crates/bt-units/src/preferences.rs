//! Which unit each quantity kind is shown in (SPEC-0001 R-16, R-17, R-20): the brewer's unit system,
//! plus an override for any kind. Storing the preferences is the app crate's job (PLAN-0003 T7).

use std::collections::BTreeMap;

use crate::{QuantityKind, Unit, UnitsError};

/// The regions whose default is [`UnitSystem::Us`]: the ISO 3166-1 alpha-2 codes of the United States
/// and its territories (American Samoa, Guam, the Northern Mariana Islands, Puerto Rico, the Minor
/// Outlying Islands, and the US Virgin Islands).
const US_REGIONS: [&str; 7] = ["US", "AS", "GU", "MP", "PR", "UM", "VI"];

/// A default unit for every quantity kind (SPEC-0001 R-16, § Default units).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitSystem {
    /// Litres, kilograms, °C, bar, and EBC.
    Metric,
    /// US gallons, pounds, °F, psi, and SRM.
    Us,
}

impl UnitSystem {
    /// Every system, for table-driven tests and lookups.
    pub const ALL: [Self; 2] = [Self::Metric, Self::Us];

    /// The system's stable code. The stored preferences use it (PLAN-0003 § Persistence), so a code
    /// is never renamed.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Metric => "metric",
            Self::Us => "us",
        }
    }

    /// Looks up a system by its code.
    ///
    /// # Errors
    /// [`UnitsError::UnknownSystem`] if no system has this code.
    pub fn from_code(code: &str) -> Result<Self, UnitsError> {
        Self::ALL
            .into_iter()
            .find(|system| system.code() == code)
            .ok_or_else(|| UnitsError::UnknownSystem(code.to_owned()))
    }

    /// The system's unit for `kind`.
    #[must_use]
    pub const fn default_unit(self, kind: QuantityKind) -> Unit {
        match self {
            Self::Metric => kind.metric_default(),
            Self::Us => kind.us_default(),
        }
    }
}

/// The system to start with on first launch (SPEC-0001 R-20): US in the United States and its
/// territories, and Metric everywhere else or when the region is unknown. `region` is an ISO 3166-1
/// alpha-2 code in either case.
#[must_use]
pub fn default_system_for_region(region: Option<&str>) -> UnitSystem {
    let is_us = region.is_some_and(|region| {
        US_REGIONS
            .iter()
            .any(|us_region| us_region.eq_ignore_ascii_case(region))
    });
    if is_us {
        UnitSystem::Us
    } else {
        UnitSystem::Metric
    }
}

/// The brewer's unit preferences: a unit system, and overrides for single quantity kinds. Overrides
/// survive a change of system (SPEC-0001 R-17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitPreferences {
    system: UnitSystem,
    overrides: BTreeMap<QuantityKind, Unit>,
}

impl UnitPreferences {
    /// The defaults of `system`, with no overrides.
    #[must_use]
    pub const fn new(system: UnitSystem) -> Self {
        Self {
            system,
            overrides: BTreeMap::new(),
        }
    }

    /// The unit system.
    #[must_use]
    pub const fn system(&self) -> UnitSystem {
        self.system
    }

    /// The unit to show `kind` in: its override, or else the system's default.
    #[must_use]
    pub fn unit_for(&self, kind: QuantityKind) -> Unit {
        self.override_for(kind)
            .unwrap_or_else(|| self.system.default_unit(kind))
    }

    /// The override for `kind`, if there is one.
    #[must_use]
    pub fn override_for(&self, kind: QuantityKind) -> Option<Unit> {
        self.overrides.get(&kind).copied()
    }

    /// Every override, in the order of [`QuantityKind::ALL`].
    pub fn overrides(&self) -> impl Iterator<Item = (QuantityKind, Unit)> + '_ {
        self.overrides.iter().map(|(kind, unit)| (*kind, *unit))
    }

    /// Changes the system and keeps the overrides.
    pub const fn set_system(&mut self, system: UnitSystem) {
        self.system = system;
    }

    /// Shows `kind` in `unit` whatever the system. A unit that is the current system's default is
    /// still an override: the brewer chose it, so it survives a change of system.
    ///
    /// # Errors
    /// [`UnitsError::UnitNotAllowed`] if `unit` isn't one of the kind's units. The preferences are
    /// then unchanged.
    pub fn set_override(&mut self, kind: QuantityKind, unit: Unit) -> Result<(), UnitsError> {
        if !kind.allows(unit) {
            return Err(UnitsError::UnitNotAllowed { kind, unit });
        }
        self.overrides.insert(kind, unit);
        Ok(())
    }

    /// Returns `kind` to the system's default. Does nothing if it has no override.
    pub fn clear_override(&mut self, kind: QuantityKind) {
        self.overrides.remove(&kind);
    }

    /// Returns every kind to the system's default.
    pub fn reset_overrides(&mut self) {
        self.overrides.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Quantity;
    use crate::format::{NumberFormat, format};
    use crate::quantity::convert_exact;
    use QuantityKind as K;

    /// US, with gravity in °P and color in EBC (SPEC-0001 AC-22).
    fn us_with_overrides() -> UnitPreferences {
        let mut preferences = UnitPreferences::new(UnitSystem::Us);
        preferences.set_override(K::Gravity, Unit::Plato).unwrap();
        preferences.set_override(K::Color, Unit::Ebc).unwrap();
        preferences
    }

    #[test]
    fn each_kind_follows_the_system() {
        // SPEC-0001 AC-21: § Default units, as (kind, Metric, US).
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
        let mut preferences = UnitPreferences::new(UnitSystem::Us);
        for (kind, _, us) in expected {
            assert_eq!(preferences.unit_for(kind), us, "{kind:?}");
        }
        preferences.set_system(UnitSystem::Metric);
        for (kind, metric, _) in expected {
            assert_eq!(preferences.unit_for(kind), metric, "{kind:?}");
        }
    }

    #[test]
    fn overrides_survive_a_change_of_system_until_reset() {
        // SPEC-0001 AC-22.
        let mut preferences = us_with_overrides();
        for system in [UnitSystem::Metric, UnitSystem::Us] {
            preferences.set_system(system);
            assert_eq!(preferences.system(), system);
            assert_eq!(preferences.unit_for(K::Gravity), Unit::Plato);
            assert_eq!(preferences.unit_for(K::Color), Unit::Ebc);
        }
        assert_eq!(preferences.unit_for(K::VolumeLarge), Unit::UsGallon);
        let overrides: Vec<_> = preferences.overrides().collect();
        assert_eq!(
            overrides,
            [(K::Gravity, Unit::Plato), (K::Color, Unit::Ebc)]
        );

        preferences.reset_overrides();
        assert_eq!(preferences, UnitPreferences::new(UnitSystem::Us));
        assert_eq!(preferences.unit_for(K::Gravity), Unit::Sg);
        assert_eq!(preferences.unit_for(K::Color), Unit::Srm);
    }

    #[test]
    fn clearing_one_override_keeps_the_others() {
        let mut preferences = us_with_overrides();
        preferences.clear_override(K::Color);
        preferences.clear_override(K::Pressure);
        assert_eq!(preferences.override_for(K::Color), None);
        assert_eq!(preferences.unit_for(K::Color), Unit::Srm);
        assert_eq!(preferences.unit_for(K::Gravity), Unit::Plato);
    }

    #[test]
    fn an_override_equal_to_the_default_survives_a_change_of_system() {
        let mut preferences = UnitPreferences::new(UnitSystem::Us);
        preferences
            .set_override(K::VolumeLarge, Unit::UsGallon)
            .unwrap();
        preferences.set_system(UnitSystem::Metric);
        assert_eq!(preferences.unit_for(K::VolumeLarge), Unit::UsGallon);
        // The size classes are separate kinds (SPEC-0001 R-2).
        assert_eq!(preferences.unit_for(K::VolumeSmall), Unit::Milliliter);
    }

    #[test]
    fn an_override_must_be_a_unit_of_the_kind() {
        let mut preferences = us_with_overrides();
        assert_eq!(
            preferences.set_override(K::Gravity, Unit::Srm),
            Err(UnitsError::UnitNotAllowed {
                kind: K::Gravity,
                unit: Unit::Srm
            })
        );
        assert_eq!(preferences, us_with_overrides());
    }

    #[test]
    fn the_first_launch_system_follows_the_region() {
        // SPEC-0001 AC-25, R-20.
        for region in ["US", "PR", "AS", "GU", "MP", "UM", "VI", "us"] {
            assert_eq!(
                default_system_for_region(Some(region)),
                UnitSystem::Us,
                "{region}"
            );
        }
        for region in ["DE", "GB", "CA", "LR", "", "USA", "en-US"] {
            assert_eq!(
                default_system_for_region(Some(region)),
                UnitSystem::Metric,
                "{region}"
            );
        }
        assert_eq!(default_system_for_region(None), UnitSystem::Metric);
    }

    #[test]
    fn system_codes_round_trip_and_unknown_codes_are_rejected() {
        assert_eq!(UnitSystem::from_code("metric"), Ok(UnitSystem::Metric));
        assert_eq!(UnitSystem::from_code("us"), Ok(UnitSystem::Us));
        for system in UnitSystem::ALL {
            assert_eq!(UnitSystem::from_code(system.code()), Ok(system));
        }
        assert_eq!(
            UnitSystem::from_code("imperial"),
            Err(UnitsError::UnknownSystem("imperial".into()))
        );
    }

    #[test]
    fn switching_a_field_back_and_forth_does_not_drift() {
        // The core half of SPEC-0001 AC-23: a field that converts its own value at every switch.
        let show = |value, unit| format(value, unit, NumberFormat::default());
        let switch = |value, from, to| {
            let field = Quantity::new(K::VolumeLarge, value, from).unwrap();
            convert_exact(field, to).unwrap().unwrap()
        };
        let mut liters = 18.93;
        for _ in 0..1000 {
            let gallons = switch(liters, Unit::Liter, Unit::UsGallon);
            assert_eq!(show(gallons, Unit::UsGallon), "5.00 gal");
            liters = switch(gallons, Unit::UsGallon, Unit::Liter);
            assert_eq!(show(liters, Unit::Liter), "18.93 L");
        }
        approx::assert_relative_eq!(liters, 18.93, max_relative = 1e-9);
    }
}
