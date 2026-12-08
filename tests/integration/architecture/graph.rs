//! Workspace dependency graph built from the dependency declarations Cargo
//! parses out of each member's manifest (`cargo metadata --no-deps`), and the
//! check of that graph against a dependency matrix.
//!
//! Cargo parses the manifests, so every valid declaration form is handled the
//! way Cargo handles it: inline tables, `[dependencies.<name>]` tables, quoted
//! keys, renamed dependencies (`package = "…"`; Cargo reports the real package
//! name), `workspace = true` inheritance (Cargo reports the inherited
//! declaration), target-specific `[target.'cfg(…)'.dependencies]`, build and
//! dev dependencies, and optional dependencies (declarations are listed
//! whether or not a feature enables them).
//!
//! `--no-deps` reads only the workspace members' manifests. It resolves
//! nothing and downloads nothing, so it works offline on a clean machine and
//! does not depend on which platform-specific crates happen to be cached.
//!
//! A declaration is matched to a workspace member by its `path`, the member's
//! directory, not by name. A declaration that names a member but comes from
//! another source, or a path dependency outside the workspace, is reported:
//! either could bring a workspace crate in around the matrix.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// Which manifest section a declaration comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DepKind {
    Normal,
    Build,
    Dev,
}

/// One declared dependency between two workspace members, by package name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Edge {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) kind: DepKind,
    /// `Some(cfg)` for target-specific dependencies.
    pub(crate) platform: Option<String>,
}

/// A declared dependency that does not point at a workspace member but could
/// stand in for one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum External {
    /// A `path` dependency on a package that is not a workspace member (for
    /// example a directory listed in `exclude`). It could depend on any
    /// workspace crate without being checked.
    PathOutsideWorkspace {
        from: String,
        dependency: String,
        path: PathBuf,
    },
    /// A dependency with a workspace member's package name from a registry or
    /// git source (for example this repository fetched over git).
    MemberNameFromOtherSource {
        from: String,
        dependency: String,
        source: String,
    },
}

/// Workspace members and their declared dependencies on workspace members.
#[derive(Debug, Default)]
pub(crate) struct Graph {
    /// Package names of all workspace members.
    pub(crate) members: BTreeSet<String>,
    /// Declared dependencies from a member to a member.
    pub(crate) edges: BTreeSet<Edge>,
    /// Declarations that could bring in a workspace crate from outside.
    pub(crate) external: BTreeSet<External>,
}

/// A dependency matrix: which workspace crates each member may depend on.
pub(crate) struct Rules<'a> {
    pub(crate) allowed: &'a [(&'a str, &'a [&'a str])],
    /// Members that may depend on anything (test-only packages). Other members
    /// may still not depend on them.
    pub(crate) exempt: &'a [&'a str],
}

/// A difference between the graph and the matrix.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Violation {
    /// A workspace member has no entry in the matrix.
    MissingRule { package: String },
    /// The matrix names a package that is not a workspace member.
    StaleRule { package: String },
    /// A member declares a dependency on a workspace crate it may not use.
    Forbidden(Edge),
    /// A member declares a dependency that could bring in a workspace crate
    /// from outside the workspace.
    External(External),
}

