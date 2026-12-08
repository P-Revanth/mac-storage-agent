# Safety tests

**No tests yet** — this suite starts with the safety engine (roadmap milestone 6).

Purpose: prove that cleanup can never touch what it must not. Each test builds a
throwaway directory tree with `tempfile` and asserts that the safety engine
**rejects** the plan. Required scenarios (see `docs/security/safety-model.md`):

- Protected paths (`/System`, `~/Library/Keychains`, iCloud Drive, Photos library, …).
- Symlink redirection (target swapped for a symlink to a protected path between scan and execution).
- Path traversal (`..`, non-canonical paths, paths outside allowed roots).
- File identity change (device/inode, size or mtime differ from scan).
- Plans not approved by the user, or approved plans modified after approval.
- Docker `Docker.raw` and other tool-managed files.

Rules: never point a test at a real user directory; every test owns its temp dir.
When the first test exists, add a `[[test]] name = "safety"` target in `tests/Cargo.toml`.
