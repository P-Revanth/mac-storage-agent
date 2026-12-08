# Security Policy

Mac Storage Agent analyses, and will eventually clean up, files on users' machines. We treat vulnerabilities that could cause unintended data loss, privacy leaks or privilege misuse as critical.

## Reporting a vulnerability

**Do not report vulnerabilities in public issues, discussions or pull requests.**

Report privately through GitHub's private vulnerability reporting:

1. Go to <https://github.com/P-Revanth/mac-storage-agent/security/advisories/new>.
2. Describe the issue, the affected component, the steps to reproduce and the impact.

If private reporting is unavailable for some reason, open a public issue that asks for a private contact channel **without including any vulnerability details**.

We will acknowledge receipt and keep you informed as the report is investigated and fixed. Please allow time for a fix before any public disclosure.

## Supported versions

No version has been released yet. The project is pre-alpha (milestone 1: foundation), and security fixes are applied to `main`.

| Version | Supported |
|---|---|
| `main` (unreleased) | Yes |

## Scope

The following are in scope:

- Any path by which cleanup could remove, move or modify data that the user did not approve, including protected-path bypass, symlink or path-traversal redirection, TOCTOU races between validation and execution, and file-identity spoofing.
- Bypass of the safety engine by any interface (CLI, TUI, desktop frontend) or by any future AI component.
- Leakage of filesystem metadata off the machine, or unexpected network activity.
- Command or argument injection in external tool integrations (Docker, Xcode, Homebrew, package managers).
- Tauri capability or IPC misconfiguration that gives the frontend filesystem or shell access.
- Vulnerable dependencies. These are also monitored by the `security-audit` workflow using RustSec.

The following are out of scope:

- Issues that require an attacker who already has full control of the user's account.
- Loss of data the user explicitly approved for cleanup and then emptied from the Trash.

## Safety design

The design intended to prevent destructive mistakes is documented in:

- [docs/security/safety-model.md](docs/security/safety-model.md): protected paths, risk levels, authorization, Trash-first cleanup, audit logging and threat scenarios.
- [docs/security/privacy-model.md](docs/security/privacy-model.md): local-first data handling.
- `.claude/rules/03-filesystem-safety.md` and `.claude/rules/08-security-privacy.md`: engineering rules.
