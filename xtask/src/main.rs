//! Repository checks that are too involved for a `just` recipe (ADR-0005 Decision 4).
//!
//! Run with `cargo xtask <command>`; see `cargo xtask help`.

#![cfg_attr(test, allow(clippy::too_many_lines))] // ADR-0008 exempts tests from the limit.

mod arch;
mod citations;
mod source;
mod structure;

use std::process::ExitCode;

const HELP: &str = "\
Usage: cargo xtask <command>

Commands:
  check-arch        Check workspace layering, core-crate dependency allowlists, and manifest licenses
  check-citations   Check that core formulas, conversions, and numeric constants cite a source and validity
  check-structure   Check file lengths, and that the app crate's features don't import each other
  deny-core         Run cargo-deny's core-purity bans (deny.core.toml) against each core crate
  help              Show this message";

fn main() -> ExitCode {
    let command = std::env::args().nth(1);
    let result = match command.as_deref() {
        Some("check-arch") => arch::check_arch(),
        Some("deny-core") => arch::deny_core(),
        Some("check-citations") => citations::check_citations(),
        Some("check-structure") => structure::check_structure(),
        Some("help" | "--help" | "-h") | None => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some(other) => Err(vec![format!("unknown command `{other}`\n\n{HELP}")]),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problems) => {
            for problem in &problems {
                eprintln!("error: {problem}");
            }
            ExitCode::FAILURE
        }
    }
}
