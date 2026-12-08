# CLAUDE.md — Mac Storage Agent Engineering Constitution

This file is loaded into every Claude Code session in this repository. It states the
non-negotiable rules. Detailed, path-scoped guidance lives in `.claude/rules/`; deeper
rationale lives in `docs/`. When this file and another document disagree, this file wins
until the disagreement is resolved in a PR.

## A. Project identity

**Mac Storage Agent** is a local-first macOS storage intelligence and cleanup tool. It helps
users understand what consumes their disk, find unnecessary files and stale development
artifacts, get explainable cleanup recommendations, and recover space **safely**.

- **Users:** general Mac users (large files, caches, downloads, installers, duplicates,
  app leftovers) and developers (node_modules, package-manager caches, Python venvs,
  Docker, Xcode DerivedData/simulators, Homebrew, Cargo/Go/Gradle/Maven caches).
- **Platform:** macOS only (Apple silicon and Intel). No Windows/Linux support is planned.
- **Interfaces:** `macagent` CLI (Clap + Ratatui) and a desktop app (Tauri 2 + React +
  TypeScript + Tailwind). Both use the **same Rust engine**.
- **Stack:** Rust (edition 2024, toolchain pinned in `rust-toolchain.toml`), Cargo workspace,
  Clap, Ratatui, Tauri 2, React + TS, Tailwind, SQLite via SQLx, Serde, Tokio, Rayon, WalkDir,
  BLAKE3, Tracing, `cargo test` + `tempfile`. Replacing any of these requires an ADR
  (`/create-adr`).
- **Status:** milestone 1 (foundation) only. No scanning, analysis, recommendation or
  cleanup is implemented. See `docs/product/roadmap.md`.

## B. Core architectural principles (non-negotiable)

1. **Modular monolith** — one workspace, many focused crates, one process. No services.
2. **Shared Rust core** — CLI and desktop call the same engine through `macagent-api`.
3. **Pipeline separation** — discovery, analysis, classification, recommendation, safety
   validation and execution are separate crates with one-way dependencies.
4. **Local-first** — everything runs on the user's Mac. No server, no account.
5. **Privacy-first** — filesystem metadata never leaves the machine by default. No telemetry.
6. **Deterministic recommendations** — same input, same output. Rules, not guesses.
7. **No destructive operation without explicit user approval** of the exact plan.
8. **Explainable** — every recommendation carries evidence (rule, size, timestamps, reason).
9. **Extensible analyzers** — new analyzers are added without touching unrelated ones.
10. **Interfaces are thin** — business logic never lives in the CLI or the frontend.

## C. Dependency rules

Crate graph (declared dependencies checked by `tests/integration/architecture.rs` via
`cargo metadata --no-deps`; it cannot see runtime behaviour; changing it needs an ADR):

```text
macagent-cli / desktop ──► macagent-api ──► scanner, analyzers, classifier, recommendation,
                                            safety, cleanup, database, integrations
analyzers ──► integrations          cleanup ──► safety, integrations
every crate ──► macagent-core       macagent-core ──► (nothing)
```

- The CLI must not contain filesystem scanning, classification, safety or cleanup logic.
- The desktop frontend must not implement business logic; it calls typed Tauri commands only.
- The scanner must not perform cleanup or modify anything. Scanning is read-only.
- Analyzers must not delete or modify files.
- The classifier must not execute actions.
- The recommendation engine must not execute cleanup or build executable plans.
- The safety engine independently re-validates every cleanup request; it trusts no upstream
  verdict (risk levels, UI state, AI output).
- The cleanup engine executes **only** safety-validated, user-approved plans.
- AI components (none exist; none are planned before V1) must never bypass safety validation.
- All database access goes through `macagent-database`; only `macagent-api` calls it.
- Nothing in `crates/` depends on `macagent-api`, the CLI, or the desktop app.

## D. Coding standards (Rust)

- Idiomatic Rust; clear, descriptive names; small, focused modules and functions.
- Explicit, typed error handling (`thiserror`-style enums in libraries when errors appear;
  no stringly-typed errors across crate boundaries). Propagate with `?`.
