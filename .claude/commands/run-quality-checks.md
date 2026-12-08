---
description: Run fmt, clippy, tests and workspace check (plus frontend checks once initialized) and report results honestly
---

Run the project quality gate from the repository root, in this order, and continue past
failures so every result is reported:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo check --workspace`
5. Frontend: only if `apps/desktop/frontend/package.json` exists, run its typecheck, lint
   and test scripts (as `scripts/check.sh` does), plus `build` if defined in that `package.json`. Otherwise report "frontend not
   initialized — skipped".

(`scripts/check.sh` runs steps 1–5 except the frontend build, and stops at the first failure.)

Report a table: check | result (pass/fail/skipped) | key output. For failures, quote the
relevant compiler/test output and name the file:line.

Rules:
- Report failures honestly. Never claim a check passed without running it.
- Do not "fix" failures by adding `#[allow]`, `#[ignore]`, `--no-verify`, lowering lint levels,
  editing CI, or deleting tests. Do not apply any fix unless the user asks; propose fixes instead.
$ARGUMENTS
