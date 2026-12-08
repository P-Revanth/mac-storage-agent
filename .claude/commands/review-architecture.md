---
description: Review recent changes against CLAUDE.md, architecture rules, crate boundaries and dependency direction
argument-hint: "[git range or path, default: changes vs main]"
---

Review the architecture of recent changes. Scope: `$ARGUMENTS` if given (a git range such as
`main..HEAD` or a path); otherwise the working tree and branch changes relative to `main`
(`git diff main...HEAD` plus uncommitted and untracked files). If there is no `main` yet,
review uncommitted changes.

The **rust-architect** agent has no shell, so collect its inputs first: the diff for the scope
(`git diff` / `git status`), and, if any `Cargo.toml` changed, `cargo tree -d` and
`cargo metadata --format-version 1 --no-deps`. Delegate the review to the **rust-architect**
agent, giving it the exact scope and that output. Ask it to check:

- Compliance with `CLAUDE.md` sections B (principles), C (dependency rules), D–E.
- `.claude/rules/02-architecture.md`: crate boundaries, dependency direction against `ALLOWED`
  in `tests/integration/architecture.rs`, shared types placed in `macagent-core`.
- Business logic leaking into `apps/` (CLI or desktop).
- New dependencies: necessary, declared at workspace level, consistent with the chosen stack.
- Maintainability: module size, public API surface, documentation.
- Whether an ADR is required, and whether docs (`docs/architecture/`) still match the code.

Then run `cargo test -p macagent-integration-tests --test integration` to confirm the
architecture test still passes, and report its real result.

Present findings by severity with `file:line`. Do not apply fixes unless asked.
