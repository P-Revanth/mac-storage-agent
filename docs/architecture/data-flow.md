# Data Flow

> **Status:** Design. None of the stages below are implemented yet; the crate
> boundaries they cross exist. This document is the contract each stage will be
> built against.

## Pipeline

```mermaid
flowchart LR
    A[1. Filesystem discovery<br/>scanner] --> B[2. Analysis<br/>analyzers]
    B --> C[3. Classification<br/>classifier]
    C --> D[4. Recommendation<br/>recommendation]
    D --> E[5. Safety validation<br/>safety]
    E --> F[6. Cleanup planning<br/>api + safety]
    F --> G[7. User approval<br/>CLI / desktop]
    G --> H[8. Execution<br/>cleanup]
    H --> I[9. Verification<br/>cleanup + scanner]
    H --> L[(Audit log<br/>database)]
```

Stages 1–4 are **read-only**. Stages 5–7 produce and confirm a plan without
touching any file. Only stage 8 mutates the filesystem.

`macagent-api` orchestrates every stage and persists intermediate results via
`macagent-database`. Interfaces only start use cases and render results.

## Stages

### 1. Filesystem discovery — `macagent-scanner`

| | |
|---|---|
| Input | Scan roots (from the user or `config/default.toml`), exclusions (`config/exclusions.toml`) |
| Output | Scan entries: path, file type, logical size, allocated size, timestamps, identity (device + inode), link count, permission errors |
| Side effects | None. Read-only. |

Symlinks are recorded, not followed. Skipped roots are not entered; protected
roots may be measured for reporting but every entry under them is marked
protected. Errors such as `EPERM` (no Full Disk Access) become entries, not
crashes. Tool-managed storage (Docker, simulators) is measured in stage 2 via
`macagent-integrations`, not by walking its files.

### 2. Analysis — `macagent-analyzers`

| | |
|---|---|
| Input | Scan entries; read-only tool queries via `macagent-integrations` |
| Output | Findings: what an item is (e.g. "Xcode DerivedData for project X"), size, and evidence (path pattern, marker files, last-used time, tool output) |
| Side effects | None. |

Analyzers are independent and side-effect free. Staleness is evidence, never a
decision.

### 3. Classification — `macagent-classifier`

| | |
|---|---|
| Input | Findings; rules from `config/cleanup_rules.toml`; protected paths |
| Output | Findings with a category, a `RiskLevel` and the matched rule id |
| Side effects | None. |

Deterministic. A protected path is always `RiskLevel::Protected`.

### 4. Recommendation — `macagent-recommendation`

| | |
|---|---|
| Input | Classified findings |
| Output | Ranked recommendations: estimated reclaimable space, risk, recoverability, human-readable reason, evidence |
| Side effects | None. |

Reclaimable space is labelled an estimate when APFS clones, snapshots, hard
links or purgeable space make it uncertain.

### 5. Safety validation — `macagent-safety`

| | |
|---|---|
| Input | The items a user (or a future assistant) wants to clean |
| Output | Either a validated plan (a type only `macagent-safety` can construct) or a list of rejections with reasons |
| Side effects | None. Reads metadata only. |

Validation is independent of stages 1–4: it re-reads metadata and re-applies
protected-path, allowed-root, symlink and identity rules. Upstream risk levels
are inputs, not authorization. See the [safety model](../security/safety-model.md).

### 6. Cleanup planning — `macagent-api` with `macagent-safety`

The validated plan lists every action (Trash move, tool-native command, or
explicitly requested permanent delete), the expected identity of each target,
and the estimated space. It gets a content hash so approval can be bound to
exactly this plan. It is persisted before approval.

### 7. User approval — interface

The CLI (interactive confirmation; `--non-interactive` fails instead of
prompting) or the desktop app shows the full plan and records an explicit
approval of **that plan's hash**. Any change to the plan invalidates approval.

### 8. Execution — `macagent-cleanup`

| | |
|---|---|
| Input | Validated plan + matching approval |
| Output | Per-action results |
| Side effects | Moves items to the Trash by default; runs tool-native commands for tool-managed storage. Writes one audit record per action. |

Immediately before each action, identity (device + inode, size, mtime) is
re-checked. Execution stops at the first unexpected condition. No shell
commands, no `rm -rf`.

### 9. Verification — `macagent-cleanup`, `macagent-scanner`

Confirms each target is gone from its original location (and present in the
Trash where applicable), measures free space before and after, and records the
outcome in the audit log. Reported space reclaimed is the measured change, not
the estimate.

## Data at rest

Everything persisted is metadata in the local SQLite database: scan summaries,
findings, recommendations, plans, approvals and the audit log. No file contents
are stored. See the [privacy model](../security/privacy-model.md).
