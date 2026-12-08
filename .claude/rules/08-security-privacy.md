---
paths:
  - "crates/**"
  - "apps/**"
  - "config/**"
  - "Cargo.toml"
  - "Cargo.lock"
  - ".github/workflows/**"
---

# Security and privacy rules

Full models: `docs/security/safety-model.md`, `docs/security/privacy-model.md`.

## Local-first
- The engine works fully offline. No network calls in engine crates. Any future network
  feature (update check, optional AI) is opt-in, off by default, and needs an ADR.
- No accounts, no servers, no cloud sync.

## Telemetry and data
- No telemetry, analytics or crash upload. Ever by default; opt-in only with an ADR.
- Never upload or transmit filesystem metadata (paths, names, sizes) by default.
- Never collect, read or store credentials, tokens, keychain items, browser data or file
  contents. Paths of secret-bearing locations (`~/.ssh`, keychains) are protected, not analysed.
- Logs must not contain file contents; avoid logging full paths at `info` and above.

## Local database
- Owner-only permissions (`0600` file, `0700` directory). Metadata only. User can delete it all.

## Input validation
- Treat config files, CLI args, IPC payloads, external tool output and scanned file names as
  untrusted. Validate and bound sizes. File names can contain any byte except `/` and NUL.
- External processes: absolute or PATH-resolved executable, explicit argv, no shell, timeouts,
  bounded output capture.

## Least privilege
- Never request root or `sudo`. Never disable or work around SIP, TCC or Gatekeeper.
- Full Disk Access is requested explicitly with an explanation; features degrade gracefully
  without it.
- Desktop capabilities grant only specific commands; no generic fs/shell to the webview.
- CI workflows use `permissions: contents: read` unless more is required and justified.

## Dependencies
- `cargo audit` in CI; fix or document every advisory. Review new dependencies for maintenance,
  `unsafe` usage, build scripts and transitive weight.
- Never commit secrets. `.env*`, keys, local DBs are gitignored.
