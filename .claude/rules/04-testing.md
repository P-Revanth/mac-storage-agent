---
paths:
  - "tests/**"
  - "apps/*/tests/**"
  - "crates/*/tests/**"
---

# Testing rules

Strategy: `docs/engineering/testing-strategy.md`.

## Layers
- **Unit tests:** `#[cfg(test)] mod tests` beside the code. Required for any non-trivial logic.
- **Crate integration tests:** `crates/<name>/tests/` for a crate's public API.
- **CLI contract tests:** `apps/cli/tests/` run the real `macagent` binary
  (`env!("CARGO_BIN_EXE_macagent")`) and assert output, JSON shape and exit codes.
- **Workspace tests:** `tests/` (package `macagent-integration-tests`): cross-crate flows,
  architecture rules (`tests/integration/architecture.rs`), safety suite, performance suite.

## Filesystem fixtures
- Build trees at test time in a `tempfile::TempDir` using helpers in `tests/support/`.
  Never commit large or binary fixtures; never include real usernames or paths.
- Cover: deep nesting, wide directories, unicode/NFD names, names with spaces/newlines,
  symlinks (to file, dir, dangling, loops, pointing outside root), hard links, permission-denied
  directories, empty files, sparse files, package bundles (`.app`, `.photoslibrary`).

## Cleanup safety tests (mandatory before any cleanup code merges)
- Every safety rule in `docs/security/safety-model.md` has at least one test proving the unsafe
  case is **rejected**: protected paths, traversal, symlink swap between scan and execution,
  identity change, unapproved/modified plans, tool-managed files.
- Regression test for every safety bug, named after what it prevents.

## Isolation and determinism
- Tests must not depend on the host machine's files, network, locale, time zone or order.
- No `sleep`-based timing. Inject clocks where time matters.
- No destructive testing against real user directories, ever — including "read-only" scans of
  `$HOME`.

## Performance tests
- Synthetic trees generated at test time; `#[ignore]` by default; run explicitly. Assert
  generous bounds to catch regressions, not micro-benchmarks.

## Hygiene
- Test names describe behaviour (`rejects_symlink_swapped_after_scan`).
- `unwrap`/`expect` are fine in tests. Assertions include a message with the failing input.
- Don't delete or weaken a failing test to make CI green; fix the cause or ask.
