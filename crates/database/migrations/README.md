# Database migrations

SQLx migrations for the local SQLite database. **No migrations exist yet.**

Conventions (see `.claude/rules/05-database.md`):

- Create with `sqlx migrate add -r <description>` → reversible `<timestamp>_<description>.up.sql` / `.down.sql` pairs.
- Never edit a migration that has been merged to `main`; add a new one.
- Every migration runs inside a transaction and keeps `PRAGMA foreign_keys = ON` semantics.
- No file contents are ever stored — metadata only.
