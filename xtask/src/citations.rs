//! The formula-citation check (ADR-0003 Decision 4, PLAN-0002 PC-5).
//!
//! It parses every `.rs` file under `crates/bt-*/src/` with `syn` and requires a doc comment with a
//! **`# Source`** section and a **`# Validity`** section, each with at least one non-empty line, on:
//!
//! 1. **Calculations:** every `pub` function or method, in any core crate, whose return type
//!    mentions `Calculated`. ADR-0003 Decision 4 makes every public calculation return
//!    `Result<Calculated<T>, E>`, so the return type is what marks a calculation.
//! 2. **Named numeric constants:** every `const` or `static`, of any visibility and at any level
//!    (module, `impl`, trait, or function body), whose type mentions `f64` or `f32`. That covers
//!    arrays such as a fit's coefficients. An exact definitional constant writes "Exact by
//!    definition" under `# Validity`.
//! 3. **Unit conversions:** every `pub` free function in `bt-units`, except those in
//!    [`NOT_CONVERSIONS`], which lists each exemption with its reason. Methods are not checked:
//!    the per-unit constructors and getters multiply by a cited factor constant (rule 2), and
//!    validating constructors apply limits that cite their source on the limit constants.
//!
//! Test code (`#[cfg(test)]` modules and items, `#[test]` functions) is skipped. Items generated
//! inside `macro_rules!` bodies are invisible to `syn`, so a macro must take its factors from
//! named constants, which rule 2 checks. The check proves a citation is *present*; reviewers
//! still check that the source says what the code does.

use std::path::{Path, PathBuf};

use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Lit, ReturnType, Type, Visibility};

type Problems = Vec<String>;

/// The core crates' directory prefix under `crates/`.
const CORE_PREFIX: &str = "bt-";

/// The crate whose public free functions are unit conversions (rule 3).
const CONVERSION_CRATE: &str = "bt-units";

/// Public free functions in [`CONVERSION_CRATE`] that are not conversions, as
/// `(path from the crate root, function, reason)`. An entry whose function no longer exists is an
/// error, so the list can't go stale.
const NOT_CONVERSIONS: &[(&str, &str, &str)] = &[
    ("src/lib.rs", "version", "reports the crate version"),
    (
        "src/format.rs",
        "precision",
        "display precision is a product rule (SPEC-0001 § Supported units), not a formula",
    ),
    (
        "src/format.rs",
        "format",
        "rounds for display at the unit's precision (SPEC-0001 R-13); converts nothing",
    ),
    (
        "src/parse.rs",
        "parse_quantity",
        "reads field text in the field's own unit (SPEC-0001 R-23); converts nothing",
    ),
    (
        "src/preferences.rs",
        "default_system_for_region",
        "picks the first-launch unit system (SPEC-0001 R-20); converts nothing",
    ),
];

/// The two doc sections every checked item needs.
const SECTIONS: [&str; 2] = ["# Source", "# Validity"];

/// Runs the check over the repository's core crates.
pub fn check_citations() -> Result<(), Problems> {
    let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates");
    let mut problems = Problems::new();
    let mut files_checked = 0_usize;
    let mut entries: Vec<PathBuf> = read_dir(&crates_dir, &mut problems);
    entries.sort();
    for crate_dir in entries {
        let Some(crate_name) = crate_dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !crate_name.starts_with(CORE_PREFIX) || !crate_dir.is_dir() {
            continue;
        }
        let crate_name = crate_name.to_owned();
        let mut sources = Vec::new();
        collect_rust_files(&crate_dir.join("src"), &mut sources, &mut problems);
        sources.sort();
        let mut exemptions_seen = Vec::new();
        for file in sources {
            let relative = file
                .strip_prefix(&crate_dir)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/");
            let label = format!("crates/{crate_name}/{relative}");
            match std::fs::read_to_string(&file) {
                Ok(text) => {
                    files_checked += 1;
                    let found = check_file(&crate_name, &relative, &label, &text);
                    problems.extend(found.problems);
                    exemptions_seen.extend(found.exemptions_used);
                }
                Err(e) => problems.push(format!("{label}: can't read: {e}")),
            }
        }
        if crate_name == CONVERSION_CRATE {
            for (file, function, _) in NOT_CONVERSIONS {
                if !exemptions_seen
                    .iter()
                    .any(|(f, n)| f == file && n == function)
                {
                    problems.push(format!(
                        "xtask/src/citations.rs: NOT_CONVERSIONS lists `{function}` in \
                         crates/{CONVERSION_CRATE}/{file}, which no longer exists; remove the entry"
                    ));
                }
            }
        }
    }
    if files_checked == 0 {
        problems.push(format!(
            "no Rust files found under {}",
            crates_dir.display()
        ));
    }
    if problems.is_empty() {
        println!(
            "check-citations: {files_checked} core source files cite every formula and constant"
        );
        Ok(())
    } else {
        Err(problems)
    }
}

