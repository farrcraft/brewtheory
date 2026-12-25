//! Regenerates the mock client's fixtures (`../src/commands/<feature>/fixtures/`) and the list of codes that the UI has
//! texts for (`../src/messages/fixtures/`).
//!
//! Run: `just fixtures`. The `mock_fixtures` tests fail when a committed file is stale.

mod fixtures;

use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    if !cfg!(debug_assertions) {
        eprintln!(
            "error: a release build has no reference calculators, so it can't write their fixtures"
        );
        return ExitCode::FAILURE;
    }
    for file in fixtures::all() {
        let path = fixtures::ui_directory().join(file.path);
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, &file.json));
        if let Err(error) = written {
            eprintln!("error: writing {} failed: {error}", path.display());
            return ExitCode::FAILURE;
        }
        println!("wrote {} ({} bytes)", file.path, file.json.len());
    }
    ExitCode::SUCCESS
}
