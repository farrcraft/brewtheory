//! The file length limit.

use syn::Item;

use super::Source;
use crate::source::{Problems, is_test};

/// The most lines a file may have, not counting its inline test modules.
pub const MAX_LINES: usize = 400;

/// Files that may be longer because they really have one job, as `(path from the repository root,
/// reason)`. An entry whose file is gone or within the limit is an error, so the list can't go
/// stale.
pub const LONG_FILES: &[(&str, &str)] = &[];

/// Checks every file's length against [`MAX_LINES`], apart from the `exceptions`.
pub fn check(sources: &[Source], exceptions: &[(&str, &str)]) -> Problems {
    let test_modules: Vec<String> = sources.iter().flat_map(test_module_paths).collect();
    let long: Vec<(&str, usize)> = sources
        .iter()
        .filter(|source| !test_modules.iter().any(|m| is_in_module(&source.path, m)))
        .map(|source| (source.path.as_str(), counted_lines(source)))
        .filter(|(_, lines)| *lines > MAX_LINES)
        .collect();

    let mut problems = Problems::new();
    for (path, lines) in &long {
        if !exceptions.iter().any(|(listed, _)| listed == path) {
            problems.push(format!(
                "{path}: {lines} lines without its inline tests; the limit is {MAX_LINES}. Split it \
                 by responsibility, or list it with a reason in LONG_FILES in \
                 xtask/src/structure/length.rs (ADR-0008 Decision 6)"
            ));
        }
    }
    for (listed, _) in exceptions {
        if !long.iter().any(|(path, _)| path == listed) {
            problems.push(format!(
                "xtask/src/structure/length.rs: LONG_FILES lists {listed}, which no longer exists or \
                 is within the limit; remove the entry"
            ));
        }
    }
    problems
}

/// The lines of a file outside its inline test modules.
fn counted_lines(source: &Source) -> usize {
    source.text.lines().count() - test_lines(&source.syntax.items)
}

fn test_lines(items: &[Item]) -> usize {
    items
        .iter()
        .map(|item| {
            let Item::Mod(module) = item else { return 0 };
            let Some((brace, items)) = &module.content else {
                return 0;
            };
            if !is_test(&module.attrs) {
                return test_lines(items);
            }
            let start = module
                .attrs
                .first()
                .map_or(module.mod_token.span, |attr| attr.pound_token.span)
                .start()
                .line;
            brace.span.close().end().line + 1 - start
        })
        .sum()
}

/// The paths, without `.rs`, of the modules a file declares as `#[cfg(test)] mod name;`.
fn test_module_paths(source: &Source) -> Vec<String> {
    let stem = source.path.strip_suffix(".rs").unwrap_or(&source.path);
    let (parent, name) = stem.rsplit_once('/').unwrap_or(("", stem));
    let dir = if matches!(name, "lib" | "main" | "mod") {
        parent
    } else {
        stem
    };
    source
        .syntax
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(module) if module.content.is_none() && is_test(&module.attrs) => {
                Some(format!("{dir}/{}", module.ident))
            }
            _ => None,
        })
        .collect()
}

/// Whether `path` is the module's own file or a file in its folder.
fn is_in_module(path: &str, module: &str) -> bool {
    path.strip_prefix(module)
        .is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(path: &str, text: &str) -> Source {
        Source {
            path: path.to_owned(),
            text: text.to_owned(),
            syntax: syn::parse_file(text).unwrap(),
        }
    }

    fn lines(count: usize) -> String {
        "// line\n".repeat(count)
    }

    #[test]
    fn a_file_at_the_limit_passes_and_one_line_more_fails() {
        let at = source("src/a.rs", &lines(MAX_LINES));
        assert_eq!(check(&[at], &[]), Problems::new());
        let over = source("src/a.rs", &lines(MAX_LINES + 1));
        let found = check(&[over], &[]);
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("src/a.rs: 401 lines"), "{found:?}");
    }

    #[test]
    fn inline_test_modules_do_not_count() {
        let tests = format!("/// Doc.\n#[cfg(test)]\nmod tests {{\n{}}}\n", lines(50));
        let file = source("src/a.rs", &format!("{}{tests}", lines(MAX_LINES)));
        assert_eq!(counted_lines(&file), MAX_LINES);
        let plain = tests.replace("#[cfg(test)]", "#[cfg(windows)]");
        let file = source("src/a.rs", &format!("{}{plain}", lines(MAX_LINES)));
        assert_eq!(check(&[file], &[]).len(), 1);
    }

    #[test]
    fn separate_test_files_do_not_count() {
        let long = lines(MAX_LINES + 1);
        let declaration = "#[cfg(test)]\nmod tests;\n";
        for (parent, tests) in [
            ("src/a.rs", "src/a/tests.rs"),
            ("src/a/mod.rs", "src/a/tests.rs"),
            ("src/lib.rs", "src/tests/golden.rs"),
        ] {
            let files = [source(parent, declaration), source(tests, &long)];
            assert_eq!(check(&files, &[]), Problems::new(), "{tests}");
        }
        let files = [source("src/a.rs", "mod b;"), source("src/a/b.rs", &long)];
        assert_eq!(check(&files, &[]).len(), 1);
    }

    #[test]
    fn a_listed_file_may_be_long_but_a_stale_entry_fails() {
        let exceptions = [("src/a.rs", "one table")];
        let long = source("src/a.rs", &lines(MAX_LINES + 1));
        assert_eq!(check(&[long], &exceptions), Problems::new());
        let short = source("src/a.rs", &lines(1));
        assert!(check(&[short], &exceptions)[0].contains("lists src/a.rs"));
        assert_eq!(check(&[], &exceptions).len(), 1);
    }
}
