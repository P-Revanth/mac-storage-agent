# Crate Responsibilities

This document describes every member of the Cargo workspace: what it owns, what
it must never do, and which workspace crates it may depend on.

> **Status:** Only `macagent-core` (the `RiskLevel` type), `macagent-api`
> (`ENGINE_VERSION`) and `macagent-cli` (command grammar, output, exit codes)
> contain code. All other crates are documented boundaries with no
> implementation yet.

## Naming

Every package is prefixed `macagent-`. A package named `core` would shadow
Rust's built-in `core` crate, and a consistent prefix keeps crate names
unambiguous in `Cargo.lock`, logs and error messages. Library names use
underscores (`macagent_core`).

## Dependency rules

The matrix below is the source of truth. `tests/integration/architecture.rs`
(the `ALLOWED` table) checks it against the dependency declarations Cargo
parses from each workspace member's manifest (`cargo metadata --no-deps
--offline --locked`). Nothing is resolved or downloaded, so the result is the
same on a clean CI runner as on a developer machine. Because Cargo does the
parsing, every valid manifest form counts: inline and `[dependencies.<name>]`
tables, quoted keys, renamed dependencies (`package = "…"`), `workspace = true`
inheritance, target-specific and optional dependencies (checked whether or not
a feature enables them). Declarations are matched to members by path, not by
name. The test fails if:

- a workspace member (including one added through a `members` glob) has no
  entry in the matrix, or the matrix names a crate that is not a member;
- a member declares a normal, build or dev dependency on a workspace crate not
  allowed for it;
- a member has a path dependency on a package outside the workspace (which
  would itself go unchecked), or depends on a workspace crate's name from a
  registry or git;
- the matrix itself has a cycle, names an unknown crate, or lets an engine
  crate depend on `macagent-api` or `macagent-cli`. Since every declared edge
  must be in the acyclic matrix, the declared graph is acyclic too.

Fixture workspaces generated at test time prove that each declaration form
above is detected.

**Limitations.** The test validates declared dependency boundaries only. It
does not prove what an allowed dependency actually does at runtime, and it
cannot see what a crate does with `std`: "only `macagent-cleanup`
mutates the filesystem" and "the scanner never spawns processes" are review
rules (`.claude/rules/03-filesystem-safety.md`, `filesystem-safety-reviewer`),
not machine-checked. Code shared without a dependency (`include!`, `#[path]`,
copied source) and third-party crates' own dependencies (they are not
resolved) are not checked.

Changing the matrix requires an ADR.

| Crate | May depend on | Currently declared |
|---|---|---|
| `macagent-core` | — (nothing) | — |
| `macagent-scanner` | core | — |
| `macagent-integrations` | core | — |
| `macagent-analyzers` | core, integrations | — |
| `macagent-classifier` | core | — |
| `macagent-recommendation` | core | — |
| `macagent-safety` | core | — |
| `macagent-cleanup` | core, safety, integrations | — |
| `macagent-database` | core | — |
| `macagent-api` | all engine crates above | — |
| `macagent-cli` | api, core | api |

Allowed edges are declared in a manifest only when the code first uses them;
Cargo reports unused dependencies as warnings, and the project treats warnings
as errors in CI.

Invariants that follow from the matrix:

- Nothing under `crates/` depends on `macagent-api` or `macagent-cli`.
- No engine crate except `macagent-api` depends on `macagent-database`.
- Only `macagent-cleanup` accepts and executes `macagent-safety`'s validated-plan type; `macagent-api` only passes it through.
- `macagent-scanner`, `macagent-analyzers`, `macagent-classifier` and
  `macagent-recommendation` have no path to `macagent-cleanup`.

---

## `macagent-core` — `crates/core`

**Purpose.** Shared domain vocabulary; the root of the dependency graph.

**Owns.** Types and pure logic that two or more crates need.

**Implemented.** `RiskLevel { Safe, Low, Medium, High, Protected }` — ordered
from least to most risky (the order is a public contract), with `as_str()`
(stable lowercase identifiers for CLI, JSON and the database), `Display`, and
`may_be_proposed_for_cleanup()`, which is `false` only for `Protected`. Unit
tests cover ordering, identifiers and the `Protected` rule.

**Planned.** Scan entry, file identity, category, evidence and plan identifier
types — added only when a second crate needs them.

**Must not.** Perform I/O, access the filesystem, spawn processes, or depend on
any workspace crate.

## `macagent-scanner` — `crates/scanner`

**Purpose.** Read-only filesystem discovery (milestone 2).

**Owns.** Directory traversal (planned: WalkDir, parallelised with Rayon);
recording logical size, allocated size, timestamps, file type and identity
(device + inode); reporting permission errors (for example missing Full Disk
Access) as data.

**Must not.** Modify anything; follow symlinks by default; enter skipped roots
(protected roots may be measured, and are marked protected); classify or recommend; access the database.

## `macagent-integrations` — `crates/integrations`

**Purpose.** Typed adapters for tools whose storage cannot be measured or
reclaimed correctly by walking files: Docker, Xcode (`xcrun simctl`), Homebrew,
npm / pnpm / Yarn, Cargo, Go, Gradle, Maven.

