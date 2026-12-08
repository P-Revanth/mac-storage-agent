# 0002. Shared Rust core for CLI and desktop

- **Status:** Accepted
- **Date:** 2026-12-08

## Context

The product ships a terminal interface (`macagent`, Clap + Ratatui) and a
desktop application (Tauri 2 + React + TypeScript). Users must get the same
findings, recommendations and — above all — the same safety guarantees in both.

## Problem

Where does business logic live so that both interfaces behave identically and
safety rules are implemented exactly once?

## Considered options

1. **Shared Rust engine** behind a single facade crate (`macagent-api`) used by
   both interfaces.
2. **Desktop calls the CLI** as a subprocess and parses its JSON output.
3. **Separate implementations:** desktop logic in TypeScript, CLI logic in Rust.

## Decision

Option 1. All behaviour lives in `crates/`. `macagent-api` is the only entry
point for interfaces. The CLI renders `macagent-api` results; the desktop's
Tauri commands wrap `macagent-api` use cases with typed inputs and outputs, and
the React frontend only renders state and collects user decisions.

Rules: the CLI contains no scanning, classification, safety or cleanup logic;
the frontend contains no business logic and has no direct filesystem or shell
access.

## Consequences

- One implementation of scanning, recommendations and safety; one test suite.
- Behaviour parity between interfaces by construction.
- `macagent-api` types must be serializable and stable enough for both the CLI
  JSON contract and Tauri IPC.
- The desktop app links the engine directly (Tauri's Rust side), so engine
  changes require rebuilding the app.
- Interfaces stay thin, which keeps them easy to test and replace.

## Alternatives rejected

- **Desktop calls the CLI:** couples the UI to text/JSON parsing and process
  management, complicates progress reporting and cancellation, and widens the
  attack surface (subprocess arguments built from UI input).
- **Separate implementations:** duplicates logic and, critically, safety rules;
  divergence between interfaces would be a safety risk.
