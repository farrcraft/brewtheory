//! The stored form of the preferences: a small versioned JSON document. It names systems, kinds, and units by the core's
//! stable codes, never by Rust names, so renaming a type can't break a stored file.

use std::collections::BTreeMap;
use std::error::Error;

use bt_units::{QuantityKind, Unit, UnitPreferences, UnitSystem};
use serde::{Deserialize, Serialize};

/// The version this build reads and writes.
const VERSION: u32 = 1;

/// The version alone. It is read first, because another version may have any other shape.
#[derive(Deserialize)]
struct Header {
    version: u32,
}

/// Version 1 of the document.
#[derive(Serialize, Deserialize)]
struct Document {
    version: u32,
    system: String,
    overrides: BTreeMap<String, String>,
}

/// The document for `preferences`, as JSON.
///
/// # Errors
/// Fails if the JSON can't be written, which these types never cause.
pub fn encode(preferences: &UnitPreferences) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec_pretty(&Document {
        version: VERSION,
        system: preferences.system().code().to_owned(),
        overrides: preferences
            .overrides()
            .map(|(kind, unit)| (kind.code().to_owned(), unit.code().to_owned()))
            .collect(),
    })
}

/// Reads a document back.
///
/// # Errors
/// Fails if `json` isn't a version 1 document, or if any code in it is unknown or doesn't fit its kind. One bad entry
/// rejects the whole document (SPEC-0001 R-21).
pub fn decode(json: &[u8]) -> Result<UnitPreferences, Box<dyn Error>> {
    let Header { version } = serde_json::from_slice(json)?;
    if version != VERSION {
        return Err(format!("unknown version {version}").into());
    }
    let document: Document = serde_json::from_slice(json)?;
    let mut preferences = UnitPreferences::new(UnitSystem::from_code(&document.system)?);
    for (kind, unit) in &document.overrides {
        preferences.set_override(QuantityKind::from_code(kind)?, Unit::from_code(unit)?)?;
    }
    Ok(preferences)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_uses_the_stable_codes() {
        let mut preferences = UnitPreferences::new(UnitSystem::Us);
        preferences
            .set_override(QuantityKind::Gravity, Unit::Plato)
            .expect("allowed");
        let json = encode(&preferences).expect("encodes");
        let value: serde_json::Value = serde_json::from_slice(&json).expect("is JSON");
        assert_eq!(
            value,
            serde_json::json!({ "version": 1, "system": "us", "overrides": { "gravity": "plato" } })
        );
    }

    #[test]
    fn every_system_and_override_round_trips() {
        for system in UnitSystem::ALL {
            let mut preferences = UnitPreferences::new(system);
            assert_eq!(
                decode(&encode(&preferences).expect("encodes")).expect("decodes"),
                preferences
            );
            for kind in QuantityKind::ALL {
                for unit in kind.units() {
                    preferences.set_override(kind, *unit).expect("allowed");
                    let json = encode(&preferences).expect("encodes");
                    assert_eq!(decode(&json).expect("decodes"), preferences);
                }
            }
        }
    }

    #[test]
    fn another_version_is_reported_as_such_whatever_its_shape() {
        let error = decode(br#"{ "version": 99, "units": [] }"#).expect_err("rejected");
        assert_eq!(error.to_string(), "unknown version 99");
    }
}
