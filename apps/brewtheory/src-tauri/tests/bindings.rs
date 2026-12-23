//! Drift check for the generated TypeScript bindings (PLAN-0001 PC-7d): exporting the bindings now must
//! reproduce the committed file byte for byte.

#![allow(clippy::too_many_lines)] // ADR-0008 exempts tests from the limit.

use std::fs;
use std::path::Path;

#[test]
fn bindings_are_current() {
    let committed_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(brewtheory_lib::BINDINGS_PATH);
    let fresh_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("brewtheory-bindings.ts");

    brewtheory_lib::export_bindings(&fresh_path).expect("bindings export");
    let fresh = fs::read_to_string(&fresh_path).expect("read fresh bindings");
    let committed = fs::read_to_string(&committed_path).unwrap_or_default();

    assert!(
        fresh == committed,
        "{} is stale. Regenerate it with `cargo run -p brewtheory --example export_bindings` and commit the result.",
        committed_path.display()
    );
}
