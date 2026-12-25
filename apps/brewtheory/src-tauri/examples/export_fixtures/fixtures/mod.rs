//! The mock client's fixtures: requests listed here, and what the real functions answer (PLAN-0004 § Mocks and live
//! typing). Nothing in an answer is written by hand, so the mock can't drift from Rust. The `export_fixtures` example
//! writes the files, and the `mock_fixtures` tests compare them.
//!
//! To add a fixture, add its request to its feature's module and run `just fixtures`.

mod calculators;
mod messages;
mod preferences;
mod units;

use std::path::PathBuf;

use brewtheory_lib::boundary::ErrorDto;
use serde::Serialize;

/// A generated file.
pub struct FixtureFile {
    /// Its path from [`ui_directory`].
    pub path: &'static str,
    pub json: String,
}

impl FixtureFile {
    /// One fixture on each line, so that a diff shows which ones changed.
    fn new<F: Serialize>(path: &'static str, fixtures: &[F]) -> Self {
        let lines: Vec<String> = fixtures
            .iter()
            .map(|fixture| serde_json::to_string(fixture).expect("a fixture serializes"))
            .collect();
        Self {
            path,
            json: format!("[\n{}\n]\n", lines.join(",\n")),
        }
    }
}

/// What a command answered, as the field `ok` or `error` of its fixture.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Answer<T> {
    Ok(T),
    Error(ErrorDto),
}

impl<T> From<Result<T, ErrorDto>> for Answer<T> {
    fn from(result: Result<T, ErrorDto>) -> Self {
        match result {
            Ok(value) => Self::Ok(value),
            Err(error) => Self::Error(error),
        }
    }
}

/// The UI's source, which holds the fixtures.
pub fn ui_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src")
}

/// Every fixture file, freshly generated.
pub fn all() -> Vec<FixtureFile> {
    [
        units::files(),
        preferences::files(),
        calculators::files(),
        messages::files(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
