# Privacy Model

> **Status:** Policy in force from milestone 1. The current code makes no
> network requests and stores no data. This document binds all future work.

## Principle

Filesystem metadata is sensitive. Paths reveal project names, clients, employers,
health or legal matters, and installed software. Mac Storage Agent therefore
processes and stores everything **on the user's Mac** and sends nothing
anywhere by default ([ADR 0003](../adr/0003-local-first-architecture.md)).

## Commitments

1. **No network by default.** The engine makes no network requests. Any future
   network feature (for example update checks) must be opt-in, documented, and
   send no filesystem metadata.
2. **No telemetry.** No analytics, crash reporting or usage tracking. If ever
   proposed, it requires an ADR, explicit opt-in, and a documented payload.
3. **No uploading filesystem metadata.** Paths, sizes, names, hashes and scan
   results never leave the machine unless the user explicitly exports them.
4. **No credential collection.** The application never asks for, reads or
   stores passwords, tokens or keys. It does not read keychains or `~/.ssh`.
5. **Metadata, not contents.** The database stores paths, sizes, timestamps,
   identities and hashes. File contents are read only to compute hashes (for
   duplicate detection) and are never stored.
6. **Least privilege.** The app works without Full Disk Access and reports what
   it could not see. Requesting broader access is the user's choice, explained
   in `macagent doctor` and the desktop UI.
7. **AI integration (future)** may not send filesystem metadata off-device
   without explicit, per-use consent and an ADR. It never bypasses safety
   validation.

## Data inventory (planned)

| Data | Where | Why | Retention |
|---|---|---|---|
| Scan summaries and entries | Local SQLite | Analysis, history, diffing | Configurable; old scans pruned |
| Findings and recommendations | Local SQLite | Explanations, history | Tied to scan retention |
| Cleanup plans, approvals | Local SQLite | Authorization and audit | Kept with audit log |
| Audit log | Local SQLite | Recovery and accountability | Kept until the user deletes it |
| Logs | stderr (CLI); local file only if enabled | Debugging | Not persisted by default |
| Exports (`macagent report`, `--format json`) | Where the user writes them | User-requested | User-controlled |

## Local database handling

- Stored in the user's Application Support directory with user-only file
  permissions (`0600`; directory `0700`).
- Never committed to the repository (`.gitignore` excludes `*.db`, `*.sqlite`).
- Removable at any time; deleting it loses history but affects no files.

## Logging

Logs default to warnings only on stderr. Paths may appear in debug logs; logs are
not written to disk unless the user asks. Logs never contain file contents or
credentials.

## Dependencies

Third-party crates and npm packages are reviewed for network behaviour and
audited (`cargo audit` in CI). A dependency that phones home is rejected.
