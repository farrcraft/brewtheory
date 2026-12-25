//! The calculators feature: listing and evaluating whatever is in the registry (SPEC-0002 R-1, R-7 to R-19). It knows no
//! calculator itself.

pub(crate) mod commands;
mod dto;
mod service;

pub use dto::{
    CalculatorDto, CalculatorGroupDto, EntryDto, EvaluationDto, FieldDto, FormDto, GraduationDto,
    InputDto, InputRequestDto, MarkerDto, ModelDto, ModelOptionDto, OutcomeDto, OutputDto,
    OutputRequestDto, PlaceDto, ResultDto, ScaleDto, UntestedDto, ValidatedDto, VariableDto,
};
pub use service::{evaluate_calculator, list_calculators};
