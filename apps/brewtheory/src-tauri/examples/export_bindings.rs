//! Regenerates the TypeScript command bindings (`../src/bindings/commands.ts`).
//!
//! Run: `cargo run -p brewtheory --example export_bindings`. The `bindings_are_current` test fails when the
//! committed file is stale.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(brewtheory_lib::BINDINGS_PATH);
    match brewtheory_lib::export_bindings(&path) {
        Ok(()) => {
            println!("wrote {}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "error: exporting bindings to {} failed: {error}",
                path.display()
            );
            ExitCode::FAILURE
        }
    }
}
