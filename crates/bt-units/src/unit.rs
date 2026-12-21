//! Unit codes: the stable identifiers that cross the app boundary as `{ value, unit }`
//! (ADR-0006). They follow BeerJSON 1.0 unit identifiers (SPEC-0001 § Data & interoperability).
//!
//! Every code was checked against the BeerJSON schema's `*UnitType` enums in
//! `json/measureable_units.json` (beerjson/beerjson at commit 55f9f6c18b, 2026-12-08) by
//! PLAN-0003 T1. All of SPEC-0001's codes are BeerJSON identifiers, except the volume rates:
//! BeerJSON has no rate type, so `l/hr` and `gal/hr` are composed from its volume and time codes,
//! the way BeerJSON writes `g/l` and `mg/l`.
//!
//! Codes are stable: the stored preferences use them (PLAN-0003 § Persistence), so a code is never
//! renamed.

use std::fmt;

use crate::UnitsError;

/// Every unit in SPEC-0001's unit table.
///
/// A unit says nothing about which quantity kind it measures: °C is both a temperature and a
/// temperature difference, and L is both a large and a small volume. The kind comes from the field
/// ([`crate::QuantityKind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Unit {
    /// Litre.
    Liter,
    /// Millilitre.
    Milliliter,
    /// US gallon.
    UsGallon,
    /// US fluid ounce.
    UsFluidOunce,
    /// Kilogram.
    Kilogram,
    /// Gram.
    Gram,
    /// Avoirdupois pound.
    Pound,
    /// Avoirdupois ounce.
    Ounce,
    /// Degrees Celsius.
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
    /// Minute.
    Minute,
    /// Hour.
    Hour,
    /// Day.
    Day,
    /// Litres per hour.
    LiterPerHour,
    /// US gallons per hour.
    UsGallonPerHour,
    /// Kilopascal (gauge in M1, SPEC-0001 R-5).
    Kilopascal,
    /// Bar (gauge in M1).
    Bar,
    /// Pounds-force per square inch (gauge in M1).
    Psi,
    /// Specific gravity (apparent, 20 °C/20 °C).
    Sg,
    /// Degrees Plato.
    Plato,
    /// Degrees Brix, as a dissolved-sugar scale (not a refractometer reading).
    Brix,
    /// Standard Reference Method color.
    Srm,
    /// European Brewery Convention color.
    Ebc,
    /// Degrees Lovibond.
    Lovibond,
    /// Volumes of CO₂.
    Volumes,
    /// Grams of CO₂ per litre.
    GramsPerLiter,
    /// Percent.
    Percent,
}

impl Unit {
    /// Every unit, for table-driven tests and lookups.
    pub const ALL: [Self; 27] = [
        Self::Liter,
        Self::Milliliter,
        Self::UsGallon,
        Self::UsFluidOunce,
        Self::Kilogram,
        Self::Gram,
        Self::Pound,
        Self::Ounce,
        Self::Celsius,
        Self::Fahrenheit,
        Self::Minute,
        Self::Hour,
        Self::Day,
        Self::LiterPerHour,
        Self::UsGallonPerHour,
        Self::Kilopascal,
        Self::Bar,
        Self::Psi,
        Self::Sg,
        Self::Plato,
        Self::Brix,
        Self::Srm,
        Self::Ebc,
        Self::Lovibond,
        Self::Volumes,
        Self::GramsPerLiter,
        Self::Percent,
    ];

    /// The unit's stable code (a BeerJSON 1.0 unit identifier, or composed from them).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Liter => "l",
            Self::Milliliter => "ml",
            Self::UsGallon => "gal",
            Self::UsFluidOunce => "floz",
            Self::Kilogram => "kg",
            Self::Gram => "g",
            Self::Pound => "lb",
            Self::Ounce => "oz",
            Self::Celsius => "C",
            Self::Fahrenheit => "F",
            Self::Minute => "min",
            Self::Hour => "hr",
            Self::Day => "day",
            Self::LiterPerHour => "l/hr",
            Self::UsGallonPerHour => "gal/hr",
            Self::Kilopascal => "kPa",
            Self::Bar => "bar",
            Self::Psi => "psi",
            Self::Sg => "sg",
            Self::Plato => "plato",
            Self::Brix => "brix",
            Self::Srm => "SRM",
            Self::Ebc => "EBC",
            Self::Lovibond => "Lovi",
            Self::Volumes => "vols",
            Self::GramsPerLiter => "g/l",
            Self::Percent => "%",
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