/// Runs `cargo metadata --no-deps` for `manifest` and builds the graph.
///
/// `--offline` guarantees no network access; `--locked` guarantees
/// `Cargo.lock` is never written. With `--no-deps`, neither needs any
/// dependency to be downloaded.
pub(crate) fn load(manifest: &Path) -> Graph {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .args(["--offline", "--locked"])
        .arg("--manifest-path")
        .arg(manifest)
        .output()
        .unwrap_or_else(|e| panic!("cannot run cargo metadata: {e}"));
    assert!(
        output.status.success(),
        "cargo metadata failed for {}:\n{}",
        manifest.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON on stdout");
    parse(&json)
}

/// Builds the graph from `cargo metadata --format-version 1 --no-deps` output.
pub(crate) fn parse(json: &Value) -> Graph {
    let member_ids: BTreeSet<&str> = array(&json["workspace_members"], "workspace_members")
        .iter()
        .map(|id| string(id, "workspace member id"))
        .collect();
    let members: Vec<&Value> = array(&json["packages"], "packages")
        .iter()
        .filter(|p| member_ids.contains(string(&p["id"], "package id")))
        .collect();
    assert_eq!(
        members.len(),
        member_ids.len(),
        "cargo metadata: every workspace member must be listed in packages"
    );
    // Member directory -> package name. Declarations are matched by path.
    let member_dirs: BTreeMap<PathBuf, &str> = members
        .iter()
        .map(|p| {
            let manifest = Path::new(string(&p["manifest_path"], "manifest_path"));
            let dir = manifest
                .parent()
                .unwrap_or_else(|| panic!("manifest path {} has no parent", manifest.display()));
            (dir.to_path_buf(), string(&p["name"], "package name"))
        })
        .collect();
    let member_names: BTreeSet<&str> = member_dirs.values().copied().collect();

    let mut graph = Graph {
        members: member_names.iter().map(|n| (*n).to_owned()).collect(),
        ..Graph::default()
    };
    for package in &members {
        let from = string(&package["name"], "package name");
        for dep in array(&package["dependencies"], "dependencies") {
            let dependency = string(&dep["name"], "dependency name");
            if let Some(path) = dep["path"].as_str() {
                let path = PathBuf::from(path);
                match member_dirs.get(&path) {
                    Some(to) => {
                        graph.edges.insert(Edge {
                            from: from.to_owned(),
                            to: (*to).to_owned(),
                            kind: kind(&dep["kind"]),
                            platform: dep["target"].as_str().map(str::to_owned),
                        });
                    }
                    None => {
                        graph.external.insert(External::PathOutsideWorkspace {
                            from: from.to_owned(),
                            dependency: dependency.to_owned(),
                            path,
                        });
                    }
                }
            } else if member_names.contains(dependency) {
                graph.external.insert(External::MemberNameFromOtherSource {
                    from: from.to_owned(),
                    dependency: dependency.to_owned(),
                    source: dep["source"].as_str().unwrap_or("unknown").to_owned(),
                });
            }
        }
    }
    graph
}

fn kind(value: &Value) -> DepKind {
    match value.as_str() {
        None => DepKind::Normal,
        Some("build") => DepKind::Build,
        Some("dev") => DepKind::Dev,
        Some(other) => panic!("unknown dependency kind {other:?}"),
    }
}

/// Compares the graph with the matrix. An empty result means the graph is
/// allowed. Every kind of declaration (normal, build, dev, any platform,
/// optional or not) is checked.
pub(crate) fn check(graph: &Graph, rules: &Rules<'_>) -> Vec<Violation> {
    let rule_for = |package: &str| {
        rules
            .allowed
            .iter()
            .find(|(name, _)| *name == package)
            .map(|(_, allowed)| *allowed)
    };
    let is_exempt = |package: &str| rules.exempt.contains(&package);

    let mut violations = BTreeSet::new();
    for member in &graph.members {
        if !is_exempt(member) && rule_for(member).is_none() {
            violations.insert(Violation::MissingRule {
                package: member.clone(),
            });
        }
    }
    for (package, _) in rules.allowed {
        if !graph.members.contains(*package) {
            violations.insert(Violation::StaleRule {
                package: (*package).to_owned(),
            });
        }
    }
    for edge in &graph.edges {
        if is_exempt(&edge.from) {
            continue;
        }
        // A member without a rule is reported as MissingRule; all of its
        // edges are reported too, so nothing is hidden behind that finding.
        let allowed = rule_for(&edge.from).unwrap_or(&[]);
        if !allowed.contains(&edge.to.as_str()) {
            violations.insert(Violation::Forbidden(edge.clone()));
        }
    }
    for external in &graph.external {
        violations.insert(Violation::External(external.clone()));
    }
    violations.into_iter().collect()
}

/// Human-readable list of violations for assertion messages.
pub(crate) fn describe(violations: &[Violation]) -> String {
    violations
        .iter()
        .map(|v| match v {
            Violation::MissingRule { package } => format!(
                "workspace member `{package}` has no entry in ALLOWED; \
                 document its boundaries (and write an ADR) before adding it"
            ),
            Violation::StaleRule { package } => {
                format!("ALLOWED has an entry for `{package}`, which is not a workspace member")
            }
            Violation::Forbidden(e) => format!(
                "architecture violation: `{}` depends on `{}` ({:?}{}); not allowed by ALLOWED",
                e.from,
                e.to,
                e.kind,
                e.platform
                    .as_deref()
                    .map(|p| format!(", target {p}"))
                    .unwrap_or_default()
            ),
            Violation::External(External::PathOutsideWorkspace {
                from,
                dependency,
                path,
            }) => format!(
                "`{from}` has a path dependency on `{dependency}` ({}), which is not a \
                 workspace member and is therefore not checked",
                path.display()
            ),
            Violation::External(External::MemberNameFromOtherSource {
                from,
                dependency,
                source,
            }) => format!(
                "`{from}` depends on `{dependency}` from {source}; workspace crates must be \
                 used through their workspace path"
            ),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn array<'a>(value: &'a Value, what: &str) -> &'a Vec<Value> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("cargo metadata: `{what}` is not an array"))
}

fn string<'a>(value: &'a Value, what: &str) -> &'a str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("cargo metadata: `{what}` is not a string"))
}

#[cfg(test)]
mod tests {
    //! The checker on hand-built graphs and metadata, independent of Cargo.

    use super::*;

