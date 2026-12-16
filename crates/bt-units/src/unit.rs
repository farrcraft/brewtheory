//! Unit codes: the stable identifiers that cross the app boundary as `{ value, unit }`
//! (ADR-0003 Decision 1). They follow BeerJSON 1.0 unit identifiers (SPEC-0001 § Data & interoperability).

use std::fmt;

use crate::UnitsError;

/// Every unit this crate knows. PLAN-0002 covers only the hello calculator's units; SPEC-0001's plan
/// adds the rest of its unit table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Unit {
    /// Specific gravity (apparent, 20 °C/20 °C).
    Sg,
    /// Degrees Plato.
    Plato,
    /// Degrees Celsius.
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
}

impl Unit {
    /// Every unit, for table-driven tests and lookups.
    pub const ALL: [Self; 4] = [Self::Sg, Self::Plato, Self::Celsius, Self::Fahrenheit];

    /// The unit's stable code (a BeerJSON 1.0 unit identifier).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Sg => "sg",
            Self::Plato => "plato",
            Self::Celsius => "C",
            Self::Fahrenheit => "F",
        }
    }

    /// Looks up a unit by its code.
    ///
    /// # Errors
    /// [`UnitsError::UnknownUnit`] if no unit has this code. Codes are case-sensitive.
    pub fn from_code(code: &str) -> Result<Self, UnitsError> {
        Self::ALL
            .into_iter()
            .find(|unit| unit.code() == code)
            .ok_or_else(|| UnitsError::UnknownUnit(code.to_owned()))
    }

    /// The unit's label (SPEC-0001 R-14). [`crate::format::format`] shows SG values bare ("1.050",
    /// SPEC-0001 AC-18), but errors and pickers still name the unit.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sg => "SG",
            Self::Plato => "°P",
            Self::Celsius => "°C",
            Self::Fahrenheit => "°F",
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// The units a temperature (absolute or difference) can be given in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemperatureUnit {
    /// Degrees Celsius.
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
}

impl From<TemperatureUnit> for Unit {
    fn from(unit: TemperatureUnit) -> Self {
        match unit {
            TemperatureUnit::Celsius => Self::Celsius,
            TemperatureUnit::Fahrenheit => Self::Fahrenheit,
        }
    }
}

/// The scales a gravity can be given in. Only SG and °P in PLAN-0002.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GravityUnit {
    /// Specific gravity.
    Sg,
    /// Degrees Plato.
    Plato,
}

impl From<GravityUnit> for Unit {
    fn from(unit: GravityUnit) -> Self {
        match unit {
            GravityUnit::Sg => Self::Sg,
            GravityUnit::Plato => Self::Plato,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for unit in Unit::ALL {
            assert_eq!(Unit::from_code(unit.code()), Ok(unit));
        }
    }

    #[test]
    fn codes_are_beerjson_identifiers() {
        let codes: Vec<_> = Unit::ALL.iter().map(|u| u.code()).collect();
        assert_eq!(codes, ["sg", "plato", "C", "F"]);
    }

    #[test]
    fn unknown_and_miscased_codes_are_rejected() {
        assert_eq!(
            Unit::from_code("c"),
            Err(UnitsError::UnknownUnit("c".into()))
        );
        assert_eq!(
            Unit::from_code(""),
            Err(UnitsError::UnknownUnit(String::new()))
        );
    }
}
