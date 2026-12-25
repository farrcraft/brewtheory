//! What a calculator is, and how one is evaluated (SPEC-0002 R-7 to R-19, R-32, R-36 to R-41).
//!
//! A [`Calculator`] is data plus pure functions. Each calculator feature defines its own, the crate root collects them in
//! a [`Registry`], and [`evaluate`] turns a form into everything the screen shows. This module is shared, so it knows no
//! feature, and it returns core types: the commands map them to DTOs.

mod definition;
mod evaluate;
mod field;
mod form;
mod ranges;
mod raw_quantity;
mod registry;
mod saved;
mod values;

pub use definition::{
    Calculator, Group, Input, Method, Model, Output, OutputScale, Subject, Validated, Variable,
};
pub use evaluate::{ChosenModel, EvaluateError, Evaluation, Outcome, OutputAnswer, evaluate};
pub use field::{FieldAnswer, FieldState};
pub use form::{Entry, Form, InputRequest, OutputRequest, Settings};
pub use ranges::OutputWarning;
pub use raw_quantity::RawQuantity;
pub use registry::Registry;
pub use saved::{SavedCalculator, SavedInputError, SavedInputs};
pub use values::{ComputeError, Values};
