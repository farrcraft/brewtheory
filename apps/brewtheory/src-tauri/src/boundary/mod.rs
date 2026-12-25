//! The shapes every feature shares when it crosses the Rust–UI boundary (ADR-0003 Decisions 1, 3, and 5; ADR-0008). They
//! are owned by the app crate and mapped from the core types, so the core stays free of serialization and binding
//! concerns. A DTO that only one feature uses lives in that feature.

mod error;
mod params;
mod quantity;
mod unit;
mod validity;
mod warning;

pub use error::ErrorDto;
pub use params::{ParamDto, ParamsDto, params};
pub use quantity::QuantityDto;
pub use unit::UnitDto;
pub use validity::ValidityDto;
pub use warning::WarningDto;
