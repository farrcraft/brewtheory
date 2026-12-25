//! The inputs that are kept between runs of the app.

use std::collections::BTreeMap;

use bt_units::{Unit, UnitsError};

use crate::boundary::QuantityDto;
use crate::calculator::{RawQuantity, SavedInputs};

/// A calculator's saved inputs, by input id: the quantity as entered, or `null` for a field without one. An input that
/// isn't there was never touched.
pub type SavedInputsDto = BTreeMap<String, Option<QuantityDto>>;

/// The saved inputs for the UI.
pub fn from_core(inputs: &SavedInputs) -> SavedInputsDto {
    let quantity = |saved: RawQuantity| QuantityDto::new(saved.value, saved.unit);
    inputs
        .iter()
        .map(|(id, saved)| (id.clone(), saved.map(quantity)))
        .collect()
}

/// The inputs to save, with their unit codes looked up.
///
/// # Errors
/// [`UnitsError::UnknownUnit`] for a code the core doesn't know.
pub fn to_core(inputs: &SavedInputsDto) -> Result<SavedInputs, UnitsError> {
    let quantity = |saved: &QuantityDto| {
        Unit::from_code(&saved.unit).map(|unit| RawQuantity::new(saved.value, unit))
    };
    inputs
        .iter()
        .map(|(id, saved)| Ok((id.clone(), saved.as_ref().map(quantity).transpose()?)))
        .collect()
}
