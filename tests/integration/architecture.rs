//! Checks the crate dependency rules from `CLAUDE.md` §C and
//! `docs/architecture/crate-responsibilities.md` against the dependency
//! declarations Cargo parses from each workspace member's manifest
//! (`cargo metadata --no-deps --offline --locked`). Nothing is resolved or
//! downloaded, so the result does not depend on the machine's Cargo cache.
//!
//! If a test here fails, you have introduced a dependency the architecture
//! does not allow. Do not edit `ALLOWED` to make it pass without an ADR.
//!
//! What is verified:
//! - every workspace member has an entry in `ALLOWED` (or is exempt), and
//!   every entry names a real member;
//! - every declared dependency between workspace members, of every kind
//!   (normal, build, dev), for every target platform, including optional,
//!   renamed and `workspace = true` declarations, is allowed by `ALLOWED`;
//! - no member has a path dependency on a package outside the workspace, or
//!   a dependency with a workspace crate's name from a registry or git (either
//!   could bring a workspace crate in around the matrix);
//! - `ALLOWED` itself is well formed: acyclic, only names known crates, and
//!   lets nothing below the interfaces depend on `macagent-api` or
//!   `macagent-cli`.
//!
//! What is NOT verified (limitations):
//! - Runtime behaviour. The test checks declared dependency boundaries; it
//!   does not prove what an allowed dependency, or `std`, is used for. "Only
//!   `macagent-cleanup` mutates the filesystem" is a review rule; this test
//!   cannot see `std::fs::remove_file` or `std::process::Command` calls.
//! - Code that does not go through a Cargo dependency: `include!`/`#[path]`
//!   tricks, copied source, or a process spawned at runtime.
//! - Third-party crates' own dependencies (they are not resolved), and
//!   whether a feature actually enables an optional dependency (every
//!   declaration is checked, enabled or not).

mod fixtures;
mod graph;

use std::collections::{BTreeMap, BTreeSet};

use macagent_integration_tests::workspace_root;

use graph::{DepKind, Rules, check, describe, load};

/// Workspace crates each member may depend on (any dependency kind).
/// Source of truth for the dependency matrix.
const ALLOWED: &[(&str, &[&str])] = &[
    ("macagent-core", &[]),
    ("macagent-scanner", &["macagent-core"]),
    ("macagent-integrations", &["macagent-core"]),
    (
        "macagent-analyzers",
        &["macagent-core", "macagent-integrations"],
    ),
    ("macagent-classifier", &["macagent-core"]),
    ("macagent-recommendation", &["macagent-core"]),
    ("macagent-safety", &["macagent-core"]),
    (
        "macagent-cleanup",
        &["macagent-core", "macagent-safety", "macagent-integrations"],
    ),
    ("macagent-database", &["macagent-core"]),
    (
        "macagent-api",
        &[
            "macagent-core",
            "macagent-scanner",
            "macagent-analyzers",
            "macagent-classifier",
            "macagent-recommendation",
            "macagent-safety",
            "macagent-cleanup",
            "macagent-database",
            "macagent-integrations",
        ],
    ),
    ("macagent-cli", &["macagent-api", "macagent-core"]),
];

/// Test-only members: they may depend on any workspace crate, and no other
/// member may depend on them.
const EXEMPT: &[&str] = &["macagent-integration-tests"];

const WORKSPACE_RULES: Rules<'static> = Rules {
    allowed: ALLOWED,
    exempt: EXEMPT,
};

const INTERFACES: &[&str] = &["macagent-api", "macagent-cli"];

#[test]
fn workspace_respects_dependency_matrix() {
    let graph = load(&workspace_root().join("Cargo.toml"));
    let violations = check(&graph, &WORKSPACE_RULES);
    assert!(violations.is_empty(), "{}", describe(&violations));
}

#[test]
fn metadata_sees_the_whole_workspace() {
    // Guards against a vacuous pass (for example, an empty graph).
    let graph = load(&workspace_root().join("Cargo.toml"));
    let expected: BTreeSet<String> = ALLOWED
        .iter()
        .map(|(name, _)| *name)
        .chain(EXEMPT.iter().copied())
        .map(str::to_owned)
        .collect();
    assert_eq!(graph.members, expected);
    assert!(
        graph.edges.iter().any(|e| e.from == "macagent-cli"
            && e.to == "macagent-api"
            && e.kind == DepKind::Normal),
        "the known declaration macagent-cli -> macagent-api is missing: {:?}",
        graph.edges
    );
}

#[test]
fn matrix_lets_nothing_below_the_interfaces_depend_on_them() {
    for (package, allowed) in ALLOWED {
        for interface in INTERFACES {
            let permitted = *package == "macagent-cli" && *interface == "macagent-api";
            assert!(
                permitted || !allowed.contains(interface),
                "ALLOWED lets `{package}` depend on `{interface}`"
            );
        }
    }
}

#[test]
fn matrix_names_only_known_crates_and_is_acyclic() {
    let rules: BTreeMap<&str, &[&str]> = ALLOWED.iter().copied().collect();
    assert_eq!(rules.len(), ALLOWED.len(), "duplicate entry in ALLOWED");
    for (package, allowed) in &rules {
        for dep in *allowed {
            assert!(
                rules.contains_key(dep),
                "`{package}` may depend on `{dep}`, which has no ALLOWED entry"
            );
        }
    }
    // Depth-first search with an explicit path: a cycle in the allowed edges
    // would let two crates depend on each other through future edges.
    fn visit<'a>(
        node: &'a str,
        rules: &BTreeMap<&'a str, &'a [&'a str]>,
        path: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) {
        if done.contains(node) {
            return;
        }
        assert!(
            !path.contains(&node),
            "cycle in ALLOWED: {path:?} -> {node}"
        );
        path.push(node);
        for dep in rules.get(node).copied().unwrap_or_default() {
            visit(dep, rules, path, done);
        }
        path.pop();
        done.insert(node);
    }
    let mut done = BTreeSet::new();
    for package in rules.keys() {
        visit(package, &rules, &mut Vec::new(), &mut done);
    }
}
