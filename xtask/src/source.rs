//! Reading Rust source, shared by the checks that parse it.

use std::path::{Path, PathBuf};

use syn::Attribute;

/// What a check found wrong, one message per problem.
pub type Problems = Vec<String>;

/// The paths directly in `dir`. A directory that can't be read is a problem, not an empty one.
pub fn read_dir(dir: &Path, problems: &mut Problems) -> Vec<PathBuf> {
    match std::fs::read_dir(dir) {
        Ok(entries) => entries.filter_map(Result::ok).map(|e| e.path()).collect(),
        Err(e) => {
            problems.push(format!("can't read {}: {e}", dir.display()));
            Vec::new()
        }
    }
}

/// Adds every `.rs` file under `dir` to `out`.
pub fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>, problems: &mut Problems) {
    for path in read_dir(dir, problems) {
        if path.is_dir() {
            collect_rust_files(&path, out, problems);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Whether the attributes mark test-only code: `#[test]` or `#[cfg(test)]`.
pub fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg")
                && attr
                    .meta
                    .require_list()
                    .is_ok_and(|list| list.tokens.to_string() == "test"))
    })
}
