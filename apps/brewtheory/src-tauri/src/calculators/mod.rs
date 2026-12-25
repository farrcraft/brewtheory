//! The calculators feature: listing and evaluating whatever is in the registry, and keeping its inputs and default models on
//! the device (SPEC-0002 R-1, R-7 to R-19, R-33 to R-35). It knows no calculator itself.

pub(crate) mod commands;
mod document;
mod dto;
mod saved;
mod service;
mod store;

pub use dto::{
    CalculatorDto, CalculatorGroupDto, EntryDto, EvaluationDto, FieldDto, FormDto, GraduationDto,
    InputDto, InputRequestDto, MarkerDto, ModelDto, ModelOptionDto, OutcomeDto, OutputDto,
    OutputRequestDto, PlaceDto, ResultDto, SavedInputsDto, ScaleDto, UntestedDto, ValidatedDto,
    VariableDto,
};
pub use saved::{
    SAVE_FAILED, load_calculators, reset_default_model, save_calculator_inputs, set_default_model,
};
pub use service::{UNKNOWN_CALCULATOR, evaluate_calculator, list_calculators};
pub use store::CalculatorsStore;