    /// The unit's label (SPEC-0001 R-3, R-14). [`crate::format::format`] shows SG values bare
    /// ("1.050", SPEC-0001 AC-18), but errors and pickers still name the unit. "fl oz" is always
    /// volume and "oz" always mass, and "gal" is always the US gallon (R-3).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Liter => "L",
            Self::Milliliter => "mL",
            Self::UsGallon => "gal",
            Self::UsFluidOunce => "fl oz",
            Self::Kilogram => "kg",
            Self::Gram => "g",
            Self::Pound => "lb",
            Self::Ounce => "oz",
            Self::Celsius => "°C",
            Self::Fahrenheit => "°F",
            Self::Minute => "min",
            Self::Hour => "h",
            Self::Day => "days",
            Self::LiterPerHour => "L/h",
            Self::UsGallonPerHour => "gal/h",
            Self::Kilopascal => "kPa",
            Self::Bar => "bar",
            Self::Psi => "psi",
            Self::Sg => "SG",
            Self::Plato => "°P",
            Self::Brix => "°Bx",
            Self::Srm => "SRM",
            Self::Ebc => "EBC",
            Self::Lovibond => "°L",
            Self::Volumes => "vol",
            Self::GramsPerLiter => "g/L",
            Self::Percent => "%",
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

/// The scales a gravity can be given in. Only SG and °P until PLAN-0003 T3 adds °Bx.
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
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn codes_round_trip() {
        for unit in Unit::ALL {
            assert_eq!(Unit::from_code(unit.code()), Ok(unit));
        }
    }

    #[test]
    fn codes_and_labels_are_unique() {
        let codes: HashSet<_> = Unit::ALL.iter().map(|u| u.code()).collect();
        let labels: HashSet<_> = Unit::ALL.iter().map(|u| u.label()).collect();
        assert_eq!(codes.len(), Unit::ALL.len());
        assert_eq!(labels.len(), Unit::ALL.len());
    }

    #[test]
    fn codes_are_beerjson_identifiers() {
        // The BeerJSON 1.0 `*UnitType` enums that SPEC-0001 uses (measureable_units.json, commit
        // 55f9f6c18b). The volume rates are composed and checked separately.
        let beerjson = [
            "ml", "l", "floz", "gal", "g", "kg", "lb", "oz", "C", "F", "kPa", "psi", "bar", "min",
            "hr", "day", "EBC", "Lovi", "SRM", "vols", "g/l", "sg", "plato", "brix", "%",
        ];
        for unit in Unit::ALL {
            match unit {
                Unit::LiterPerHour => assert_eq!(unit.code(), "l/hr"),
                Unit::UsGallonPerHour => assert_eq!(unit.code(), "gal/hr"),
                _ => assert!(beerjson.contains(&unit.code()), "{unit:?}"),
            }
        }
    }

    #[test]
    fn labels_keep_volume_and_mass_apart() {
        // SPEC-0001 R-3.
        assert_eq!(Unit::UsFluidOunce.label(), "fl oz");
        assert_eq!(Unit::Ounce.label(), "oz");
        assert_eq!(Unit::UsGallon.label(), "gal");
    }

    #[test]
    fn unknown_and_miscased_codes_are_rejected() {
        assert_eq!(
            Unit::from_code("c"),
            Err(UnitsError::UnknownUnit("c".into()))
        );
        assert_eq!(
            Unit::from_code("L"),
            Err(UnitsError::UnknownUnit("L".into()))
        );
        assert_eq!(
            Unit::from_code(""),
            Err(UnitsError::UnknownUnit(String::new()))
        );
    }
}