fn read_dir(dir: &Path, problems: &mut Problems) -> Vec<PathBuf> {
    match std::fs::read_dir(dir) {
        Ok(entries) => entries.filter_map(Result::ok).map(|e| e.path()).collect(),
        Err(e) => {
            problems.push(format!("can't read {}: {e}", dir.display()));
            Vec::new()
        }
    }
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>, problems: &mut Problems) {
    for path in read_dir(dir, problems) {
        if path.is_dir() {
            collect_rust_files(&path, out, problems);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// What checking one file found.
#[derive(Debug, Default)]
struct FileFindings {
    problems: Problems,
    /// `(file, function)` pairs of [`NOT_CONVERSIONS`] entries that matched a function.
    exemptions_used: Vec<(&'static str, &'static str)>,
}

/// Checks one source file. `relative` is its path from the crate root (`src/...`), and `label` is
/// the path printed in messages.
fn check_file(crate_name: &str, relative: &str, label: &str, text: &str) -> FileFindings {
    let mut findings = FileFindings::default();
    let file = match syn::parse_file(text) {
        Ok(file) => file,
        Err(e) => {
            let line = e.span().start().line;
            findings
                .problems
                .push(format!("{label}:{line}: can't parse: {e}"));
            return findings;
        }
    };
    let mut checker = Checker {
        crate_name,
        relative,
        label,
        findings: &mut findings,
    };
    checker.visit_file(&file);
    findings
}

struct Checker<'a> {
    crate_name: &'a str,
    relative: &'a str,
    label: &'a str,
    findings: &'a mut FileFindings,
}

impl Checker<'_> {
    fn require(&mut self, attrs: &[Attribute], ident: &syn::Ident, what: &str) {
        let docs = doc_text(attrs);
        let missing: Vec<&str> = SECTIONS
            .iter()
            .copied()
            .filter(|section| !has_section(&docs, section))
            .collect();
        if !missing.is_empty() {
            let line = ident.span().start().line;
            let sections = missing
                .iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(" and ");
            self.findings.problems.push(format!(
                "{}:{line}: {what} `{ident}` has no {sections} section in its doc comment \
                 (ADR-0003 Decision 4; rules in xtask/src/citations.rs)",
                self.label
            ));
        }
    }

    fn check_fn(
        &mut self,
        attrs: &[Attribute],
        vis: &Visibility,
        sig: &syn::Signature,
        free: bool,
    ) {
        if !matches!(vis, Visibility::Public(_)) {
            return;
        }
        if returns_calculated(&sig.output) {
            self.require(attrs, &sig.ident, "public calculation");
        } else if free && self.crate_name == CONVERSION_CRATE {
            let name = sig.ident.to_string();
            let exemption = NOT_CONVERSIONS
                .iter()
                .find(|(file, function, _)| *file == self.relative && *function == name);
            match exemption {
                Some((file, function, _)) => self.findings.exemptions_used.push((file, function)),
                None => self.require(attrs, &sig.ident, "public conversion"),
            }
        }
    }

    fn check_const(&mut self, attrs: &[Attribute], ident: &syn::Ident, ty: &Type) {
        if mentions(ty, &["f64", "f32"]) {
            self.require(attrs, ident, "numeric constant");
        }
    }
}

impl<'ast> Visit<'ast> for Checker<'_> {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !is_test(&item.attrs) {
            visit::visit_item_mod(self, item);
        }
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if is_test(&item.attrs) {
            return;
        }
        self.check_fn(&item.attrs, &item.vis, &item.sig, true);
        visit::visit_item_fn(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if !is_test(&item.attrs) {
            visit::visit_item_impl(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if is_test(&item.attrs) {
            return;
        }
        self.check_fn(&item.attrs, &item.vis, &item.sig, false);
        visit::visit_impl_item_fn(self, item);
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        if !is_test(&item.attrs) {
            self.check_const(&item.attrs, &item.ident, &item.ty);
        }
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        if !is_test(&item.attrs) {
            self.check_const(&item.attrs, &item.ident, &item.ty);
        }
    }

    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        if !is_test(&item.attrs) {
            self.check_const(&item.attrs, &item.ident, &item.ty);
        }
    }

    fn visit_trait_item_const(&mut self, item: &'ast syn::TraitItemConst) {
        if !is_test(&item.attrs) {
            self.check_const(&item.attrs, &item.ident, &item.ty);
        }
    }
}