    const RULES: Rules<'static> = Rules {
        allowed: &[
            ("a-core", &[]),
            ("a-scanner", &["a-core"]),
            ("a-cleanup", &["a-core"]),
        ],
        exempt: &["a-tests"],
    };

    const MEMBERS: &[&str] = &["a-core", "a-scanner", "a-cleanup", "a-tests"];

    fn edge(from: &str, to: &str, kind: DepKind) -> Edge {
        Edge {
            from: from.to_owned(),
            to: to.to_owned(),
            kind,
            platform: None,
        }
    }

    fn graph(members: &[&str], edges: &[Edge]) -> Graph {
        Graph {
            members: members.iter().map(|m| (*m).to_owned()).collect(),
            edges: edges.iter().cloned().collect(),
            external: BTreeSet::new(),
        }
    }

    #[test]
    fn allowed_edges_pass() {
        let g = graph(
            MEMBERS,
            &[
                edge("a-scanner", "a-core", DepKind::Normal),
                edge("a-cleanup", "a-core", DepKind::Build),
            ],
        );
        assert_eq!(check(&g, &RULES), vec![]);
    }

    #[test]
    fn forbidden_edges_of_every_kind_are_reported() {
        for kind in [DepKind::Normal, DepKind::Build, DepKind::Dev] {
            let bad = edge("a-scanner", "a-cleanup", kind);
            let g = graph(MEMBERS, std::slice::from_ref(&bad));
            assert_eq!(check(&g, &RULES), vec![Violation::Forbidden(bad)]);
        }
    }

    #[test]
    fn exempt_member_may_depend_on_anything_but_nobody_may_depend_on_it() {
        let ok = edge("a-tests", "a-cleanup", DepKind::Normal);
        let bad = edge("a-core", "a-tests", DepKind::Dev);
        let g = graph(MEMBERS, &[ok, bad.clone()]);
        assert_eq!(check(&g, &RULES), vec![Violation::Forbidden(bad)]);
    }

    #[test]
    fn member_without_rule_and_its_edges_are_reported() {
        let new_edge = edge("a-new", "a-core", DepKind::Normal);
        let g = graph(
            &["a-core", "a-scanner", "a-cleanup", "a-new"],
            std::slice::from_ref(&new_edge),
        );
        assert_eq!(
            check(&g, &RULES),
            vec![
                Violation::MissingRule {
                    package: "a-new".to_owned()
                },
                Violation::Forbidden(new_edge),
            ]
        );
    }

    #[test]
    fn rule_for_missing_member_is_reported() {
        let g = graph(&["a-core", "a-scanner"], &[]);
        assert_eq!(
            check(&g, &RULES),
            vec![Violation::StaleRule {
                package: "a-cleanup".to_owned()
            }]
        );
    }

    #[test]
    fn external_declarations_are_reported() {
        let outside = External::PathOutsideWorkspace {
            from: "a-scanner".to_owned(),
            dependency: "relay".to_owned(),
            path: PathBuf::from("/w/relay"),
        };
        let mut g = graph(MEMBERS, &[]);
        g.external.insert(outside.clone());
        assert_eq!(check(&g, &RULES), vec![Violation::External(outside)]);
    }

    #[test]
    fn parse_matches_members_by_path_and_keeps_kind_and_platform() {
        let json = serde_json::json!({
            "workspace_members": ["id-core", "id-cleanup", "id-scanner"],
            "packages": [
                {"id": "id-core", "name": "a-core", "manifest_path": "/w/core/Cargo.toml",
                 "dependencies": []},
                {"id": "id-cleanup", "name": "a-cleanup", "manifest_path": "/w/cleanup/Cargo.toml",
                 "dependencies": []},
                {"id": "id-scanner", "name": "a-scanner", "manifest_path": "/w/scanner/Cargo.toml",
                 "dependencies": [
                    // Renamed, target-specific: Cargo reports the package name.
                    {"name": "a-cleanup", "rename": "tidy", "source": null, "kind": null,
                     "target": "cfg(target_os = \"macos\")", "path": "/w/cleanup"},
                    {"name": "a-cleanup", "rename": null, "source": null, "kind": "dev",
                     "target": null, "path": "/w/cleanup"},
                    // Third-party: ignored.
                    {"name": "serde", "source": "registry+https://github.com/rust-lang/crates.io-index",
                     "kind": null, "target": null},
                    // A member's name from git: reported.
                    {"name": "a-core", "source": "git+https://example.invalid/repo",
                     "kind": "build", "target": null},
                    // A path outside the workspace: reported.
                    {"name": "relay", "source": null, "kind": null, "target": null,
                     "path": "/w/outside"}
                 ]}
            ],
            "resolve": null
        });
        let g = parse(&json);
        assert_eq!(
            g.members,
            ["a-cleanup", "a-core", "a-scanner"]
                .map(str::to_owned)
                .into()
        );
        let expected_edges: BTreeSet<Edge> = [
            Edge {
                platform: Some("cfg(target_os = \"macos\")".to_owned()),
                ..edge("a-scanner", "a-cleanup", DepKind::Normal)
            },
            edge("a-scanner", "a-cleanup", DepKind::Dev),
        ]
        .into();
        assert_eq!(g.edges, expected_edges);
        let expected_external: BTreeSet<External> = [
            External::MemberNameFromOtherSource {
                from: "a-scanner".to_owned(),
                dependency: "a-core".to_owned(),
                source: "git+https://example.invalid/repo".to_owned(),
            },
            External::PathOutsideWorkspace {
                from: "a-scanner".to_owned(),
                dependency: "relay".to_owned(),
                path: PathBuf::from("/w/outside"),
            },
        ]
        .into();
        assert_eq!(g.external, expected_external);
    }
}
