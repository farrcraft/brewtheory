//! The stored form of the calculators' state: a small versioned JSON document. It uses the stable ids of calculators, inputs,
//! results, and models, and the core's unit codes.

use std::collections::BTreeMap;
use std::error::Error;

use bt_units::{Unit, UnitsError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calculator::{Calculator, RawQuantity, Registry, SavedCalculator};

/// The version this build reads and writes.
const VERSION: u32 = 1;

/// The version alone. It is read first, because another version may have any other shape.
#[derive(Deserialize)]
struct Header {
    version: u32,
}

/// Version 1 of the document. Reading takes the entries as any JSON, so that a bad one doesn't reject the others.
#[derive(Serialize, Deserialize)]
struct Document<E> {
    version: u32,
    /// By calculator id.
    calculators: BTreeMap<String, E>,
}

/// One calculator's entry.
#[derive(Serialize, Deserialize)]
struct Entry {
    /// By input id. `null` is an emptied field.
    inputs: BTreeMap<String, Option<Quantity>>,
    /// The brewer's default models, by result id.
    models: BTreeMap<String, String>,
}

/// A quantity as entered. It isn't the boundary's type, so a change to that can't change the stored format.
#[derive(Serialize, Deserialize)]
struct Quantity {
    value: f64,
    unit: String,
}

/// The document for `calculators`, as JSON.
///
/// # Errors
/// Fails if the JSON can't be written, which these types never cause.
pub fn encode(calculators: &BTreeMap<String, SavedCalculator>) -> serde_json::Result<Vec<u8>> {
    let entries = calculators.iter().map(|(id, saved)| {
        let inputs = saved.inputs.iter().map(|(id, saved)| {
            let quantity = saved.map(|RawQuantity { value, unit }| Quantity {
                value,
                unit: unit.code().to_owned(),
            });
            (id.clone(), quantity)
        });
        let entry = Entry {
            inputs: inputs.collect(),
            models: saved.default_models.clone(),
        };
        (id.clone(), entry)
    });
    serde_json::to_vec_pretty(&Document {
        version: VERSION,
        calculators: entries.collect(),
    })
}

/// Reads a document back. An entry that can't be used is logged and left out, so only its calculator starts afresh
/// (SPEC-0002 R-35).
///
/// # Errors
/// Fails if `json` isn't a version 1 document.
pub fn decode(
    json: &[u8],
    registry: &Registry,
) -> Result<BTreeMap<String, SavedCalculator>, Box<dyn Error>> {
    let Header { version } = serde_json::from_slice(json)?;
    if version != VERSION {
        return Err(format!("unknown version {version}").into());
    }
    let document: Document<Value> = serde_json::from_slice(json)?;
    let mut calculators = BTreeMap::new();
    for (id, entry) in document.calculators {
        let saved = registry
            .find(&id)
            .ok_or_else(|| "there is no such calculator".into())
            .and_then(|calculator| read_entry(calculator, entry));
        match saved {
            Ok(saved) => {
                calculators.insert(id, saved);
            }
            Err(error) => eprintln!("ignoring the stored state of the calculator {id}: {error}"),
        }
    }
    Ok(calculators)
}

/// Reads one entry. A default model that isn't offered stays, because evaluating ignores it.
fn read_entry(calculator: &Calculator, entry: Value) -> Result<SavedCalculator, Box<dyn Error>> {
    let entry: Entry = serde_json::from_value(entry)?;
    let inputs = entry.inputs.into_iter().map(|(id, saved)| {
        let quantity = saved.map(|Quantity { value, unit }| {
            Unit::from_code(&unit).map(|unit| RawQuantity::new(value, unit))
        });
        Ok((id, quantity.transpose()?))
    });
    let saved = SavedCalculator {
        inputs: inputs.collect::<Result<_, UnitsError>>()?,
        default_models: entry.models,
    };
    calculator
        .check_saved(&saved.inputs)
        .map_err(|error| format!("{error:?}"))?;
    Ok(saved)
}
