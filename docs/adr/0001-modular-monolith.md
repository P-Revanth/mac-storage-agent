# 0001. Modular monolith architecture

- **Status:** Accepted
- **Date:** 2026-12-08

## Context

Mac Storage Agent scans, analyses and cleans files on a single Mac. It has two
interfaces (CLI and desktop) and distinct concerns — discovery, analysis,
classification, recommendation, safety validation, execution and persistence —
with very different risk profiles. Only one of those concerns (execution) may
change the filesystem, and it must be easy to audit in isolation.

## Problem

How should the system be structured so concerns stay separated and the
destructive path stays small and auditable, without unnecessary operational
complexity?

## Considered options

1. **Single crate** with modules for each concern.
2. **Modular monolith:** one Cargo workspace, one crate per concern, strict
   dependency rules, one process.
3. **Multiple processes / services:** for example a privileged helper or
   background daemon plus clients over IPC.

## Decision

Option 2. The engine is a Cargo workspace of `macagent-*` crates
(`core`, `scanner`, `integrations`, `analyzers`, `classifier`,
`recommendation`, `safety`, `cleanup`, `database`, `api`) used by
`apps/cli` and, later, `apps/desktop`, all in one process.

Allowed dependency directions are defined in
`docs/architecture/crate-responsibilities.md` and checked by
`tests/integration/architecture.rs` against the dependency declarations Cargo
parses from each crate's manifest (`cargo metadata --no-deps`). Crates declare
an allowed dependency only when they use it.

## Consequences

- The compiler lets a crate use only the crates it declares, and visibility
  (`pub(crate)`) hides internals. The architecture test checks the declared
  dependencies against the matrix. Neither proves what code does at runtime
  with an allowed dependency or with `std` (for example filesystem mutation);
  that remains a review rule.
- The destructive path (`macagent-cleanup`) has no Cargo dependency path from
  the scanner, classifier or recommendation crates, which simplifies safety
  review. Analyzers may depend on `macagent-integrations`, so tool cleanup
  entry points must not be placed there without revisiting this boundary.
- No IPC, service discovery or deployment overhead; one binary per interface.
- Incremental compilation and per-crate testing are faster than a single crate.
- More manifests to maintain; cross-cutting changes touch several crates.
- If a privileged helper is ever required, it becomes a new ADR rather than a
  default.

## Alternatives rejected

- **Single crate:** module privacy alone cannot stop a read-only module from
  calling deletion code; boundaries would erode silently.
- **Multiple processes / services:** adds IPC attack surface, a background
  process (deferred by product scope) and operational complexity with no
  benefit for a single-user local tool.
