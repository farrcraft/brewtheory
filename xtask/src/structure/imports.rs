//! The import rule for the app crate: features don't refer to each other.
//!
//! Every top-level module is a feature, apart from the [`SHARED`] ones. The crate root (`lib.rs`,
//! `main.rs`) composes features, so it may refer to anything. The check resolves `crate`, `self`, and
//! `super` paths, in `use` items, in code, and in macro arguments. It doesn't follow re-exports or
//! modules moved with `#[path]`.

use std::collections::BTreeSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::UseTree;
use syn::visit::{self, Visit};

use crate::source::Problems;

/// The modules that features share. They hold no feature logic and never refer to a feature.
const SHARED: &[&str] = &["boundary", "calculator", "session", "storage"];

/// Checks the app crate's files, given as `(path from its src/, syntax)`.
pub fn check(files: &[(&str, &syn::File)]) -> Problems {
    let modules: BTreeSet<String> = files
        .iter()
        .filter_map(|(path, _)| module_path(path).into_iter().next())
        .collect();
    let mut problems = Problems::new();
    for (path, syntax) in files {
        let module = module_path(path);
        let Some(owner) = module.first().cloned() else {
            continue;
        };
        let mut checker = Checker {
            path,
            owner,
            module,
            modules: &modules,
            problems: &mut problems,
        };
        checker.visit_file(syntax);
    }
    problems
}

/// The module a file defines, from the crate root: `units/dto.rs` is `[units, dto]`, and `lib.rs` is
/// `[]`.
fn module_path(path: &str) -> Vec<String> {
    let mut parts: Vec<String> = path
        .trim_end_matches(".rs")
        .split('/')
        .map(str::to_owned)
        .collect();
    let is_root = parts.len() == 1 && matches!(parts[0].as_str(), "lib" | "main");
    if is_root || parts.last().is_some_and(|name| name == "mod") {
        parts.pop();
    }
    parts
}

struct Checker<'a> {
    path: &'a str,
    /// The top-level module the file is in.
    owner: String,
    /// The module being visited, from the crate root.
    module: Vec<String>,
    modules: &'a BTreeSet<String>,
    problems: &'a mut Problems,
}

impl Checker<'_> {
    /// The path from the crate root, if `segments` starts with `crate`, `self`, or `super`.
    fn resolve(&self, segments: &[String]) -> Option<Vec<String>> {
        let (first, mut rest) = segments.split_first()?;
        let mut resolved = match first.as_str() {
            "crate" => Vec::new(),
            "self" => self.module.clone(),
            "super" => {
                rest = segments;
                self.module.clone()
            }
            _ => return None,
        };
        while let Some((segment, after)) = rest.split_first()
            && segment == "super"
        {
            resolved.pop()?;
            rest = after;
        }
        resolved.extend(rest.iter().cloned());
        Some(resolved)
    }

    fn check_path(&mut self, segments: &[String], span: Span) {
        let Some(target) = self.resolve(segments).and_then(|p| p.into_iter().next()) else {
            return;
        };
        let allowed = target == self.owner
            || SHARED.contains(&target.as_str())
            || !self.modules.contains(&target);
        if allowed {
            return;
        }
        let owner = &self.owner;
        let rule = if SHARED.contains(&owner.as_str()) {
            format!("the shared module `{owner}` can't refer to the feature `{target}`")
        } else {
            format!(
                "the feature `{owner}` can't refer to the feature `{target}`; move what they share to \
                 a shared module or a bt-* crate"
            )
        };
        self.report(span, &rule);
    }

    /// Importing the whole crate root would hide which features the file uses.
    fn check_root_import(&mut self, segments: &[String], span: Span) {
        if self.resolve(segments).is_some_and(|path| path.is_empty()) {
            self.report(
                span,
                "import from a module by name, not the whole crate root",
            );
        }
    }

    fn report(&mut self, span: Span, rule: &str) {
        self.problems.push(format!(
            "{}:{}: {rule} (ADR-0008 Decision 4)",
            self.path,
            span.start().line
        ));
    }

    fn check_use(&mut self, prefix: &[String], tree: &UseTree) {
        let with = |ident: &syn::Ident| {
            let mut path = prefix.to_vec();
            // `use a::{self}` imports `a`.
            if prefix.is_empty() || ident != "self" {
                path.push(ident.to_string());
            }
            path
        };
        match tree {
            UseTree::Path(path) => self.check_use(&with(&path.ident), &path.tree),
            UseTree::Name(name) => self.check_imported(&with(&name.ident), name.ident.span()),
            UseTree::Rename(name) => self.check_imported(&with(&name.ident), name.ident.span()),
            UseTree::Glob(glob) => self.check_imported(prefix, glob.star_token.span),
            UseTree::Group(group) => {
                for tree in &group.items {
                    self.check_use(prefix, tree);
                }
            }
        }
    }

    fn check_imported(&mut self, segments: &[String], span: Span) {
        self.check_path(segments, span);
        self.check_root_import(segments, span);
    }
}

