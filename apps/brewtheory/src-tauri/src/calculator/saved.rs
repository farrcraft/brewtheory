//! What is kept of a calculator between runs of the app.

use std::collections::BTreeMap;

use bt_units::UnitsError;

use super::{Calculator, RawQuantity};

/// A calculator's saved inputs, by input id. `None` is a field the brewer emptied, which isn't the same as one that was
/// never touched: that one isn't here, and starts at its default.
pub type SavedInputs = BTreeMap<String, Option<RawQuantity>>;

/// What is kept of one calculator (SPEC-0002 R-33).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SavedCalculator {
    pub inputs: SavedInputs,
    /// The brewer's default models, as model ids by result id. A model that isn't offered any more may be among them.
    pub default_models: BTreeMap<String, String>,
}

/// Why saved inputs don't fit their calculator.
#[derive(Debug, Clone, PartialEq)]
pub enum SavedInputError {
    /// The calculator has no input with this id.
    UnknownInput(String),
    /// An input can't be in the unit it was saved in.
    Unit(UnitsError),
}

impl Calculator {
    /// Checks that a form can hold `inputs`. A value outside the limits can be held: its field shows the error
    /// (SPEC-0002 R-34).
    ///
    /// # Errors
    /// The first input that isn't the calculator's, or is in a unit of another kind.
    pub fn check_saved(&self, inputs: &SavedInputs) -> Result<(), SavedInputError> {
        for (id, saved) in inputs {
            let input = self.inputs.iter().find(|input| input.id == id);
            let kind = input
                .ok_or_else(|| SavedInputError::UnknownInput(id.clone()))?
                .kind;
            if let Some(RawQuantity { unit, .. }) = *saved
                && !kind.allows(unit)
            {
                return Err(SavedInputError::Unit(UnitsError::UnitNotAllowed {
                    kind,
                    unit,
                }));
            }
        }
        Ok(())
    }
}
