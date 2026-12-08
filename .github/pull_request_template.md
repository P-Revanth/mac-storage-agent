## Summary

<!-- What does this PR do and why? Link related issues (e.g. Closes #123). -->

## Changes made

<!-- Bullet list of the concrete changes, grouped by crate or area. -->

-

## Architectural impact

<!-- Does this change crate boundaries, dependency direction, public APIs or the tech stack?
     If yes, link the ADR in docs/adr/. Write "None" if not applicable. -->

## Security considerations

<!-- Filesystem access, deletion, paths, symlinks, permissions, external commands, data leaving the machine. -->

- [ ] This PR touches filesystem traversal, path handling, safety validation, cleanup or external tool integrations, and has been reviewed against `docs/security/safety-model.md` and `.claude/rules/03-filesystem-safety.md`.
- [ ] No new network access, telemetry or upload of filesystem metadata.
- [ ] No secrets, credentials, local databases or machine-specific configuration committed.

## Tests performed

<!-- Which tests were added or updated? What did you run manually? -->

## Documentation updated

<!-- Docs, rustdoc, CHANGELOG, README. Write "None needed" with a reason if nothing changed. -->

## Potential breaking changes

<!-- CLI flags or output, JSON schema, exit codes, config keys, database schema, public Rust APIs. -->

## Checklist

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo check --workspace`
- [ ] Commits follow Conventional Commits
- [ ] `CHANGELOG.md` updated for user-visible changes