impl<'ast> Visit<'ast> for Checker<'_> {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.module.push(item.ident.to_string());
        visit::visit_item_mod(self, item);
        self.module.pop();
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.check_use(&[], &item.tree);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if let Some(first) = path.segments.first() {
            self.check_path(&segments, first.ident.span());
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        for (segments, span) in token_paths(mac.tokens.clone()) {
            self.check_path(&segments, span);
        }
        visit::visit_macro(self, mac);
    }
}

/// The `a::b::c` paths in unparsed tokens, each with the span of its first segment.
fn token_paths(tokens: TokenStream) -> Vec<(Vec<String>, Span)> {
    let mut paths: Vec<(Vec<String>, Span)> = Vec::new();
    let mut colons = 0;
    for token in tokens {
        match token {
            TokenTree::Punct(punct) if punct.as_char() == ':' => colons += 1,
            TokenTree::Ident(ident) => {
                match paths.last_mut() {
                    Some((segments, _)) if colons == 2 => segments.push(ident.to_string()),
                    _ => paths.push((vec![ident.to_string()], ident.span())),
                }
                colons = 0;
            }
            TokenTree::Group(group) => {
                paths.extend(token_paths(group.stream()));
                colons = 0;
            }
            _ => colons = 0,
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks `text` as the file `path`, in a crate with the features `units` and `batches`.
    fn problems(path: &str, text: &str) -> Problems {
        let syntax = syn::parse_file(text).unwrap();
        let empty = syn::parse_file("").unwrap();
        check(&[
            ("lib.rs", &empty),
            ("boundary/mod.rs", &empty),
            ("session.rs", &empty),
            ("units/mod.rs", &empty),
            ("batches.rs", &empty),
            (path, &syntax),
        ])
    }

    #[test]
    fn a_feature_may_use_itself_the_shared_modules_and_crates() {
        let text = "use super::dto::A; use crate::units::dto::B; use self::inner::C;
            use crate::{boundary::{ErrorDto, params}, session::Session}; use bt_units::Unit;
            use crate::BINDINGS_PATH; mod inner { use super::super::dto::D; }
            #[cfg(test)] mod tests { use super::*; }";
        assert_eq!(problems("units/service.rs", text), Problems::new());
    }

    #[test]
    fn every_way_to_name_another_feature_is_rejected() {
        for text in [
            "use crate::batches;",
            "use crate::batches::Batch;",
            "use crate::batches as b;",
            "use crate::batches::*;",
            "use crate::{boundary, batches::{self, Batch}};",
            "use super::super::batches::Batch;",
            "fn f() { use crate::batches::Batch; }",
            "fn f() -> crate::batches::Batch { todo!() }",
            "fn f() { crate::batches::list(); }",
            "fn f() { println!(\"{}\", g(crate::batches::list())); }",
            "mod inner { use super::super::super::batches::Batch; }",
            "#[cfg(test)] mod tests { use crate::batches::Batch; }",
        ] {
            let found = problems("units/service.rs", text);
            assert!(!found.is_empty(), "{text}");
            assert!(
                found[0].starts_with("units/service.rs:1: the feature `units`")
                    && found[0].contains("`batches`"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn a_one_file_feature_is_a_feature() {
        assert_eq!(problems("about.rs", "use super::units::Dto;").len(), 1);
        assert_eq!(problems("units/mod.rs", "use super::batches;").len(), 1);
    }

    #[test]
    fn a_shared_module_may_not_use_a_feature() {
        let found = problems("boundary/error.rs", "use crate::units::Dto;");
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("shared module `boundary`"), "{found:?}");
        assert_eq!(
            problems("boundary/error.rs", "use crate::session::Session;"),
            Problems::new()
        );
    }

    #[test]
    fn importing_the_whole_crate_root_is_rejected() {
        for text in ["use crate::*;", "use super::super::*;", "use crate as app;"] {
            assert_eq!(problems("units/service.rs", text).len(), 1, "{text}");
        }
    }

    #[test]
    fn the_crate_root_composes_features() {
        let text = "use crate::units::Dto; use batches::Batch;";
        assert_eq!(problems("lib.rs", text), Problems::new());
        assert_eq!(problems("main.rs", text), Problems::new());
    }
}
