# 0003. Local-first architecture

- **Status:** Accepted
- **Date:** 2026-12-08

## Context

The application reads metadata for every file it can see: paths, names, sizes,
timestamps and, for duplicates, content hashes. This metadata reveals projects,
clients, employers and personal matters. Users must be able to trust a tool
that can also remove files.

## Problem

Where should data be processed and stored, and what — if anything — may leave
the machine?

## Considered options

1. **Local-first:** all processing and storage on the Mac; no network by
   default; no telemetry.
2. **Hybrid:** local scanning with optional cloud analysis or recommendation
   services.
3. **Cloud-backed:** upload scan results for server-side analysis, history and
   cross-device views.

## Decision

Option 1. The engine makes no network requests. Data is stored in a local
SQLite database (via `macagent-database`) with user-only permissions. There is
no telemetry. Exports happen only when the user requests them
(`macagent report`, `--format json`).

Any future feature that needs the network (update checks, AI assistance) must be
opt-in, must not send filesystem metadata without explicit per-use consent, and
requires its own ADR. Details: `docs/security/privacy-model.md`.

## Consequences

- Strong privacy guarantee that is easy to state and verify.
- Works offline; no accounts, servers or operating costs.
- Recommendation rules must be deterministic and ship with the app
  (`config/cleanup_rules.toml`); updates arrive with app releases.
- No usage analytics: product decisions rely on issues and direct feedback.
- No cross-device history.

## Alternatives rejected

- **Hybrid:** even optional uploads of path metadata create privacy risk and
  complicate the trust model; the analysis needed is achievable locally.
- **Cloud-backed:** unacceptable privacy cost, requires accounts and
  infrastructure, and contradicts the product's positioning.
