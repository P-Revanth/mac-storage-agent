# Product Scope

> **Status:** No user-facing functionality is implemented yet. This document
> defines what version 1 (V1) will and will not do.

## Problem

macOS shows storage in coarse categories ("System Data", "Developer",
"Documents") that do not explain *what* is using space or *whether it is safe
to remove*. Developers accumulate gigabytes of regenerable artifacts —
dependency folders, build caches, simulators, container images — scattered
across their disk. Existing cleaners are often opaque about what they delete
and why.

## Product

Mac Storage Agent is a local-first macOS application that:

1. Shows where storage goes.
2. Identifies likely-unnecessary files and stale development artifacts.
3. Explains every recommendation with evidence.
4. Reclaims space only with explicit approval, Trash-first.

## Users

| Group | Typical needs |
|---|---|
| General Mac users | Large files and folders, application caches, hidden files, Downloads and old installers, duplicate files, application leftovers, a clear storage breakdown |
| Developers | Node.js dependencies and npm / pnpm / Yarn caches, Python virtual environments and caches, Docker images / containers / volumes, Xcode DerivedData / archives / simulators, Homebrew cache, Cargo / Go / Gradle / Maven caches |

## Platforms

- macOS on Apple silicon and Intel; APFS volumes are the primary target.
- Minimum macOS version: to be decided with the scanner milestone (recorded in
  an ADR).

## V1 scope

| Area | Included in V1 |
|---|---|
| Scanning | Read-only scan of chosen roots (default: home directory), respecting exclusions and protected paths; reports what could not be read |
| General analysis | Large items, hidden items, Downloads and installers, duplicates (BLAKE3), application caches, application leftovers |
| Developer analysis | Node.js, Python, Docker (via `docker` CLI), Xcode, Homebrew, Cargo, Go, Gradle, Maven |
| Classification | Deterministic, rule-based category and risk level |
| Recommendations | Ranked, explainable, with estimated reclaimable space |
| Cleanup | Validated plan, explicit approval, Trash-first; tool-native cleanup for tool-managed storage; audit log |
| History | Past scans and cleanup audit log |
| Reports | Human and JSON storage reports |
| CLI | All commands (`scan`, `analyze`, `inspect`, `recommend`, `clean`, `history`, `report`, `config`, `doctor`), JSON output, non-interactive mode, interactive TUI |
| Desktop | Tauri app with storage overview, recommendations, plan review and approval, history |

## Explicitly deferred (not in V1)

| Feature | Reason |
|---|---|
| AI-assisted recommendations | Determinism and explainability first; any AI must pass the same safety validation and needs an ADR |
| Background monitoring / daemons | Scope and privacy; on-demand use first |
| Automatic or scheduled cleanup | Conflicts with explicit-approval principle |
| Cloud sync, accounts, telemetry | Local-first ([ADR 0003](../adr/0003-local-first-architecture.md)) |
| Cleaning system areas (SIP-protected, System Data internals, APFS snapshots) | Unsafe; reported for information only |
| Application uninstaller | Separate product surface; leftovers are reported only |
| Secure erase / shredding | Not meaningful on APFS/SSDs; out of scope |
| Non-macOS platforms | Focus |
| Mac App Store distribution | Sandbox constraints; revisit after beta |

## Non-negotiable product principles

- Nothing is deleted without explicit approval of a specific plan.
- Every recommendation explains why.
- Reclaimable space is labelled as an estimate when it is one.
- No data leaves the Mac.
