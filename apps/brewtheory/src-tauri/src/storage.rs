//! Files in the app's own directory, which keep the brewer's data on the device. Each feature owns the format of its own.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::boundary::ErrorDto;

/// The directory of the app's files.
///
/// # Errors
/// `app.internal` if the platform gives the app no config directory.
pub fn directory(app: &AppHandle) -> Result<PathBuf, ErrorDto> {
    let directory = app.path().app_config_dir();
    directory.map_err(|error| ErrorDto::internal(&error))
}

/// One stored file.
///
/// Writes share a temporary file, so the caller must not run two at once.
#[derive(Debug, Clone)]
pub struct StoredFile {
    directory: PathBuf,
    name: &'static str,
}

impl StoredFile {
    /// The file `name` in `directory`, which the first write creates if it doesn't exist.
    #[must_use]
    pub const fn new(directory: PathBuf, name: &'static str) -> Self {
        Self { directory, name }
    }

    /// The file's content, or `None` if there is no file yet.
    ///
    /// # Errors
    /// Fails if there is something that can't be read.
    pub fn read(&self) -> io::Result<Option<Vec<u8>>> {
        match fs::read(self.directory.join(self.name)) {
            Ok(content) => Ok(Some(content)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Replaces the content. The file is replaced by a rename, so a crash or a failure leaves the old one whole.
    ///
    /// # Errors
    /// Fails if the directory or the file can't be written.
    pub fn write(&self, content: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.directory)?;
        let temporary = self.directory.join(format!("{}.tmp", self.name));
        let mut file = File::create(&temporary)?;
        file.write_all(content)?;
        // The content must reach the disk before the rename does, or a power cut could leave an empty file.
        file.sync_all()?;
        drop(file);
        fs::rename(temporary, self.directory.join(self.name))
    }
}
