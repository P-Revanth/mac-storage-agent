//! End-to-end checks of the architecture test against small generated
//! workspaces: real `cargo metadata` runs over manifests written in each
//! valid declaration form, so a form that slips past the check fails here.
//!
//! Fixtures are written under `CARGO_TARGET_TMPDIR` (Cargo's per-target
//! scratch directory inside `target/`), one directory per case. Files are
//! overwritten on every run and never deleted by the test; they contain only
//! fixture manifests and one-line `lib.rs` files. `tempfile` is not used
//! because it is not yet a workspace dependency.

use std::fs;
use std::path::{Path, PathBuf};

use super::graph::{DepKind, Edge, External, Rules, Violation, check, load};

/// Matrix for the fixture workspaces: scanner and cleanup may only use core.
const RULES: Rules<'static> = Rules {
    allowed: &[
        ("macagent-core", &[]),
        ("macagent-scanner", &["macagent-core"]),
        ("macagent-cleanup", &["macagent-core"]),
    ],
    exempt: &[],
};

/// Fixture workspace root manifest section shared by all cases.
const WORKSPACE_DEPS: &str = r#"
[workspace.dependencies]
macagent-core = { path = "core" }
macagent-cleanup = { path = "cleanup" }
"#;

/// Writes a workspace with `core`, `cleanup` (depends on core) and `scanner`
/// (dependency declarations given by `scanner_deps`), plus `extra` packages
/// as `(directory, package name)`. Returns the root manifest path.
fn write_workspace(
    case: &str,
    members: &str,
    scanner_deps: &str,
    extra: &[(&str, &str)],
) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("architecture-fixtures")
        .join(case);
    let root_manifest = root.join("Cargo.toml");
    write(
        &root_manifest,
        &format!("[workspace]\nresolver = \"3\"\n{members}\n{WORKSPACE_DEPS}"),
    );
    write_package(&root, "core", "macagent-core", "");
    write_package(
        &root,
        "cleanup",
        "macagent-cleanup",
        "[dependencies]\nmacagent-core = { path = \"../core\" }\n",
    );
    write_package(&root, "scanner", "macagent-scanner", scanner_deps);
    for (dir, name) in extra {
        write_package(&root, dir, name, "");
    }
    root_manifest
}

fn write_package(root: &Path, dir: &str, name: &str, deps: &str) {
    write(
        &root.join(dir).join("Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n{deps}"
        ),
    );
    write(
        &root.join(dir).join("src").join("lib.rs"),
        "//! Architecture test fixture.\n",
    );
}

