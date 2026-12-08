# Safety Model

> **Status:** Specification. No cleanup code exists yet; nothing in this
> repository deletes, moves or modifies user files. `macagent-safety` and
> `macagent-cleanup` (milestone 6) must implement this model, and the safety
> test suite (`tests/safety/`) must prove it. Today, only `RiskLevel` in
> `macagent-core` is implemented.

## Goals

1. Never remove anything the user did not explicitly approve.
2. Never remove anything protected, regardless of who asks (user, rule, UI or AI).
3. Prefer recoverable operations (Trash) over irreversible ones.
4. Re-validate at execution time; never trust earlier pipeline stages.
5. Record every action so the user can see what happened and recover.

## Defence in depth

| Layer | Mechanism |
|---|---|
| Architecture | Only `macagent-cleanup` may mutate the filesystem. This is a design and review rule; no test can see a `std::fs` call. `tests/integration/architecture.rs` checks declared Cargo dependencies (`cargo metadata --no-deps`): scanner, analyzers, classifier and recommendation cannot declare a dependency on `macagent-cleanup` or `macagent-safety`. It does not prove what an allowed dependency does at runtime. Open gap: analyzers may depend on `macagent-integrations`, which is planned to hold tool cleanup entry points, so that path must be closed before those entry points exist. |
| Type system | `macagent-cleanup` accepts only a validated-plan type that only `macagent-safety` can construct. |
| Validation | `macagent-safety` independently re-reads metadata and re-applies every rule. |
| Approval | The user approves a specific plan, identified by its hash. |
| Execution | Identity re-checked per item; Trash-first; stop on first anomaly. |
| Audit | Every action is logged locally before and after it runs. |

## Risk classifications

Implemented as `macagent_core::RiskLevel`, ordered least to most risky. The lowercase
identifier in parentheses is `RiskLevel::as_str()`, used in `config/cleanup_rules.toml`,
JSON output and the database. The examples match the draft rules in `config/cleanup_rules.toml`.

| Level | Meaning | Examples | Cleanup |
|---|---|---|---|
| `Safe` (`safe`) | Regenerated automatically by its owning tool | `__pycache__`, npm cache, Homebrew download cache | Proposable; Trash by default (tool cleanup only once "Tool-managed storage" below is specified) |
| `Low` (`low`) | Regenerable at a cost (re-download, rebuild) | Xcode DerivedData, other build output | Proposable; Trash by default |
| `Medium` (`medium`) | May contain user state, or restoring it needs user action | `node_modules` of a stale project, old installers in Downloads, app caches with state, Docker volumes | Proposable only with per-item review |
| `High` (`high`) | Likely user data or hard to recover | Large documents, duplicate originals, iOS device backups | Shown for information; selection requires explicit per-item confirmation |
| `Protected` (`protected`) | Must never be cleaned | See below | Never proposable; `may_be_proposed_for_cleanup()` is `false`; the safety engine rejects any plan containing it |

A risk level assigned upstream is an input to safety validation, never
authorization.

## Protected paths

Protected paths are never proposed and never accepted in a plan. The list will
live in `config/exclusions.toml` (draft) with a built-in, non-overridable
baseline compiled into `macagent-safety`. User configuration may **add**
protected paths, never remove baseline entries.

Baseline (initial; extended by tests and review):

| Path | Reason |
|---|---|
| `/System`, `/bin`, `/sbin`, `/usr` (including `/usr/local`, where Intel Homebrew installs; nothing there is cleaned) | Operating system; SIP-protected |
| `/private/var/db`, `/Library/Apple` | System databases and Apple components |
| `/Applications` (all app bundles) | Installed applications; app removal is a separate explicit flow, never generic cleanup |
| `~/Library/Keychains` | Credentials |
| `~/Library/Mobile Documents` | iCloud Drive (may contain dataless placeholders) |
| `~/Library/Mail`, `~/Library/Messages` | User communications |
| Any `*.photoslibrary` bundle (draft config: `[[protected_bundle]]`) | Photos libraries |
| `~/.ssh`, `~/.gnupg` | Keys |
| Time Machine: HFS+ `Backups.backupdb`, `/Volumes/.timemachine`; APFS backup volumes identified by volume role at runtime (planned, milestone 6) | Backups |
| Docker's virtual disk (`Docker.raw`) and other tool-managed stores | Managed only through the tool (see below) |

## Path validation

Before a path can enter a validated plan, `macagent-safety` must:

1. Require an absolute path; reject empty paths, `..` components, NUL bytes
   and non-normalised forms rather than normalising them silently.
2. Resolve the canonical path and require that it equals the scanned path; any
   difference (a symlink in an ancestor) is a rejection.
3. Require the path to be inside an allowed root (scan roots) and outside every
   protected path, checked on the canonical path with component-wise prefix
   matching (`/Users/a/Library` does not match `/Users/a/LibraryX`).
4. Use `lstat` semantics: the target itself must not be a symlink unless the
   action is "remove this symlink", and symlinks are never followed.
5. Confirm identity matches the scan: device + inode, file type, size and mtime.
6. Refuse volume roots, the home directory itself and any ancestor of a
   protected path.
7. Flag hard-linked files (link count > 1): removing one link frees no space.
8. Detect dataless/iCloud placeholder files and exclude them: "removing" them
   may trigger downloads or delete the cloud copy.

## Cleanup authorization

1. Recommendations are advice. A user (or a future assistant) selects items.
2. `macagent-safety` validates the selection and produces a validated plan or
   reasons for rejection.
3. The plan is shown in full (every path, action and size) and persisted.
4. The user approves that plan; the approval is bound to the plan's hash.
5. `macagent-cleanup` refuses a plan without a matching approval.
6. `--non-interactive` never implies approval: destructive commands fail.

