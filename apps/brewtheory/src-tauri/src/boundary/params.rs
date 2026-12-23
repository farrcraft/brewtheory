//! The parameters of warnings and errors.

use std::collections::BTreeMap;

use serde::Serialize;
use specta::Type;

/// One parameter of a warning or error: a number or a string (such as a unit code).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(untagged)]
pub enum ParamDto {
    /// A number, in the unit that a sibling `unit` parameter names.
    Number(f64),
    /// A string, such as a unit code.
    Text(String),
}

/// The parameters of a warning or error, by name. Which names a code has is part of that code's contract.
pub type ParamsDto = BTreeMap<String, ParamDto>;

/// Builds a [`ParamsDto`] from name–value pairs.
pub fn params<const N: usize>(entries: [(&str, ParamDto); N]) -> ParamsDto {
    entries
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

impl From<f64> for ParamDto {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<&str> for ParamDto {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for ParamDto {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_serialize_as_plain_json_values() {
        let json = serde_json::to_string(&params([("unit", "sg".into()), ("actual", 1.4.into())]))
            .expect("serializes");
        assert_eq!(json, r#"{"actual":1.4,"unit":"sg"}"#);
    }
}