fn write(path: &Path, contents: &str) {
    let dir = path.parent().expect("fixture path has a parent");
    fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    fs::write(path, contents).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

const EXPLICIT_MEMBERS: &str = r#"members = ["core", "cleanup", "scanner"]"#;

/// Violations for a fixture whose scanner declares `scanner_deps`.
fn violations_for(case: &str, scanner_deps: &str) -> Vec<Violation> {
    let manifest = write_workspace(case, EXPLICIT_MEMBERS, scanner_deps, &[]);
    check(&load(&manifest), &RULES)
}

fn scanner_to_cleanup(kind: DepKind, platform: Option<&str>) -> Vec<Violation> {
    vec![Violation::Forbidden(Edge {
        from: "macagent-scanner".to_owned(),
        to: "macagent-cleanup".to_owned(),
        kind,
        platform: platform.map(str::to_owned),
    })]
}

#[test]
fn allowed_path_dependency_passes_and_is_seen() {
    let manifest = write_workspace(
        "allowed-path",
        EXPLICIT_MEMBERS,
        "[dependencies]\nmacagent-core = { path = \"../core\" }\n",
        &[],
    );
    let graph = load(&manifest);
    assert!(
        graph.edges.iter().any(|e| e.from == "macagent-scanner"
            && e.to == "macagent-core"
            && e.kind == DepKind::Normal),
        "allowed edge must be visible, otherwise the check passes vacuously: {:?}",
        graph.edges
    );
    assert_eq!(check(&graph, &RULES), vec![]);
}

#[test]
fn allowed_workspace_inherited_dependency_passes() {
    // `macagent-core.workspace = true` is valid Cargo; the old line parser
    // misread it as a dependency named `macagent-core.workspace`.
    let v = violations_for(
        "allowed-inherited",
        "[dependencies]\nmacagent-core.workspace = true\n",
    );
    assert_eq!(v, vec![]);
}

#[test]
fn rejects_forbidden_inline_dependency() {
    let v = violations_for(
        "forbidden-inline",
        "[dependencies]\nmacagent-cleanup = { path = \"../cleanup\" }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_workspace_inherited_dependency() {
    let v = violations_for(
        "forbidden-inherited",
        "[dependencies]\nmacagent-cleanup = { workspace = true }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_renamed_dependency() {
    let v = violations_for(
        "forbidden-renamed",
        "[dependencies]\ntidy = { package = \"macagent-cleanup\", path = \"../cleanup\" }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_dependency_table() {
    let v = violations_for(
        "forbidden-table",
        "[dependencies.macagent-cleanup]\npath = \"../cleanup\"\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_quoted_key() {
    let v = violations_for(
        "forbidden-quoted",
        "[dependencies]\n\"macagent-cleanup\" = { path = \"../cleanup\" }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_dependency_under_commented_header() {
    let v = violations_for(
        "forbidden-commented-header",
        "[dependencies] # engine crates\nmacagent-cleanup = { path = \"../cleanup\" }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_target_specific_dependency() {
    let v = violations_for(
        "forbidden-target",
        "[target.'cfg(target_os = \"macos\")'.dependencies]\nmacagent-cleanup = { path = \"../cleanup\" }\n",
    );
    assert_eq!(
        v,
        scanner_to_cleanup(DepKind::Normal, Some("cfg(target_os = \"macos\")"))
    );
}

#[test]
fn rejects_forbidden_optional_dependency() {
    let v = violations_for(
        "forbidden-optional",
        "[dependencies]\nmacagent-cleanup = { path = \"../cleanup\", optional = true }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Normal, None));
}

#[test]
fn rejects_forbidden_build_dependency() {
    let v = violations_for(
        "forbidden-build",
        "[build-dependencies]\nmacagent-cleanup = { path = \"../cleanup\" }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Build, None));
}

#[test]
fn rejects_forbidden_dev_dependency() {
    let v = violations_for(
        "forbidden-dev",
        "[dev-dependencies]\nmacagent-cleanup = { path = \"../cleanup\" }\n",
    );
    assert_eq!(v, scanner_to_cleanup(DepKind::Dev, None));
}

#[test]
fn rejects_new_member_found_through_glob_without_rule() {
    // Members come from Cargo, so glob membership counts, and an unrelated
    // `default-members` list does not hide anything.
    let manifest = write_workspace(
        "new-member-glob",
        "members = [\"core\", \"cleanup\", \"scanner\", \"extra/*\"]\ndefault-members = [\"core\"]",
        "",
        &[("extra/newcrate", "macagent-newcrate")],
    );
    let v = check(&load(&manifest), &RULES);
    assert_eq!(
        v,
        vec![Violation::MissingRule {
            package: "macagent-newcrate".to_owned()
        }]
    );
}

#[test]
fn rejects_path_dependency_outside_the_workspace() {
    // An excluded directory is not a member, so its own dependencies would
    // never be checked: it could relay any workspace crate.
    let manifest = write_workspace(
        "external-path",
        "members = [\"core\", \"cleanup\", \"scanner\"]\nexclude = [\"outside\"]",
        "[dependencies]\nrelay = { path = \"../outside\", package = \"outside-relay\" }\n",
        &[("outside", "outside-relay")],
    );
    let root = manifest.parent().expect("fixture root");
    let v = check(&load(&manifest), &RULES);
    assert_eq!(
        v,
        vec![Violation::External(External::PathOutsideWorkspace {
            from: "macagent-scanner".to_owned(),
            dependency: "outside-relay".to_owned(),
            path: root.join("outside"),
        })]
    );
}

#[test]
fn rejects_workspace_crate_name_from_git() {
    // Parsed offline with --no-deps: the git source is never fetched.
    let v = violations_for(
        "external-git",
        "[dependencies]\nmacagent-cleanup = { git = \"https://example.invalid/mac-storage-agent.git\" }\n",
    );
    assert_eq!(
        v,
        vec![Violation::External(External::MemberNameFromOtherSource {
            from: "macagent-scanner".to_owned(),
            dependency: "macagent-cleanup".to_owned(),
            source: "git+https://example.invalid/mac-storage-agent.git".to_owned(),
        })]
    );
}
