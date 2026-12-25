//! The DTOs that only the units commands use.

use bt_calc::ConversionInfo;
use bt_units::NumberFormat;
use serde::Serialize;
use specta::Type;

use crate::boundary::{QuantityDto, ValidityDto, WarningDto};

/// The value read from an input field's text.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ParsedQuantityDto {
    /// The value, unrounded, in the field's unit.
    pub value: QuantityDto,
    /// The value as the core formats it for display (SPEC-0001 R-13, R-14), e.g. `"18.93 L"`.
    pub display: String,
}

/// A converted value.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ConvertedQuantityDto {
    /// The converted value, unrounded.
    pub value: QuantityDto,
    /// The value as the core formats it for display (SPEC-0001 R-13, R-14), e.g. `"12.4 °P"`.
    pub display: String,
    /// Why the value needs care, if it does. Empty otherwise.
    pub warnings: Vec<WarningDto>,
    /// The id of the model the conversion used, as in [`ConversionInfoDto::model`], or `null` for an exact one.
    pub model: Option<String>,
}

/// What a conversion rests on, for the formula detail (SPEC-0001 R-9).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct ConversionInfoDto {
    /// The model's stable id, such as `gravity.buhl_2023_eq41`.
    pub model: String,
    /// The source citation. Bibliographic text isn't localized.
    pub source: String,
    /// Codes of the notes to show, in order. The UI renders their text.
    pub notes: Vec<String>,
    /// The range the conversion is validated over.
    pub validity: ValidityDto,
}

impl ConversionInfoDto {
    /// The core's metadata, with its range formatted by `number_format`.
    #[must_use]
    pub fn from_core(info: &ConversionInfo, number_format: NumberFormat) -> Self {
        Self {
            model: info.model.to_owned(),
            source: info.source.to_owned(),
            notes: info.notes.iter().map(|&note| note.to_owned()).collect(),
            validity: ValidityDto::new(info.validity, info.validity_unit, number_format),
        }
    }
}
