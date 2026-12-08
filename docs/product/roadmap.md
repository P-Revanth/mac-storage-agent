# Roadmap

Milestones are sequential; each ends with its exit criteria met, CI green and
documentation updated. There are no dates.

| # | Milestone | Status |
|---|---|---|
| 1 | Repository and engineering foundation | **Done** |
| 2 | Filesystem scanner | Next |
| 3 | General storage analyzers | Planned |
| 4 | Developer analyzers | Planned |
| 5 | Classification and recommendation engine | Planned |
| 6 | Safety and cleanup engine | Planned |
| 7 | CLI completion | Planned |
| 8 | Desktop integration | Planned |
| 9 | Testing and beta release | Planned |

## 1. Repository and engineering foundation — done

Cargo workspace (edition 2024, pinned toolchain), crate boundaries, `macagent`
CLI grammar with stable exit codes and JSON output, architecture-boundary tests,
CI and security audit workflows, Claude Code configuration, and documentation.

**Exit criteria (met):** workspace compiles; fmt, Clippy (`-D warnings`) and
tests pass; all nine subcommands defined and returning "not implemented".

## 2. Filesystem scanner

Read-only traversal in `macagent-scanner` (WalkDir + Rayon), file identity and
allocated size, symlink handling, exclusions, permission-error reporting; first
SQLite schema and migrations in `macagent-database`; `macagent scan` wired
through `macagent-api`.

**Exit criteria:** scans a synthetic 100k-file tree in a performance test;
symlinks never followed; unreadable directories reported; no write operations
anywhere in the crate; results persisted; `scan` returns real output in human
and JSON form.

## 3. General storage analyzers

Large items, hidden items, Downloads and installers, duplicates (size grouping,
then BLAKE3), application caches, application leftovers; analyzer trait
introduced.

**Exit criteria:** each analyzer has fixture-based tests; findings carry
evidence; `analyze` works end to end for the general analyzers (developer analyzers follow
in milestone 4); `inspect` shows size and findings (category and risk arrive in milestone 5).

## 4. Developer analyzers

Node.js, Python, Docker (via `macagent-integrations`), Xcode, Homebrew, Cargo,
Go, Gradle, Maven.

**Exit criteria:** analyzers work with tools absent, present, or partially
configured; Docker measured only through the `docker` CLI; staleness recorded as
evidence.

## 5. Classification and recommendation engine

Rule loading from `config/cleanup_rules.toml`, deterministic classification
with `RiskLevel`, ranked explainable recommendations.

**Exit criteria:** same input produces identical output (tested); every
recommendation shows the matched rule and evidence; protected items never
recommended; `recommend` works end to end.

## 6. Safety and cleanup engine

`macagent-safety` (validated-plan type, protected baseline, path and identity
validation) and `macagent-cleanup` (Trash-first execution, tool-native cleanup,
audit log, verification).

**Exit criteria:** the safety suite in `tests/safety/` covers every threat
scenario in the [safety model](../security/safety-model.md); the
`filesystem-safety-reviewer` agent and a human review approve; `clean` requires
explicit approval and fails under `--non-interactive`.

## 7. CLI completion

`history`, `report`, `config`, `doctor` (macOS version, Full Disk Access,
tool availability, database health); Ratatui interactive TUI; polished human
output.

**Exit criteria:** every subcommand implemented; JSON output documented as a
stable contract; exit codes unchanged.

## 8. Desktop integration

Tauri 2 scaffold in `apps/desktop` joins the workspace; React + TypeScript +
Tailwind frontend with typed Tauri commands calling `macagent-api`; overview,
recommendations, plan review and approval, history.

**Exit criteria:** frontend has no filesystem or shell capability; Tauri
capabilities minimal; frontend lint, type-check and tests run in CI; CLI and
desktop produce identical results for the same scan.

## 9. Testing and beta release

End-to-end tests, performance baselines, dependency audit, signing and
notarization, release notes, beta distribution.

**Exit criteria:** no open high-severity safety findings; release build signed
and notarized; documentation matches behaviour.
