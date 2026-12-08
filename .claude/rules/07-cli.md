---
paths:
  - "apps/cli/**"
---

# CLI rules (Clap)

## Grammar
- Clap derive. One module per subcommand in `apps/cli/src/commands/`, each with its `Args`
  struct and a `run` that returns an `Outcome` (never prints directly).
- Subcommands are verbs/nouns users can predict: `scan`, `analyze`, `inspect`, `recommend`,
  `clean`, `history`, `report`, `config`, `doctor`. Add new ones sparingly; never rename
  existing ones without a deprecation period.
- Global flags: `--format human|json`, `--non-interactive`, `-v/--verbose`.
- `Cli::command().debug_assert()` test must keep passing.

## Output
- Results to stdout; logs and diagnostics to stderr (tracing writes to stderr).
- `--format json` emits exactly one JSON document on stdout. Its fields are a stable contract:
  add fields freely, never rename/remove without a major version. Test it in `apps/cli/tests/`.
- Human output: concise, aligned, sizes in human units (decimal GB as Finder shows, state
  which), colour only when stderr/stdout is a TTY and `NO_COLOR` is unset.
- Error messages say what failed, on which path, and what the user can do (e.g. grant Full
  Disk Access).

## Exit codes (stable — append only)
`0` success · `1` runtime failure · `2` usage error (Clap) · `3` not implemented.
Defined in `apps/cli/src/output/mod.rs`. New codes need a doc + test update.

## Interaction and destructive operations
- Destructive commands show the full plan (items, sizes, Trash vs permanent) and require an
  explicit interactive confirmation typed by the user.
- `--non-interactive`: never prompt; any operation needing confirmation fails with a clear
  error. There is no `--yes` that skips approval of a cleanup plan in V1.
- Ctrl-C during cleanup stops after the current item and writes the audit log.

## Boundaries
- The CLI calls `macagent-api` only. No `walkdir`, `std::fs` traversal, deletion or SQL here.
- The Ratatui TUI (`src/tui/`) is a view over the same api; it never deletes on a keypress.
