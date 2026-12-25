//! The calculators' file.

use std::collections::BTreeMap;
use std::error::Error;
use std::io;
use std::path::PathBuf;

use super::document;
use crate::calculator::{Registry, SavedCalculator};
use crate::storage::StoredFile;

const FILE_NAME: &str = "calculators.json";

/// Keeps the calculators' inputs and default models in one file in a directory of the app's own.
///
/// Saves share a temporary file, so the caller must not run two at once.
#[derive(Debug, Clone)]
pub struct CalculatorsStore {
    file: StoredFile,
}

impl CalculatorsStore {
    /// A store in `directory`, which the first save creates if it doesn't exist.
    #[must_use]
    pub const fn new(directory: PathBuf) -> Self {
        Self {
            file: StoredFile::new(directory, FILE_NAME),
        }
    }

    /// What is stored of each calculator in `registry`, by calculator id. One with nothing stored, or nothing that can be
    /// used, isn't there (SPEC-0002 R-35). An unusable file is logged and left in place until the next save replaces it.
    #[must_use]
    pub fn load(&self, registry: &Registry) -> BTreeMap<String, SavedCalculator> {
        self.read(registry).unwrap_or_else(|error| {
            eprintln!("ignoring the stored calculators: {error}");
            BTreeMap::new()
        })
    }

    fn read(
        &self,
        registry: &Registry,
    ) -> Result<BTreeMap<String, SavedCalculator>, Box<dyn Error>> {
        let json = self.file.read()?;
        json.map_or_else(
            || Ok(BTreeMap::new()),
            |json| document::decode(&json, registry),
        )
    }

    /// Stores `calculators`. A failure leaves the old file whole.
    ///
    /// # Errors
    /// Fails if the directory or the file can't be written.
    pub fn save(&self, calculators: &BTreeMap<String, SavedCalculator>) -> io::Result<()> {
        self.file.write(&document::encode(calculators)?)
    }
}
