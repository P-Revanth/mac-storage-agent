# Coding Standards

These standards apply to every change. They are enforced partly by tooling
(rustfmt, Clippy, workspace lints, CI) and partly by review. `CLAUDE.md` and
`.claude/rules/` carry the same rules for Claude Code.

## Toolchain and configuration

| Item | Setting |
|---|---|
| Toolchain | Pinned in `rust-toolchain.toml` (`1.100.1`, with rustfmt and Clippy) |
| Edition | 2024 (workspace-wide) |
| Formatting | `.rustfmt.toml` (stable options only, `max_width = 100`) |
| Lint configuration | `[workspace.lints]` in `Cargo.toml`; behaviour in `clippy.toml` |
| CI | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo check` |

### Workspace lints

| Lint | Level | Why |
|---|---|---|
| `unsafe_code` | forbid | No unsafe Rust. Any exception needs an ADR. |
| `missing_docs` | warn | Public APIs are documented. |
| `unreachable_pub` | warn | Visibility is as narrow as possible (`pub(crate)`). |
| `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic` | warn | Production code handles errors explicitly. Allowed in tests (`clippy.toml`). |
| `clippy::todo`, `clippy::unimplemented`, `clippy::dbg_macro` | warn | No placeholders or debug leftovers in merged code. |

CI runs Clippy with `-D warnings`, so every warning fails the build. Do not
silence a lint without a narrow `#[expect(..., reason = "...")]`; `expect`
(rather than `allow`) fails once the reason no longer applies. The one standing
exception: integration-test crates (`apps/cli/tests/`, `tests/integration/`) use a
crate-level `#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "...")]`
so test helpers can fail loudly.

## Rust conventions

- **Idiomatic Rust.** Follow the Rust API Guidelines. Prefer iterators,
  pattern matching and the type system over runtime checks.
- **Naming.** Descriptive names; no abbreviations beyond common ones (`id`,
  `len`, `cfg`). Types `UpperCamelCase`, functions and modules `snake_case`.
- **Small modules.** One concept per module. Split files that approach ~400
  lines. Functions stay focused (Clippy's `too_many_lines` threshold is 80;
  `too_many_arguments` is 6).
- **Errors.** Library crates return typed errors (one error enum per crate or
  subsystem, introduced with the first fallible API). No `unwrap()` /
  `expect()` / `panic!` in production code. Errors carry context (which path,
  which operation). Interfaces translate errors into messages and exit codes.
- **Ownership.** Borrow (`&Path`, `&str`, slices) in parameters; return owned
  data. Avoid `clone()` to satisfy the borrow checker without thinking. Use
  `Cow` only when it removes measurable copying.
- **No premature abstraction.** Introduce a trait when the second
  implementation appears (the analyzer trait arrives with the first analyzers).
- **Configuration over constants.** No hard-coded home directories, usernames
  or volume names. Derive locations from the environment or configuration.
  Use named constants for fixed values.
- **Async boundaries.** CPU-bound work (traversal, hashing) runs on Rayon;
  orchestration and I/O waits use Tokio, owned by `macagent-api`. Do not block
  inside async contexts.
- **Thread safety.** Prefer message passing and immutable data. Shared state
  needs a documented reason.
- **Shell commands.** Do not spawn processes when a Rust API exists. When a
  tool must be invoked, call the executable directly with explicit arguments
  from `macagent-integrations` — never a shell string.

## Documentation

- Every crate has a crate-level doc comment (purpose, responsibilities,
  must-nots, dependencies).
- Every public item has a doc comment describing behaviour, errors and panics.
- Significant subsystems document purpose, responsibilities, inputs and
  outputs, dependencies, public interfaces, error handling, testing strategy
  and security considerations.
- Architectural changes need an ADR in `docs/adr/`.

## Dependencies

- Declare third-party crates once in `[workspace.dependencies]`; members use
  `{ workspace = true }`.
- Add a dependency only when code uses it. The planned stack (Ratatui, Tokio,
  Rayon, WalkDir, BLAKE3, SQLx, tempfile, Tauri) is added crate by crate.
- Prefer mature, maintained crates. Explain significant additions in the PR.
- Do not replace a stack choice without an ADR.
- `Cargo.lock` is committed.
- Internal crate edges must be allowed by the matrix in
  `tests/integration/architecture.rs`.

## Frontend (milestone 8)

React + TypeScript (strict mode) + Tailwind CSS, feature-based layout, typed
Tauri command wrappers, no business logic and no direct filesystem or shell
access. Details: `.claude/rules/06-desktop-frontend.md`.

## Commits and reviews

Conventional Commits (`feat(scanner): ...`, `fix(cleanup): ...`). One logical
change per commit. Reviews check correctness, safety, architecture compliance,
tests and documentation. See `CONTRIBUTING.md`.
