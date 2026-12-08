# Testing Strategy

> **Status:** The test layout and the first tests exist. Current tests:
> `RiskLevel` unit tests (`crates/core`), CLI unit tests and black-box binary
> tests (`apps/cli`), and architecture-boundary tests
> (`tests/integration/architecture.rs`). Safety and performance suites start
> with milestones 6 and 2.

## Principles

1. **Never touch real user data.** Tests build throwaway trees under a temp
   directory (`tempfile`, added with the first filesystem test). No test reads
   or writes `$HOME`, `~/Library` or any real user path.
2. **Isolation.** Each test owns its directory and state; tests run in parallel
   and in any order.
3. **Determinism.** No dependence on wall-clock timing, machine contents or
   network. Timestamps are set explicitly on fixtures.
4. **Safety tests assert rejection.** For every safety rule, a test proves the
   unsafe case is refused.
5. **A bug fix ships with a regression test.**
6. **Honest reporting.** A task is not done until tests were run and their
   real output reported.

## Test layers

| Layer | Location | Scope |
|---|---|---|
| Unit | `#[cfg(test)] mod tests` beside the code | Pure logic: rule matching, risk ordering, path normalisation, formatting |
| Crate integration | `crates/<crate>/tests/`, `apps/cli/tests/` | A crate's public API, or the `macagent` binary as a black box |
| Workspace integration | `tests/integration/` (package `macagent-integration-tests`) | Cross-crate pipelines and repository invariants (architecture) |
| Safety | `tests/safety/` | Adversarial filesystem scenarios against safety and cleanup |
| Performance | `tests/performance/` | Scan throughput and memory on large synthetic trees; `#[ignore]` by default |
| Fixtures | `tests/fixtures/`, `tests/support/` | Small static inputs; fixture builders shared across suites |

## Existing tests

- `crates/core/src/risk.rs` — ordering, identifier uniqueness, `Protected`
  never proposable.
- `apps/cli/src/commands/mod.rs` — clap definition is valid
  (`Command::debug_assert`).
- `apps/cli/src/output/mod.rs` — JSON field names are stable; exit code 3.
- `apps/cli/tests/cli.rs` — `--help` lists all subcommands; `--version`; each
  subcommand exits 3 with a message on stderr; `--format json` emits one
  parseable document; invalid usage exits 2.
- `tests/integration/architecture.rs` — reads each member's declared
  dependencies from `cargo metadata --no-deps --offline --locked` (no
  resolution, no downloads); every member has dependency rules and declares
  (normal, build or dev, any target) only allowed workspace crates; no path
  dependency leaves the workspace and no workspace crate name comes from a
  registry or git; the matrix is acyclic. `architecture/graph.rs` unit-tests
  the checker on hand-built graphs and metadata; `architecture/fixtures.rs`
  generates small workspaces under `CARGO_TARGET_TMPDIR` to prove that
  renamed, table-form, quoted, workspace-inherited, target-specific, optional,
  build and dev dependencies, glob-added members, out-of-workspace path
  dependencies and git copies of workspace crates are all detected.

## Filesystem fixtures (planned)

Builders in `tests/support/` will create realistic trees in a temp dir:

- Developer projects: `node_modules`, `.venv`, `target/`, Xcode DerivedData layout.
- Edge cases: symlink loops, symlinks to protected paths, hard links,
  unreadable directories (`chmod 000`), very long paths, non-UTF-8 names,
  names with spaces and newlines, deep nesting, empty directories, zero-byte
  and sparse files.
- Tool output samples (e.g. `docker system df` JSON) as static files in
  `tests/fixtures/`.

## Cleanup safety tests (milestone 6)

Required before any cleanup code merges — see `tests/safety/README.md` and the
[safety model](../security/safety-model.md):

- Protected paths rejected, including via symlinks and `..`.
- Symlink swap between validation and execution rejected.
- Identity change (inode, size, mtime) rejected.
- Paths outside allowed roots rejected.
- Unapproved plans and plans modified after approval rejected.
- Default action is a Trash move; nothing is permanently deleted without the
  explicit mode.
- Every executed action produces an audit record.

## Edge cases to cover across the engine

Permission denied; files that vanish mid-scan; files that grow mid-scan;
APFS clones and hard links (size accounting); iCloud dataless files; case
sensitivity differences between volumes; mounted network and external volumes;
Unicode normalisation (NFC vs NFD) of names.

## Running tests

```bash
cargo test --workspace                     # everything except ignored tests
cargo test -p macagent-cli                 # one package
cargo test -p macagent-integration-tests   # workspace-level tests
```

The full quality gate (also run by CI and `/run-quality-checks`):

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
```

## Coverage

Coverage is reviewed, not gated by a percentage. Safety and cleanup code must
have a test for every rejection path; reviewers (and the `test-engineer` and
`filesystem-safety-reviewer` agents) check this explicitly.