There is no autonomous or scheduled deletion. AI components, if added later,
can only propose selections; they go through steps 2–5 like anything else.

## Trash-first operations

- Default action: move to the user's Trash using the macOS file-management API,
  so Finder's "Put Back" works.
- Permanent deletion is a separate mode requiring a second, explicit
  confirmation and recorded as irreversible in the audit log.
- Tool-managed storage (Docker images, containers, volumes and build cache;
  simulators; package-manager caches) is reclaimed only through the owning tool,
  via `macagent-integrations`: the `docker` CLI, `xcrun simctl`. Never delete
  files inside `Docker.raw` or other managed stores, and never truncate those
  files. See "Tool-managed storage" below: no tool cleanup exists until that
  model is complete.
- Never use `rm -rf`, shell strings, or `std::fs::remove_dir_all` on user data.

## Tool-managed storage

**Status: open.** Tool actions (Docker, `xcrun simctl`, Homebrew, package
managers) have no validation model yet: no per-item target list, no pinned
executable, working directory, environment or Docker context, and no
protected-path or identity check equivalent to file targets. No tool cleanup
rule exists in `config/cleanup_rules.toml` until this section is complete and
accepted in an ADR.

Earlier drafts proposed `docker image prune --all --force`,
`brew cleanup --prune=all` and `npm cache clean --force`. They were removed
because each acts on a whole scope, beyond any list the user can approve:
`docker image prune --all` removes every image without a container in the
active context (including locally built images that may not be reproducible);
`brew cleanup` also deletes old installed versions from the Cellar, so it is
not a cache-only operation; `npm cache clean --force` empties whichever cache
the active npm configuration selects.

Requirements for any future tool action:

1. **Exact targets.** The plan lists the specific resources affected (image
   IDs, simulator UDIDs, cache files), never a scope such as "all unused
   images".
2. **Estimate.** Each item carries an estimate of reclaimable space, labelled
   as an estimate (shared layers, clones and snapshots make it approximate).
3. **Explicit approval** of that exact list, as for file targets.
4. **No broad destructive flags or scope-wide commands** (`--all`, `--force`,
   `--prune=all`, `system prune`, `image prune`, `builder prune`).
5. **Re-validation** of every target immediately before execution (it still
   exists, is still the same resource, and is still unused where that matters).
6. **Unused is not unwanted.** "Unused", "dangling" or "old" is evidence shown
   to the user, never proof that the user does not want the resource.

## Audit logging

Every action writes to the local `macagent-database` audit log:

- Before: plan id and hash, action, path, expected identity, estimated size, time.
- After: outcome (moved to Trash / tool command succeeded / skipped / failed),
  error, Trash location where known, measured space change.

The log is metadata only, local only, and readable via `macagent history`.

## Failure recovery

- **Stop on first anomaly:** identity mismatch, permission error or unexpected
  file type stops the plan; completed actions remain logged.
- **Recoverability:** Trash moves are recoverable through Finder until the Trash
  is emptied; the audit log shows exactly what moved and from where.
- **Partial runs:** a re-run re-validates from scratch; it never resumes a stale
  plan.
- **Crashes:** the "before" audit record exists for any action that may have
  started, so the user can reconcile.
- **Tool commands:** results of tool-native cleanup are recorded verbatim in
  structured form; these are generally not recoverable and are labelled so at
  approval time.

## APFS storage-accounting limitations

Reclaimable space is an **estimate**. APFS clones share blocks between files,
local snapshots keep deleted blocks alive, purgeable space is managed by macOS,
and hard links share data. Moving to the Trash frees nothing until the Trash is
emptied. The product reports estimates as estimates and measures actual
reclaimed space after execution.

## Threat scenarios

| Threat | Example | Mitigation |
|---|---|---|
| Symlink swap (TOCTOU) | Between scan and execution, a cache directory is replaced by a symlink to `~/Documents` | Canonical path must equal scanned path; `lstat`; identity re-check immediately before the action; operations do not follow symlinks |
| Path traversal | A rule or input yields `~/Library/Caches/../../Documents` | Reject `..` and non-normalised paths; component-wise allowed-root and protected-path checks on canonical paths |
| Malicious or broken config | `cleanup_rules.toml` edited to target `~/` | Built-in protected baseline cannot be overridden; config can only add protections; rules are validated; safety re-checks every path |
| Stale scan | Plan built from a week-old scan; files changed since | Identity (device + inode, size, mtime) must match; mismatch rejects the item |
| Compromised frontend / IPC | Desktop UI or a Tauri command call submits arbitrary paths | Frontend has no filesystem or shell access; Tauri commands accept plan ids, not raw paths, for execution; the backend re-validates everything |
| AI suggestion bypass | A future assistant proposes deleting a protected or unscanned path | AI output is a selection only; it passes through safety validation and user approval; no API executes without both |
| Hard links | Deleting one link of a multi-link file reports space that is not freed | Link count recorded; flagged; no space credited |
| iCloud placeholders / dataless files | Touching a dataless file triggers a download, or deleting it removes the cloud copy | iCloud Drive protected; dataless files detected and excluded |
| SIP / TCC | Attempting system paths or protected app data fails or prompts | Never attempt to bypass SIP or TCC; system paths protected; missing Full Disk Access reported by `macagent doctor`, not worked around |
| Docker virtual disk | Deleting `Docker.raw` destroys every image, container and volume | Docker storage managed only through the `docker` CLI |

## Verification

Each rule above needs a regression test in `tests/safety/` that builds a
throwaway tree with `tempfile` and asserts **rejection**. Tests never touch real
user directories. See [testing strategy](../engineering/testing-strategy.md).
