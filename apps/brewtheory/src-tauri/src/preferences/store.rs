//! The preferences file.

use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

use bt_units::UnitPreferences;

use super::document;

const FILE_NAME: &str = "preferences.json";
const TEMPORARY_FILE_NAME: &str = "preferences.json.tmp";

/// Keeps the unit preferences in one file in a directory of the app's own.
///
/// Saves share a temporary file, so the caller must not run two at once.
#[derive(Debug, Clone)]
pub struct PreferencesStore {
    directory: PathBuf,
}

impl PreferencesStore {
    /// A store in `directory`, which the first save creates if it doesn't exist.
    #[must_use]
    pub const fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// The stored preferences, or `None` to start with the defaults: nothing is stored yet, or what is stored can't be
    /// used (SPEC-0001 R-21). An unusable file is logged and left in place until the next save replaces it.
    #[must_use]
    pub fn load(&self) -> Option<UnitPreferences> {
        match self.read() {
            Ok(preferences) => preferences,
            Err(error) => {
                eprintln!("ignoring the stored preferences: {error}");
                None
            }
        }
    }

    fn read(&self) -> Result<Option<UnitPreferences>, Box<dyn Error>> {
        match fs::read(self.directory.join(FILE_NAME)) {
            Ok(json) => document::decode(&json).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Stores `preferences`. The file is replaced by a rename, so a crash or a failure leaves the old one whole.
    ///
    /// # Errors
    /// Fails if the directory or the file can't be written.
    pub fn save(&self, preferences: &UnitPreferences) -> io::Result<()> {
        let json = document::encode(preferences)?;
        fs::create_dir_all(&self.directory)?;
        let temporary = self.directory.join(TEMPORARY_FILE_NAME);
        let mut file = File::create(&temporary)?;
        file.write_all(&json)?;
        // The content must reach the disk before the rename does, or a power cut could leave an empty file.
        file.sync_all()?;
        drop(file);
        fs::rename(temporary, self.directory.join(FILE_NAME))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_units::{QuantityKind, Unit, UnitSystem};
    use tempfile::TempDir;

    fn temporary_store() -> (TempDir, PreferencesStore) {
        let directory = tempfile::tempdir().expect("creates a directory");
        let store = PreferencesStore::new(directory.path().to_owned());
        (directory, store)
    }

    fn us_with_plato() -> UnitPreferences {
        let mut preferences = UnitPreferences::new(UnitSystem::Us);
        preferences
            .set_override(QuantityKind::Gravity, Unit::Plato)
            .expect("allowed");
        preferences
    }

    #[test]
    fn a_new_store_on_the_same_directory_loads_what_was_saved() {
        // The store's half of SPEC-0001 AC-26.
        let root = tempfile::tempdir().expect("creates a directory");
        let directory = root.path().join("not").join("created yet");
        PreferencesStore::new(directory.clone())
            .save(&us_with_plato())
            .expect("saves");
        assert_eq!(
            PreferencesStore::new(directory.clone()).load(),
            Some(us_with_plato())
        );
        assert!(!directory.join(TEMPORARY_FILE_NAME).exists());
    }

    #[test]
    fn loading_from_an_empty_directory_finds_nothing_and_writes_nothing() {
        let (directory, store) = temporary_store();
        assert_eq!(store.load(), None);
        let mut entries = fs::read_dir(directory.path()).expect("lists");
        assert!(entries.next().is_none());
    }

    #[test]
    fn an_unusable_file_loads_nothing_and_stays_until_the_next_save() {
        // The store's half of SPEC-0001 AC-27.
        let files: [&[u8]; 11] = [
            b"",
            b"{",
            b"null",
            b"\xff\xfe",
            br#"{ "system": "us", "overrides": {} }"#,
            br#"{ "version": 99, "system": "us", "overrides": {} }"#,
            br#"{ "version": 1, "overrides": {} }"#,
            br#"{ "version": 1, "system": "imperial", "overrides": {} }"#,
            br#"{ "version": 1, "system": "us", "overrides": { "volume": "l" } }"#,
            br#"{ "version": 1, "system": "us", "overrides": { "gravity": "xyz" } }"#,
            br#"{ "version": 1, "system": "us", "overrides": { "gravity": "SRM" } }"#,
        ];
        for content in files {
            let shown = String::from_utf8_lossy(content);
            let (directory, store) = temporary_store();
            let path = directory.path().join(FILE_NAME);
            fs::write(&path, content).expect("writes");
            assert_eq!(store.load(), None, "{shown}");
            assert_eq!(fs::read(&path).expect("reads"), content, "{shown}");

            store.save(&us_with_plato()).expect("saves");
            assert_eq!(store.load(), Some(us_with_plato()), "{shown}");
        }
    }

    #[test]
    fn a_path_that_cannot_be_read_as_a_file_loads_nothing() {
        let (directory, store) = temporary_store();
        fs::create_dir(directory.path().join(FILE_NAME)).expect("creates");
        assert_eq!(store.load(), None);
    }

    #[test]
    fn a_failed_save_keeps_the_old_file() {
        let (directory, store) = temporary_store();
        store.save(&us_with_plato()).expect("saves");
        // A directory in the temporary file's place makes the write fail.
        fs::create_dir(directory.path().join(TEMPORARY_FILE_NAME)).expect("creates");
        let metric = UnitPreferences::new(UnitSystem::Metric);
        assert!(store.save(&metric).is_err());
        assert_eq!(store.load(), Some(us_with_plato()));
    }

    #[test]
    fn a_temporary_file_left_by_a_crash_is_ignored() {
        let (directory, store) = temporary_store();
        store.save(&us_with_plato()).expect("saves");
        fs::write(directory.path().join(TEMPORARY_FILE_NAME), "{").expect("writes");
        assert_eq!(store.load(), Some(us_with_plato()));
        let metric = UnitPreferences::new(UnitSystem::Metric);
        store.save(&metric).expect("saves");
        assert_eq!(store.load(), Some(metric));
    }
}
