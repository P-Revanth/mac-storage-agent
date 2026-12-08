---
description: Focused filesystem and cleanup safety review (destructive ops, paths, symlinks, identity, permissions, confirmation, recovery)
argument-hint: "[path or git range, default: all safety-relevant code changed vs main]"
---

Run a focused safety review of filesystem and cleanup-related code.

Scope: `$ARGUMENTS` if given; otherwise every changed file (vs `main`, plus uncommitted and
untracked) under `crates/scanner`, `crates/analyzers`, `crates/safety`, `crates/cleanup`,
`crates/integrations`, `crates/api`, `apps/`, `config/` and `tests/`. If nothing in scope
changed, review those crates in full.

First, locate every potentially mutating call in scope, e.g. search for: `remove_file`,
`remove_dir`, `remove_dir_all`, `rename`, `fs::write`, `File::create`, `OpenOptions`,
`set_permissions`, `set_len`, `Command::new`, `trash`, `follow_links`, `canonicalize`,
`metadata(` (vs `symlink_metadata`). Include the list in the hand-off.

Delegate to the **filesystem-safety-reviewer** agent with the scope and that list. It must
report on:

- Destructive behaviour and whether it is reachable without a validated, approved plan.
- Unsafe paths: traversal, canonicalization, string-prefix comparisons, case/unicode issues.
- Symlink vulnerabilities, including swaps between scan and execution.
- Missing file identity validation (device, inode, size, mtime) before mutation.
- Permission/TCC/SIP handling.
- Missing or bypassable user confirmation (including `--non-interactive`).
- Recovery limitations: Trash vs permanent, audit logging, partial failure, interruption.

Relay its findings verbatim in severity order with `file:line`, and its final verdict.
Do not modify code in this command.
