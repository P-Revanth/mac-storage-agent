---
paths:
  - "crates/scanner/**"
  - "crates/analyzers/**"
  - "crates/safety/**"
  - "crates/cleanup/**"
  - "crates/integrations/**"
  - "crates/api/**"
  - "tests/**"
  - "config/**"
  - "apps/desktop/capabilities/**"
---

# Filesystem safety rules — CRITICAL

These rules protect user data. When in doubt, refuse the operation and report. A false
"not safe" costs the user a few megabytes; a false "safe" can cost them irreplaceable files.
Full model: `docs/security/safety-model.md`.

## Read-only by default
- Scanning, analysis, classification and recommendation never mutate the filesystem. No
  `create`, `write`, `rename`, `remove`, `set_permissions`, `set_times` outside `macagent-cleanup`
  (and test fixture setup inside temp dirs).
- Do not update access times deliberately; do not open files for writing to "check" them.

## Symlinks
- Never follow symlinks during traversal by default. Use `symlink_metadata`, not `metadata`,
  to classify an entry. Report symlinks as symlinks, sized as the link itself.
- Never delete *through* a symlink. If any component of a target path is a symlink at execution
  time, reject the target.

## Path validation and traversal protection
- Canonicalize targets and require they remain inside an allowed root after canonicalization.
- Reject `..` components, empty paths, relative paths, and paths with NUL bytes.
- Compare paths component-wise (`Path::starts_with`), never by string prefix.
- macOS filesystems are usually case-insensitive: compare protected paths case-insensitively.
- Resolve `~` from the OS at runtime; never hardcode `/Users/<name>`.

## Protected paths
- Protected paths (`config/exclusions.toml` + compiled-in defaults that config cannot remove)
  are never proposed and always rejected by safety, regardless of risk level or user selection.
  Config may *add* protections; it may not remove built-in ones.

## File identity and TOCTOU
- Record identity at scan time: device id + inode, file type, size, mtime (and ctime).
- Re-verify identity immediately before each mutation. Any mismatch → skip that item, record
  it in the audit log, and do not "fix up" the plan.
- Accept that a race window remains; minimise it (validate → act per item, not validate all →
  act all) and prefer operations on already-opened handles where the platform allows.
- Hard links: deleting one link does not free space; report it, do not count it as reclaimable.

## Permissions and macOS security
- Missing Full Disk Access / TCC denials (`EPERM`, `EACCES`) are expected data, not errors to
  work around. Never request root, never use `sudo`, never modify SIP-protected locations.
- Never touch files inside other apps' sandbox containers except via documented cleanup rules.

## APFS accounting
- Logical size ≠ freed space: clones, snapshots (Time Machine local snapshots), sparse files,
  compression and purgeable space all affect it. Report reclaimable space as an estimate and
  say why. Use allocated size (`st_blocks * 512`) alongside logical size.
- iCloud "dataless" placeholder files occupy almost no space; never treat them as large.

## Deletion
- Trash-first: move to the user's Trash via the macOS API (e.g. `NSFileManager trashItemAtURL`
  through a vetted binding). Permanent deletion is a separate mode requiring a second explicit
  confirmation and is off by default.
- Only `macagent-cleanup` deletes, and only with a safety-validated plan the user approved.
- No `rm -rf`, no `std::process::Command("rm")`, no shell, no `remove_dir_all` on user paths.
  Removing a directory tree is a reviewed, per-entry, identity-checked operation.
- Every action (attempted, succeeded, skipped, failed) is written to the cleanup audit log.

## Tool-managed storage
Tool actions have no validation model yet (`docs/security/safety-model.md`, "Tool-managed
storage"). Until one exists, no tool cleanup command is implemented or added to
`config/cleanup_rules.toml`. When it is, every tool action must:
- name exactly the resources it affects (image IDs, simulator UDIDs, cache files), never a
  whole scope; estimate the reclaimable space; be approved by the user as that exact list;
- avoid broad destructive flags and scope-wide commands: no `--all`, `--force`, `--prune=all`,
  `docker system|image|builder prune`, `brew cleanup`, `npm cache clean --force`;
- re-validate every target immediately before execution;
- treat "unused" or "dangling" as evidence, never as proof the user does not want it.

Per tool:
- Docker: only through the Docker CLI/API via `macagent-integrations`, per resource
  (e.g. `docker image rm <id>`), with the Docker context pinned and shown to the user.
  Never read, resize, or delete `Docker.raw` / `Docker.qcow2`.
- Xcode simulators: `xcrun simctl delete <udid>`, not deleting the simulator directories.
- Homebrew: the measured download cache (`brew --cache`) only; never the Cellar or installed
  versions. `brew cleanup` is not a cache-only command (it also removes old installed
  versions) and is not used.

## Tests
- Every test that touches the filesystem works inside a `tempfile::TempDir`. Never point a test
  at `$HOME`, `/`, `/Users`, or any real user path — even read-only scanner tests.
