---
paths:
  - "**/*.md"
  - "docs/**"
---

# Documentation rules

- **Honesty first:** clearly mark what is implemented vs planned. Never invent features,
  benchmarks, screenshots, badges, releases or test results.
- Docs change in the same PR as the code they describe.

## README.md
Product intro, problem, status, planned features (labelled), use cases, architecture summary,
stack, structure, setup, build/test, roadmap link, safety & privacy principles, contributing link.

## Architecture docs (`docs/architecture/`)
Per subsystem: purpose, responsibilities, inputs/outputs, dependencies, public interfaces,
error handling, testing strategy, security considerations. Keep crate docs (`//!`) and
`crate-responsibilities.md` consistent.

## API docs
Rustdoc on every public item: what it does, errors it returns, panics (should be none),
safety-relevant behaviour. Examples as doctests where useful.

## ADRs (`docs/adr/`)
`NNNN-kebab-title.md`, sequential, never renumbered. Sections: Status, Context, Problem,
Considered options, Decision, Consequences, Alternatives rejected. Superseded ADRs stay, marked
"Superseded by NNNN". Use `/create-adr`.

## CHANGELOG.md
Keep a Changelog format, `[Unreleased]` at top, grouped Added/Changed/Deprecated/Removed/
Fixed/Security. User-visible changes only.

## Feature specifications (`docs/product/`)
Before a non-trivial feature: problem, users, scope, non-goals, UX (CLI + desktop), safety
implications, acceptance criteria, open questions.

## Style
Plain, precise English. Short sections, tables for comparisons, fenced code with language tags.
Relative links to repo files. No marketing language.
