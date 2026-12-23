//! Architecture rules from ADR-0003 Decision 5 and ADR-0005 Decision 5.
//!
//! - Workspace dependencies point strictly down the layers `app → domain → calc → units`.
//! - Core crates (`bt-*`) may depend only on the external crates allowlisted for their layer.
//!   Dev-dependencies are exempt: tests may use `approx`, `proptest`, and so on.
//! - Nothing depends on a non-core workspace crate (the app crate, `xtask`).
//! - Every workspace manifest declares `license = "MIT"` (ADR-0005 Decision 1).

use std::collections::BTreeMap;
use std::process::Command;

use cargo_metadata::{DependencyKind, Metadata, MetadataCommand, Package};

use crate::source::Problems;

/// A core crate's layer and the external crates it may depend on (normal and build dependencies).
struct CoreCrate {
    name: &'static str,
    layer: u8,
    allowed_external: &'static [&'static str],
}

/// The core layers of ADR-0003 Decision 5. A new `bt-*` crate must be added here before it builds
/// in CI. Widening an allowlist is a reviewable change; note it in the PR description.
/// `uom` was removed when the owner took ADR-0003's option-1B fallback (PLAN-0002 T1, 2026-12-16).
const CORE_CRATES: &[CoreCrate] = &[
    CoreCrate {
        name: "bt-units",
        layer: 0,
        allowed_external: &["thiserror", "serde"],
    },
    CoreCrate {
        name: "bt-calc",
        layer: 1,
        allowed_external: &["thiserror", "serde"],
    },
    CoreCrate {
        name: "bt-domain",
        layer: 2,
        allowed_external: &["thiserror", "serde"],
    },
];

const CORE_PREFIX: &str = "bt-";
const LICENSE: &str = "MIT";

/// The workspace's packages and where they are.
pub fn metadata() -> Result<Metadata, Problems> {
    MetadataCommand::new()
        .exec()
        .map_err(|e| vec![format!("cargo metadata failed: {e}")])
}

fn core_crate(name: &str) -> Option<&'static CoreCrate> {
    CORE_CRATES.iter().find(|c| c.name == name)
}

fn kind_label(kind: DependencyKind) -> &'static str {
    match kind {
        DependencyKind::Development => "dev-dependency",
        DependencyKind::Build => "build-dependency",
        _ => "dependency",
    }
}

/// `cargo xtask check-arch`
pub fn check_arch() -> Result<(), Problems> {
    let metadata = metadata()?;
    let members: BTreeMap<&str, &Package> = metadata
        .workspace_packages()
        .into_iter()
        .map(|p| (p.name.as_str(), p))
        .collect();

    let mut problems = Problems::new();
    for package in members.values() {
        check_package(package, &members, &mut problems);
    }

    if problems.is_empty() {
        println!(
            "check-arch: {} workspace crates follow the layering, allowlist, and license rules",
            members.len()
        );
        Ok(())
    } else {
        Err(problems)
    }
}

fn check_package(package: &Package, members: &BTreeMap<&str, &Package>, problems: &mut Problems) {
    let name = package.name.as_str();

    if package.license.as_deref() != Some(LICENSE) {
        problems.push(format!(
            "`{name}` must declare license = \"{LICENSE}\" (found {:?})",
            package.license
        ));
    }

    let this_core = core_crate(name);
    if this_core.is_none() && name.starts_with(CORE_PREFIX) {
        problems.push(format!(
            "`{name}` is a core crate but has no layer; add it to CORE_CRATES in xtask/src/arch.rs"
        ));
    }

    for dep in &package.dependencies {
        let dep_name = dep.name.as_str();
        let kind = kind_label(dep.kind);

        if members.contains_key(dep_name) {
            match (this_core, core_crate(dep_name)) {
                (_, None) => problems.push(format!(
                    "`{name}` has a {kind} on `{dep_name}`; no crate may depend on a non-core workspace crate"
                )),
                (Some(from), Some(to)) if to.layer >= from.layer => problems.push(format!(
                    "`{name}` (layer {}) has a {kind} on `{dep_name}` (layer {}); core dependencies must point to a lower layer (app → domain → calc → units)",
                    from.layer, to.layer
                )),
                _ => {}
            }
        } else if let Some(core) = this_core
            && dep.kind != DependencyKind::Development
            && !core.allowed_external.contains(&dep_name)
        {
            problems.push(format!(
                "core crate `{name}` has a {kind} on `{dep_name}`, which is not in its allowlist {:?} (ADR-0003 Decision 5)",
                core.allowed_external
            ));
        }
    }
}

/// `cargo xtask deny-core`: cargo-deny can't scope a ban to some workspace members, so run it with
/// the core-purity config once per core crate, using that crate as the only graph root.
pub fn deny_core() -> Result<(), Problems> {
    let metadata = metadata()?;
    let config = metadata.workspace_root.join("deny.core.toml");
    let mut problems = Problems::new();

    for package in metadata.workspace_packages() {
        if core_crate(package.name.as_str()).is_none() {
            continue;
        }
        println!("deny-core: {}", package.name);
        let status = Command::new("cargo")
            .args(["deny", "--manifest-path"])
            .arg(package.manifest_path.as_std_path())
            .arg("--config")
            .arg(config.as_std_path())
            .args(["check", "bans"])
            .status();
        match status {
            Ok(s) if s.success() => {}
            Ok(_) => problems.push(format!("`{}` pulls in a banned crate (see above)", package.name)),
            Err(e) => problems.push(format!(
                "could not run cargo-deny ({e}); install it with `cargo install --locked cargo-deny`"
            )),
        }
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}
