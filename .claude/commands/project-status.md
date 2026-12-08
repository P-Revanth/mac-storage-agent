---
description: Report architecture, implemented vs pending modules, build/test status, tech debt and the next task
---

Produce a factual status report of the Mac Storage Agent repository. Inspect; do not modify
any file.

1. **Architecture** — read `CLAUDE.md`, root `Cargo.toml` (workspace members) and
   `docs/architecture/crate-responsibilities.md`. Summarize the crate graph as it exists in the
   manifests, and note any drift from the documented allowed edges.
2. **Implemented vs pending** — for each workspace member, inspect `src/` and classify it as
   *implemented*, *partial* or *not implemented* (doc-only). Base this on code, not on docs.
   Include the desktop app (`apps/desktop/`) and whether it is a workspace member.
3. **Compilation** — run `cargo check --workspace --all-targets` and report the result.
4. **Tests** — run `cargo test --workspace` and report counts (passed/failed/ignored) per
   test binary that has tests.
5. **Technical debt** — search for `TODO`, `FIXME`, `#[expect(`, `#[allow(`, `unwrap()` /
   `expect(` outside tests, and doc-vs-code mismatches. List each with `file:line`.
6. **Roadmap position** — compare against `docs/product/roadmap.md`: current milestone, its
   exit criteria met/unmet.
7. **Next logical task** — one concrete, small next task with the crate(s) it touches.

Report only what you verified. If a command fails, show the relevant error output.
$ARGUMENTS