/// Whether the attributes mark test-only code: `#[test]` or `#[cfg(test)]`.
fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg")
                && attr
                    .meta
                    .require_list()
                    .is_ok_and(|list| list.tokens.to_string() == "test"))
    })
}

/// The doc comment's lines, from `///` comments and `#[doc = "..."]` attributes.
fn doc_text(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| match &attr.meta.require_name_value().ok()?.value {
            Expr::Lit(expr) => match &expr.lit {
                Lit::Str(s) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
        .flat_map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

/// Whether `lines` has a `heading` line followed by at least one non-empty line before the next
/// heading.
fn has_section(lines: &[String], heading: &str) -> bool {
    let mut in_section = false;
    for line in lines {
        let line = line.trim();
        if line.starts_with('#') {
            in_section = line == heading;
        } else if in_section && !line.is_empty() {
            return true;
        }
    }
    false
}

fn returns_calculated(output: &ReturnType) -> bool {
    match output {
        ReturnType::Default => false,
        ReturnType::Type(_, ty) => mentions(ty, &["Calculated"]),
    }
}

/// Whether any path segment in `ty` is one of `names`.
fn mentions(ty: &Type, names: &[&str]) -> bool {
    struct Finder<'n> {
        names: &'n [&'n str],
        found: bool,
    }
    impl<'ast> Visit<'ast> for Finder<'_> {
        fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
            if self.names.iter().any(|name| segment.ident == name) {
                self.found = true;
            }
            visit::visit_path_segment(self, segment);
        }
    }
    let mut finder = Finder {
        names,
        found: false,
    };
    finder.visit_type(ty);
    finder.found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(crate_name: &str, text: &str) -> Problems {
        check_file(crate_name, "src/x.rs", "x.rs", text).problems
    }

    const CITED: &str =
        "/// # Source\n/// Someone (2023), eq. 1.\n///\n/// # Validity\n/// 0 to 1.\n";

    #[test]
    fn a_cited_calculation_passes() {
        let text = format!(
            "{CITED}pub fn calc(x: f64) -> Result<Calculated<f64>, CalcError> {{ todo!() }}"
        );
        assert_eq!(problems("bt-calc", &text), Problems::new());
    }

    #[test]
    fn a_calculation_without_a_source_fails_and_names_it() {
        let text = "/// # Validity\n/// 0 to 1.\npub fn calc() -> Calculated<f64> { todo!() }";
        let found = problems("bt-calc", text);
        assert_eq!(found.len(), 1);
        assert!(
            found[0].contains("x.rs:3: public calculation `calc`"),
            "{found:?}"
        );
        assert!(found[0].contains("`# Source`"), "{found:?}");
        assert!(!found[0].contains("`# Validity`"), "{found:?}");
    }

    #[test]
    fn an_empty_section_does_not_count() {
        let text = "/// # Source\n///\n/// # Validity\n/// 0 to 1.\npub fn calc() -> Calculated<f64> { todo!() }";
        assert_eq!(problems("bt-calc", text).len(), 1);
    }

    #[test]
    fn methods_returning_calculated_are_checked() {
        let text = "impl X { pub fn calc(&self) -> Calculated<f64> { todo!() } }";
        assert_eq!(problems("bt-calc", text).len(), 1);
    }

    #[test]
    fn other_public_functions_in_bt_calc_are_not_calculations() {
        let text = "pub fn version() -> &'static str { \"1\" }";
        assert_eq!(problems("bt-calc", text), Problems::new());
    }

    #[test]
    fn private_functions_are_not_checked() {
        let text = "fn calc() -> Calculated<f64> { todo!() } pub(crate) fn c2() -> Calculated<f64> { todo!() }";
        assert_eq!(problems("bt-calc", text), Problems::new());
    }

    #[test]
    fn every_float_constant_needs_citing_at_any_level() {
        let text = "const A: f64 = 1.0; pub static B: f32 = 1.0; pub const C: [f64; 2] = [1.0, 2.0];\n\
                    impl X { pub const D: f64 = 1.0; }\n\
                    trait T { const E: f64 = 1.0; }\n\
                    fn f() { const G: f64 = 1.0; }\n\
                    const NOT_A_FLOAT: usize = 1;";
        let found = problems("bt-domain", text);
        assert_eq!(found.len(), 6, "{found:?}");
        for name in ["`A`", "`B`", "`C`", "`D`", "`E`", "`G`"] {
            assert!(found.iter().any(|p| p.contains(name)), "{name}: {found:?}");
        }
    }

    #[test]
    fn a_cited_constant_passes() {
        let text = format!("{CITED}pub const A: f64 = 1.0;");
        assert_eq!(problems("bt-units", &text), Problems::new());
    }

    #[test]
    fn public_free_functions_in_bt_units_are_conversions() {
        let text = "pub fn convert(x: f64) -> f64 { x }";
        let found = problems("bt-units", text);
        assert_eq!(found.len(), 1);
        assert!(
            found[0].contains("public conversion `convert`"),
            "{found:?}"
        );
        // Methods and other crates are not checked by this rule.
        assert_eq!(
            problems("bt-units", "impl X { pub fn m(self) -> f64 { 1.0 } }"),
            Problems::new()
        );
        assert_eq!(problems("bt-calc", text), Problems::new());
    }

    #[test]
    fn listed_non_conversions_are_exempt_only_in_their_file() {
        let text = "pub fn precision(unit: Unit) -> usize { 1 }";
        let exempt = check_file("bt-units", "src/format.rs", "format.rs", text);
        assert_eq!(exempt.problems, Problems::new());
        assert_eq!(exempt.exemptions_used, [("src/format.rs", "precision")]);
        assert_eq!(problems("bt-units", text).len(), 1);
    }

    #[test]
    fn test_code_is_skipped() {
        let text = "#[cfg(test)] mod tests { const A: f64 = 1.0; pub fn c() -> Calculated<f64> { todo!() } }\n\
                    #[test] fn t() { const B: f64 = 1.0; }";
        assert_eq!(problems("bt-calc", text), Problems::new());
    }

    #[test]
    fn doc_attributes_count_as_doc_comments() {
        let text = "#[doc = \"# Source\"] #[doc = \"S.\"] #[doc = \"# Validity\"] #[doc = \"V.\"]\nconst A: f64 = 1.0;";
        assert_eq!(problems("bt-calc", text), Problems::new());
    }

    #[test]
    fn the_repository_passes() {
        assert_eq!(check_citations(), Ok(()));
    }
}
