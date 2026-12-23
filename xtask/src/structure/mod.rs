//! The code-organization check (ADR-0008 Decisions 4 and 6).
//!
//! - **File length:** a Rust file has at most [`length::MAX_LINES`] lines, not counting its inline
//!   test modules. Separate test files don't count, and neither does generated code, which is
//!   outside the checked directories.
//! - **Imports:** in the app crate, no feature refers to another feature, and shared modules refer
//!   to no feature.
//!
//! ESLint checks the same rules for TypeScript, and clippy's `too_many_lines` checks function
//! length (`eslint.config.js`, `Cargo.toml`).

mod imports;
mod length;

use std::path::{Path, PathBuf};

use crate::arch;
use crate::source::{Problems, collect_rust_files};

/// The app crate's source, which is organized by feature.
const APP_SRC: &str = "apps/brewtheory/src-tauri/src";

/// A parsed source file.
struct Source {
    /// Its path from the repository root, with `/` separators.
    path: String,
    text: String,
    syntax: syn::File,
}

/// `cargo xtask check-structure`
pub fn check_structure() -> Result<(), Problems> {
    let mut problems = Problems::new();
    let sources = read_sources(&mut problems)?;

    problems.extend(length::check(&sources, length::LONG_FILES));

    let app: Vec<(&str, &syn::File)> = sources
        .iter()
        .filter_map(|source| {
            let relative = source.path.strip_prefix(APP_SRC)?.strip_prefix('/')?;
            Some((relative, &source.syntax))
        })
        .collect();
    if app.is_empty() {
        problems.push(format!("no Rust files found under {APP_SRC}"));
    }
    problems.extend(
        imports::check(&app)
            .into_iter()
            .map(|problem| format!("{APP_SRC}/{problem}")),
    );

    if problems.is_empty() {
        println!(
            "check-structure: {} source files follow the length and import rules",
            sources.len()
        );
        Ok(())
    } else {
        Err(problems)
    }
}

/// Every hand-written Rust file in the workspace, apart from the integration tests in `tests/`.
fn read_sources(problems: &mut Problems) -> Result<Vec<Source>, Problems> {
    let metadata = arch::metadata()?;
    let root = metadata.workspace_root.as_std_path();
    let mut files: Vec<PathBuf> = Vec::new();
    for package in metadata.workspace_packages() {
        let Some(dir) = package.manifest_path.as_std_path().parent() else {
            continue;
        };
        for source_dir in ["src", "examples"].map(|name| dir.join(name)) {
            if source_dir.is_dir() {
                collect_rust_files(&source_dir, &mut files, problems);
            }
        }
        let build_script = dir.join("build.rs");
        if build_script.is_file() {
            files.push(build_script);
        }
    }
    files.sort();
    Ok(files
        .iter()
        .filter_map(|file| {
            read_source(root, file)
                .map_err(|problem| problems.push(problem))
                .ok()
        })
        .collect())
}

fn read_source(root: &Path, file: &Path) -> Result<Source, String> {
    let path = file
        .strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/");
    let text = std::fs::read_to_string(file).map_err(|e| format!("{path}: can't read: {e}"))?;
    let syntax = syn::parse_file(&text)
        .map_err(|e| format!("{path}:{}: can't parse: {e}", e.span().start().line))?;
    Ok(Source { path, text, syntax })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_repository_passes() {
        assert_eq!(check_structure(), Ok(()));
    }
}
