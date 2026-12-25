//! The DTOs that only the calculators commands use: what a calculator is, what the UI asks, the answer, and what is saved.

mod definition;
mod evaluation;
mod form;
pub(super) mod saved;

pub use definition::{CalculatorDto, CalculatorGroupDto, InputDto, ModelOptionDto, OutputDto};
pub use evaluation::{
    EvaluationDto, FieldDto, GraduationDto, MarkerDto, ModelDto, OutcomeDto, PlaceDto, ResultDto,
    ScaleDto, UntestedDto, ValidatedDto, VariableDto,
};
pub use form::{EntryDto, FormDto, InputRequestDto, OutputRequestDto};
pub use saved::SavedInputsDto;
