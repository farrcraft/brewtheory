//! The valid inputs a model computes with.

use bt_calc::{CalcError, Calculated, convert};
use bt_units::{Quantity, Unit, UnitsError};

/// The inputs a result depends on, all present and valid, by input id.
#[derive(Debug)]
pub struct Values(Vec<(&'static str, Quantity)>);

impl Values {
    pub(super) const fn new(values: Vec<(&'static str, Quantity)>) -> Self {
        Self(values)
    }

    /// The input `id`, as it was entered.
    ///
    /// # Errors
    /// [`ComputeError::NotAnInput`] if the result doesn't depend on `id`.
    pub fn get(&self, id: &'static str) -> Result<Quantity, ComputeError> {
        self.0
            .iter()
            .find(|(input, _)| *input == id)
            .map(|(_, quantity)| *quantity)
            .ok_or(ComputeError::NotAnInput(id))
    }

    /// The input `id` in `unit`, with any warnings of the conversion.
    ///
    /// # Errors
    /// As [`Self::get`], or [`ComputeError::Calc`] if it can't be converted.
    pub fn get_in(&self, id: &'static str, unit: Unit) -> Result<Calculated<f64>, ComputeError> {
        let quantity = self.get(id)?;
        Ok(convert(
            quantity.kind(),
            quantity.value(),
            quantity.unit(),
            unit,
        )?)
    }
}

/// Why a model has no result for valid inputs.
#[derive(Debug, Clone, PartialEq)]
pub enum ComputeError {
    /// The calculation failed, such as with a result that isn't physically possible.
    Calc(CalcError),
    /// The model asked for an input that its result doesn't list, which is a mistake in the definition.
    NotAnInput(&'static str),
}

impl From<CalcError> for ComputeError {
    fn from(error: CalcError) -> Self {
        Self::Calc(error)
    }
}

impl From<UnitsError> for ComputeError {
    fn from(error: UnitsError) -> Self {
        Self::Calc(error.into())
    }
}
