---
paths:
  - "**/Cargo.toml"
  - "crates/**"
  - "apps/**"
  - "docs/architecture/**"
  - "docs/adr/**"
---

# Architecture rules

## Modular monolith
One process, one Cargo workspace, crates as modules with enforced boundaries. No
microservices, no IPC between engine parts, no plugin loading at runtime.

## Crate boundaries and dependency direction
Allowed edges (source of truth: `ALLOWED` in `tests/integration/architecture.rs`):

| Crate | May depend on |
|-------|---------------|
| core | — |
| scanner, classifier, recommendation, safety, database, integrations | core |
| analyzers | core, integrations |
| cleanup | core, safety, integrations |
| api | all engine crates |
| cli (and later desktop) | api, core |

- Dependencies point toward `core`. Nothing in `crates/` depends on `api` or an interface.
- Shared types used by two or more crates go in `core`. Do not create cross-edges to share a type.
- Persistence goes through `database`, orchestrated by `api`. Engine crates do not hold
  database handles.

## Shared core services
- `macagent-api` is the single facade for both interfaces. If the CLI and desktop both need
  something beyond rendering, it belongs in `api` or below.
- Interfaces own only: argument/IPC parsing, presentation, user confirmation prompts.

## Separation of concerns (pipeline)
scanner (facts) → analyzers (interpretation + evidence) → classifier (category + risk) →
recommendation (advice) → safety (independent validation) → cleanup (execution) →
verification + audit. A stage never performs a later stage's job.

## Interface independence
Engine types are presentation-agnostic: no terminal colours, no React concepts, no Tauri types
below `api`. Serialization derives (`serde`) are allowed on types crossing the api boundary.

## ADRs required for
Adding/removing/merging crates, changing allowed edges, replacing a stack technology, adding a
network capability, changing the safety model, or any change to persistence format guarantees.
Use `/create-adr`; files go in `docs/adr/NNNN-title.md`.
