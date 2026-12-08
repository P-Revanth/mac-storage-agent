# System Overview

> **Status:** Milestone 1 (repository and engineering foundation). The crate
> boundaries, CLI grammar and quality infrastructure exist. No scanning,
> analysis, recommendation or cleanup logic is implemented yet. Every section
> below marks what is **implemented** and what is **planned**.

## Purpose

Mac Storage Agent is a local-first macOS storage intelligence and cleanup tool.
It helps people understand where their disk space went, finds files and
development artifacts that are likely unnecessary, explains *why* each one is a
candidate, and reclaims space only after explicit approval — Trash-first.

## Architectural style

The system is a **modular monolith** written in Rust (see
[ADR 0001](../adr/0001-modular-monolith.md)): one Cargo workspace, one process,
many crates with strict dependency rules. A test checks the dependencies each
crate declares, as Cargo parses them (see [Dependency rules](crate-responsibilities.md#dependency-rules)
for what the test does and does not cover). There are no services,
no daemons and no network calls.

Two interfaces share **one engine** (see [ADR 0002](../adr/0002-shared-rust-core.md)):

| Interface | Technology | Status |
|---|---|---|
| CLI (`macagent`) | Clap; Ratatui for the interactive TUI | Grammar implemented; every command returns "not implemented" (exit code 3) |
| Desktop app | Tauri 2 + React + TypeScript + Tailwind CSS | Planned (milestone 8); `apps/desktop` is not a workspace member yet |

## High-level structure

```mermaid
flowchart TB
    subgraph Interfaces
        CLI["apps/cli<br/>macagent-cli (binary: macagent)"]
        DESK["apps/desktop<br/>Tauri 2 + React (planned)"]
    end

    API["crates/api<br/>macagent-api<br/>(application service facade)"]

    subgraph Engine
        SCAN[macagent-scanner]
        ANA[macagent-analyzers]
        CLS[macagent-classifier]
        REC[macagent-recommendation]
        SAFE[macagent-safety]
        CLEAN[macagent-cleanup]
        DB[macagent-database]
        INT[macagent-integrations]
    end

    CORE["crates/core<br/>macagent-core<br/>(shared domain types)"]

    CLI --> API
    DESK -. "typed Tauri commands (planned)" .-> API
    API --> SCAN & ANA & CLS & REC & SAFE & CLEAN & DB & INT
    ANA --> INT
    CLEAN --> SAFE
    CLEAN --> INT
    SCAN & ANA & CLS & REC & SAFE & CLEAN & DB & INT --> CORE
```

The diagram shows **allowed** dependency directions. Today only `macagent-cli →
macagent-api` is declared in a manifest; other edges are added when a crate first
uses another (Cargo warns about unused dependencies). The full allowed matrix is
documented in [crate-responsibilities.md](crate-responsibilities.md) and checked
by `tests/integration/architecture.rs` for declared Cargo dependencies only.

## Shared Rust engine

All behaviour lives in `crates/`. The interfaces are thin:

- **CLI** parses arguments, calls `macagent-api`, and renders the result as
  human-readable text or stable JSON (`--format json`). It contains no
  filesystem scanning, classification, safety or cleanup logic.
- **Desktop** (planned) exposes `macagent-api` use cases as typed Tauri
  commands. The React frontend renders state and collects user decisions; it
  has no direct filesystem or shell access and implements no business logic.

`macagent-api` is the single entry point into the engine. It orchestrates the
pipeline, owns async orchestration (Tokio, planned) and progress reporting, and
is the only crate that talks to the persistence layer on behalf of interfaces.

## Data flow (summary)

```text
Filesystem discovery → Analysis → Classification → Recommendation
  → Safety validation → Cleanup planning → User approval → Execution → Verification
```

Each arrow is a crate boundary with a typed hand-off. Discovery through
recommendation is strictly read-only. Only the cleanup crate mutates the
filesystem, and only with a plan the safety crate validated and the user
approved. Details: [data-flow.md](data-flow.md).

## Module responsibilities (summary)

| Crate | One-line responsibility | Status |
|---|---|---|
| `macagent-core` | Shared domain types; no I/O | `RiskLevel` implemented |
| `macagent-scanner` | Read-only filesystem discovery | Planned (M2) |
| `macagent-integrations` | Read-only adapters for Docker, Xcode, Homebrew, package managers | Planned (M4) |
| `macagent-analyzers` | Turn scan entries into findings with evidence | Planned (M3–M4) |
| `macagent-classifier` | Deterministic category and risk assignment | Planned (M5) |
| `macagent-recommendation` | Explainable, ranked recommendations | Planned (M5) |
| `macagent-safety` | Independent validation; constructs validated plans | Planned (M6) |
| `macagent-cleanup` | Executes validated, approved plans (Trash-first) | Planned (M6) |
| `macagent-database` | SQLite persistence via SQLx; audit log | Planned (M2+) |
| `macagent-api` | Use-case facade for CLI and desktop | `ENGINE_VERSION` only |

## Dependency boundaries (summary)

- `macagent-core` depends on no workspace crate.
- Nothing under `crates/` depends on `macagent-api` or on an interface.
- Only `macagent-cleanup` may mutate the filesystem, and it depends on
  `macagent-safety` so it can only accept a safety-validated plan type.
- Database access goes through `macagent-database`, reached via `macagent-api`.
- Interfaces depend on `macagent-api` (and `macagent-core` for shared types) only.

## Cross-cutting principles

- **Local-first and private** — no network, no telemetry, metadata stays on the
  Mac ([ADR 0003](../adr/0003-local-first-architecture.md),
  [privacy model](../security/privacy-model.md)).
- **Safety first** — read-only by default, explicit approval, Trash-first,
  audit log ([safety model](../security/safety-model.md)).
- **Deterministic and explainable** — the same input yields the same
  recommendations, each backed by evidence.
- **Extensible analyzers** — new analyzers plug in without touching scanning,
  safety or cleanup.

## Repository layout

| Path | Contents |
|---|---|
| `apps/cli` | `macagent` binary: command grammar, output rendering, TUI module (planned) |
| `apps/desktop` | Desktop app documentation; Tauri scaffold arrives in milestone 8 |
| `crates/*` | Engine crates listed above |
| `config/` | Draft configuration schemas (not yet loaded by code) |
| `tests/` | Workspace-level tests (`macagent-integration-tests`), fixtures, future safety/performance suites |
| `docs/` | Architecture, security, engineering, product docs and ADRs |
| `.claude/` | Claude Code rules, agents, commands and settings |
