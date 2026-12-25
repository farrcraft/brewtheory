//! What the UI asks: a whole form.

use std::collections::BTreeMap;

use bt_units::{Unit, UnitsError};
use serde::Deserialize;
use specta::Type;

use crate::boundary::QuantityDto;
use crate::calculator::{Entry, Form, InputRequest, OutputRequest, RawQuantity};

/// A calculator's form. An input or result that isn't in it is as it starts: the input at its default or else empty, and
/// both in their preferred unit.
#[derive(Debug, Clone, PartialEq, Deserialize, Type)]
pub struct FormDto {
    /// The fields, by input id.
    pub inputs: BTreeMap<String, InputRequestDto>,
    /// The one-off choices, by result id.
    pub outputs: BTreeMap<String, OutputRequestDto>,
}

/// The state of an input field.
#[derive(Debug, Clone, PartialEq, Deserialize, Type)]
pub struct InputRequestDto {
    pub entry: EntryDto,
    /// The code of the unit to show the field in, or `null` for the preferred one.
    pub unit: Option<String>,
}

/// What is in a field.
#[derive(Debug, Clone, PartialEq, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum EntryDto {
    /// The text the brewer is editing, read in the field's unit.
    Typed(String),
    /// The quantity an earlier answer gave for the field. It is always converted from this original, so switching units
    /// doesn't change it.
    Held(QuantityDto),
}

/// The one-off choices for a result.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct OutputRequestDto {
    /// The code of the unit to show the result in, or `null` for the preferred one.
    pub unit: Option<String>,
    /// The id of the model to use, or `null` for the brewer's default, or else the recommended one.
    pub model: Option<String>,
}

impl FormDto {
    /// The form, with its unit codes looked up.
    ///
    /// # Errors
    /// [`UnitsError::UnknownUnit`] for a code the core doesn't know.
    pub fn to_core(&self) -> Result<Form, UnitsError> {
        let inputs = self.inputs.iter().map(|(id, input)| {
            let entry = match &input.entry {
                EntryDto::Typed(text) => Entry::Typed(text.clone()),
                EntryDto::Held(quantity) => Entry::Held(RawQuantity::new(
                    quantity.value,
                    Unit::from_code(&quantity.unit)?,
                )),
            };
            let unit = unit(input.unit.as_deref())?;
            Ok((id.clone(), InputRequest { entry, unit }))
        });
        let outputs = self.outputs.iter().map(|(id, output)| {
            let request = OutputRequest {
                unit: unit(output.unit.as_deref())?,
                model: output.model.clone(),
            };
            Ok((id.clone(), request))
        });
        Ok(Form {
            inputs: inputs.collect::<Result<_, UnitsError>>()?,
            outputs: outputs.collect::<Result<_, UnitsError>>()?,
        })
    }
}

fn unit(code: Option<&str>) -> Result<Option<Unit>, UnitsError> {
    code.map(Unit::from_code).transpose()
}
