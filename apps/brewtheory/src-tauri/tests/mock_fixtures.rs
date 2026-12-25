//! The mock command client answers from fixtures (`src/commands/<feature>/fixtures/`), so the browser dev loop and the E2E tests
//! never compute anything in TypeScript (PLAN-0002 PC-4). The fixtures are generated from the real functions. These tests
//! generate them again and require the same files, so a mock can't drift from Rust.

#![cfg(debug_assertions)] // Release builds have no reference calculators.
#![allow(clippy::too_many_lines)] // ADR-0008 exempts tests from the limit.

#[path = "../examples/export_fixtures/fixtures/mod.rs"]
mod fixtures;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

#[test]
fn fixtures_are_current() {
    let stale: Vec<&str> = fixtures::all()
        .iter()
        .filter(|file| {
            let committed = fs::read_to_string(fixtures::ui_directory().join(file.path));
            committed.unwrap_or_default() != file.json
        })
        .map(|file| file.path)
        .collect();
    assert!(
        stale.is_empty(),
        "stale fixtures in src/: {stale:?}. Run `just fixtures` and commit the result."
    );
}

/// A file that the generator doesn't write would never be checked.
#[test]
fn every_fixture_file_is_generated() {
    let generated: BTreeSet<PathBuf> = fixtures::all()
        .iter()
        .map(|file| fixtures::ui_directory().join(file.path))
        .collect();
    let mut committed = BTreeSet::new();
    let commands = fs::read_dir(fixtures::ui_directory().join("commands"));
    let features = commands
        .expect("lists the features")
        .map(|feature| feature.expect("reads an entry").path());
    for owner in features.chain([fixtures::ui_directory().join("messages")]) {
        let directory = owner.join("fixtures");
        let Ok(files) = fs::read_dir(directory) else {
            continue; // Not a feature, or one without fixtures.
        };
        committed.extend(files.map(|file| file.expect("reads an entry").path()));
    }
    assert_eq!(committed, generated);
}
