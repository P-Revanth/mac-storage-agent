---
paths:
  - "crates/database/**"
  - "**/*.sql"
---

# Database rules (SQLite + SQLx)

No schema exists yet. These rules apply from the first migration.

## Conventions
- SQLite via SQLx with the `sqlite` and `migrate` features; prefer compile-checked queries
  (`query!`/`query_as!`) with offline metadata (`.sqlx/`) committed so CI builds without a DB.
- All SQL lives in `macagent-database`, grouped by aggregate (`scans`, `findings`,
  `recommendations`, `plans`, `audit_log`). No SQL strings elsewhere.
- Only `macagent-api` uses this crate. Engine crates receive and return domain types.
- Database file under `~/Library/Application Support/MacStorageAgent/`, permissions `0600`,
  directory `0700`. Path is configurable for tests (always a temp dir in tests).

## Migrations and schema versioning
- Reversible migrations in `crates/database/migrations/` created with `sqlx migrate add -r`.
- Never edit a merged migration; add a new one. Migrations run at startup inside a transaction.
- Refuse to open a database whose schema is newer than the binary understands.

## Integrity
- `PRAGMA foreign_keys = ON` on every connection; `journal_mode = WAL`; sensible `busy_timeout`.
- Multi-row writes use a transaction. Cleanup audit records are written in the same
  transaction as the state change they describe, and are append-only (no UPDATE/DELETE).
- Use `INTEGER` byte counts (i64) and UTC unix timestamps; store paths as bytes/text
  losslessly (macOS paths may not be valid UTF-8 in edge cases — decide and document).

## Data retention and privacy
- Store metadata only: paths, sizes, timestamps, identity, hashes. **Never file contents.**
- Old scans are pruned by a documented retention policy (configurable). Audit log retention is
  longer and explicit.
- Provide a way to delete all local data (`macagent` command, planned).