**Owns.** Tool detection and version checks; read-only queries (for example
`docker system df`); later, the tool-native cleanup entry points that only
`macagent-cleanup` may call with a validated plan.

**Must not.** Invoke a shell or interpolate user-controlled strings into
commands; touch tool-managed files (such as Docker's `Docker.raw`) directly;
leak raw command output across its boundary.

## `macagent-analyzers` — `crates/analyzers`

**Purpose.** Turn scan entries into findings with evidence (milestones 3–4).

**Structure.** `general` (large files, hidden files, downloads and installers,
duplicates via BLAKE3, application caches, application leftovers), `developer`
(Node.js, Python, Docker, Xcode, Homebrew, Cargo, Go, Gradle, Maven) and
`macos` (system categories, logs, device backups — informational where
appropriate).

**Must not.** Delete or modify files; make final cleanup decisions; access the
database. The analyzer trait is introduced with the first real analyzer.

## `macagent-classifier` — `crates/classifier`

**Purpose.** Deterministic category and `RiskLevel` assignment from rules
(`config/cleanup_rules.toml`) (milestone 5).

**Owns.** Rule matching and recording which rule matched.

**Must not.** Execute or schedule actions; use randomness, network or machine
learning in the decision path; lower the risk of a protected path.

## `macagent-recommendation` — `crates/recommendation`

**Purpose.** Ranked, explainable recommendations (milestone 5).

**Owns.** Estimated reclaimable space, risk and recoverability; evidence
attached to every recommendation (matched rule, measured size, timestamps,
reason).

**Must not.** Execute cleanup or build executable plans; hide uncertainty such
as APFS clone sharing.

## `macagent-safety` — `crates/safety`

**Purpose.** Independent validation of every cleanup request (milestone 6).

**Owns.** Protected-path enforcement, allowed-root checks, path normalisation
and traversal rejection, symlink checks, identity re-validation, and the
**validated-plan type**, which only this crate can construct.

**Must not.** Mutate the filesystem; trust upstream risk levels, AI output or UI
state as authorization. It stays small and dependency-light so it is easy to
audit. See [safety-model.md](../security/safety-model.md).

## `macagent-cleanup` — `crates/cleanup`

**Purpose.** Execute validated, user-approved plans (milestone 6).

**Owns.** Moving items to the Trash (default); explicitly confirmed permanent
deletion as a separate mode; tool-native cleanup through
`macagent-integrations`; re-checking identity immediately before each
operation; stopping on the first unexpected condition; emitting an audit record
per action.

**Must not.** Run shell commands such as `rm -rf`; decide what to clean.

## `macagent-database` — `crates/database`

**Purpose.** Local SQLite persistence via SQLx.

**Owns.** Schema, migrations (`crates/database/migrations/`, none yet), every
SQL query, foreign keys, transactions; storage of scan summaries, findings,
recommendations, plans and the cleanup audit log.

**Must not.** Store file contents; be reached by other crates except through
`macagent-api`.

## `macagent-api` — `crates/api`

**Purpose.** The application service facade — the only entry point the CLI and
desktop use.

**Implemented.** `ENGINE_VERSION` (the crate version, shown by `macagent --version`).

**Planned.** Use cases (scan, analyze, recommend, plan cleanup, execute an
approved plan, read history) with typed, serializable inputs and outputs;
pipeline orchestration; Tokio-based async orchestration; progress reporting.

**Must not.** Contain presentation logic; offer any path to cleanup that skips
`macagent-safety`.

## `macagent-cli` — `apps/cli` (binary `macagent`)

**Purpose.** Terminal interface.

**Implemented.**

- Subcommands: `scan [PATH...]`, `analyze`, `inspect <PATH>`, `recommend`,
  `clean`, `history`, `report`, `config`, `doctor`. All currently return a
  "not implemented yet" outcome naming the milestone that will deliver them.
- Global flags: `--format human|json`, `--non-interactive`, `-v` (repeatable).
- Stable exit codes: `0` success, `1` runtime failure, `2` usage error (clap),
  `3` not implemented.
- Logs (Tracing) on stderr; results on stdout (JSON) or stderr (human
  not-implemented notice).
- Black-box tests in `apps/cli/tests/cli.rs`.

**Planned.** Real command implementations (milestones 2–7); a Ratatui TUI in
`src/tui/` (milestone 7).

**Must not.** Contain scanning, classification, safety or cleanup logic; delete
anything without an interactive confirmation (or fail under
`--non-interactive`).

## `macagent-integration-tests` — `tests/`

**Purpose.** Workspace-level tests and repository invariants.

**Structure.** `support/lib.rs` (shared helpers, e.g. `workspace_root()`; future
fixture builders), `integration/main.rs` (test binary; `architecture.rs`
checks declared dependencies against the matrix via `cargo metadata --no-deps`), `fixtures/`, and `safety/` and `performance/`
suites that start in milestones 6 and 2 respectively.

It is exempt from the dependency matrix because it is test-only.

## Desktop application — `apps/desktop` (not a workspace member)

Tauri 2 + React + TypeScript + Tailwind CSS. It joins the workspace in
milestone 8, when its scaffold compiles. Its Rust side will depend only on
`macagent-api` (and `macagent-core`), and will be added to the matrix then.
