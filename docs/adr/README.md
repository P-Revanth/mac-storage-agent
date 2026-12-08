# Architecture Decision Records

An ADR records a significant architectural decision: its context, the options
considered, the decision, and its consequences. ADRs are immutable once
accepted; a later ADR can supersede an earlier one.

## Index

| ADR | Title | Status |
|---|---|---|
| [0001](0001-modular-monolith.md) | Modular monolith architecture | Accepted |
| [0002](0002-shared-rust-core.md) | Shared Rust core for CLI and desktop | Accepted |
| [0003](0003-local-first-architecture.md) | Local-first architecture | Accepted |

## When an ADR is required

- Changing the crate dependency matrix (`tests/integration/architecture.rs`).
- Adding, removing or splitting a crate or application.
- Replacing a technology in the agreed stack, or adding a significant dependency.
- Changing the safety model, privacy model or data storage approach.
- Introducing network access, AI integration, background processes or `unsafe` code.

## How to add one

1. Copy [`0000-template.md`](0000-template.md) to `NNNN-short-title.md` using
   the next free number.
2. Fill in every section; status starts as **Proposed**.
3. Open a PR (`docs(adr): propose NNNN short title`). The `/create-adr` Claude
   Code command can draft it.
4. On merge, set status to **Accepted** and add it to the index above.
5. To reverse a decision, write a new ADR and mark the old one
   **Superseded by NNNN**.
