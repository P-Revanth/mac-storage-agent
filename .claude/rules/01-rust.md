---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust implementation rules

## Idioms
- Write idiomatic, edition-2024 Rust. Prefer iterators, pattern matching, `let … else`,
  newtypes for domain values (sizes, ids, paths that have been validated).
- Make invalid states unrepresentable: e.g. a validated cleanup plan is a distinct type that
  only `macagent-safety` can construct.
- `#[must_use]` on pure functions and on types whose results must not be ignored.

## Error handling
- Libraries: one typed error enum per crate (or per module when large). Add `thiserror` to the
  workspace when the first error type is written. No `Box<dyn Error>` or `String` errors in
  public APIs. `anyhow` is not used in library crates.
- Binaries may wrap errors for display, but map them to the documented exit codes.
- No `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!` in non-test code. If an invariant
  truly cannot fail, restructure so the type system proves it.
- Errors carry context (which path, which operation) but never file *contents*.

## Ownership and borrowing
- Take `&Path`/`&str`/slices in parameters; return owned values. Clone only with reason.
- Avoid `Rc<RefCell<…>>` designs; prefer ownership flowing through the pipeline.

## Modules
- One responsibility per module. Split files that pass ~400 lines.
- `pub` only what other crates need; use `pub(crate)` otherwise (`unreachable_pub` is on).
- No new workspace crate without updating `tests/integration/architecture.rs`, the crate docs,
  and an ADR if it changes dependency direction.

## Async and parallelism
- Filesystem traversal and hashing are CPU/IO-bound sync work: use Rayon, not Tokio.
- Tokio lives at the orchestration edge (`macagent-api`, desktop). Engine crates expose sync
  APIs unless they do genuinely async I/O. Never block inside an async task — use
  `spawn_blocking`.
- Shared state across threads must be `Send + Sync` by construction; no `unsafe impl`.

## Dependencies
- Add to root `[workspace.dependencies]`, reference with `{ workspace = true }`, only when
  used (cargo warns on unused). Minimal feature sets (`default-features = false` when sensible).
- No new crate that duplicates the chosen stack (CLAUDE.md §A) without an ADR.

## Documentation
- Every public item has a doc comment (`missing_docs` is on). Crate roots document purpose,
  responsibilities, must-nots and dependencies.

## Before finishing
- `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `cargo check --workspace`. Fix warnings; do not `#[allow]` them
  away. A justified exception uses `#[expect(lint, reason = "…")]`. Sole standing exception:
  integration-test crates may use a crate-level `#![allow(clippy::unwrap_used,
  clippy::expect_used, clippy::panic, reason = "…")]` for test helpers.