- No `unwrap()`/`expect()`/`panic!` in production code (clippy warns; CI denies). Tests may.
- Borrow rather than clone; clone only with a reason.
- No premature abstraction: introduce a trait when the second implementation exists.
- Document every public item (`missing_docs` is on). No `unsafe` (`forbid`).
- No hardcoded filesystem assumptions: resolve home and system paths at runtime; put
  environment-dependent values in constants or `config/`.
- Unit tests for any non-trivial logic. Keep files small (split at ~400 lines).

Details: `.claude/rules/01-rust.md`, `docs/engineering/coding-standards.md`.

## E. Dependency management

- Third-party dependencies are declared once in root `[workspace.dependencies]` and
  referenced with `{ workspace = true }`. Add a dependency only when code uses it.
- Avoid duplicate versions (`cargo tree -d`). Prefer mature, maintained crates.
- Explain every significant new dependency in the PR (why, alternatives, size, maintenance).
- `Cargo.lock` is committed. CI uses `--locked`. `cargo audit` runs in CI.
- Prefer a safe Rust API or a dedicated integration over spawning a shell. Never build shell
  command strings; spawn executables with explicit argument vectors.

## F. Documentation standards

Every significant subsystem documents: purpose, responsibilities, inputs/outputs,
dependencies, public interfaces, error handling, testing strategy, security considerations
(crate-level `//!` docs plus `docs/architecture/`). Docs must match the code — update them in
the same PR. Details: `.claude/rules/09-documentation.md`.

## G. Development workflow

For every task:

1. Inspect the existing code before modifying it.
2. Read the relevant architecture docs and rules.
3. For non-trivial work, write a short implementation plan first.
4. Implement one logical unit at a time.
5. `cargo fmt --all`
6. `cargo clippy --workspace --all-targets -- -D warnings`
7. `cargo test --workspace` (or the relevant `-p` subset while iterating, full suite at the end)
8. `cargo check --workspace`
9. Update documentation and `CHANGELOG.md`.
10. Summarize modified files and **actual** validation results.

`scripts/check.sh` or `/run-quality-checks` runs steps 5–8 (step 5 as `cargo fmt --all -- --check`). A task is not complete because
code was generated; it is complete when it compiles, passes checks, and is documented.
Never claim a check passed without running it. Never silence a lint or skip a test to get green.

Git: work on a branch, Conventional Commits (`feat(scanner): …`), never `git push --force`,
never rewrite `main`, never commit secrets, local databases or machine-specific config.
Push and open PRs only when the user asks.

## H. Scope discipline

Do not:

- Implement features that were not requested, or rewrite unrelated modules.
- Introduce abstractions, dependencies or crates "for later".
- Add AI/LLM integration, background monitoring, daemons, or launch agents.
- Implement any autonomous or unattended deletion.
- Bypass or work around macOS security (SIP, TCC/Full Disk Access, Gatekeeper, sandbox).
- Assume a path is safe to delete because of its name, location or a previous scan.
- Run destructive commands (`rm -rf`, `git clean -fdx`, `docker system prune`, …) against
  real user data — in code, in tests, or in your own shell.

If a request conflicts with these rules, stop and explain the conflict instead of choosing a
workaround.

## Where things are

| Need | Location |
|------|----------|
| Crate responsibilities | `docs/architecture/crate-responsibilities.md` |
| Pipeline / data flow | `docs/architecture/data-flow.md` |
| Safety model (read before touching scanner/safety/cleanup) | `docs/security/safety-model.md` |
| Privacy model | `docs/security/privacy-model.md` |
| Testing strategy | `docs/engineering/testing-strategy.md` |
| Scope and roadmap | `docs/product/` |
| Decisions | `docs/adr/` |
| Claude rules, agents, commands | `.claude/` (see `.claude/README.md`) |
| CLI exit codes and output contract | `apps/cli/src/output/mod.rs` |
