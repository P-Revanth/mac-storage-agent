# Contributing to Mac Storage Agent

Thank you for your interest in contributing. This project changes how people manage files on their own machines, so correctness and safety take priority over speed. Please read this guide before opening a pull request.

## Development setup

1. Install [rustup](https://rustup.rs). The pinned toolchain in `rust-toolchain.toml` (Rust 1.100.1, with `rustfmt` and `clippy`) installs automatically on the first `cargo` command.
2. Clone and build:

   ```bash
   git clone https://github.com/P-Revanth/mac-storage-agent.git
   cd mac-storage-agent
   cargo build
   scripts/check.sh
   ```

3. Read [CLAUDE.md](CLAUDE.md), [docs/architecture/system-overview.md](docs/architecture/system-overview.md) and [docs/security/safety-model.md](docs/security/safety-model.md) before changing engine code.

## Branch naming

Branch from `main` using `<type>/<short-kebab-description>`:

| Prefix | Use |
|---|---|
| `feat/` | New functionality |
| `fix/` | Bug fixes |
| `docs/` | Documentation only |
| `test/` | Tests only |
| `refactor/` | Behaviour-preserving restructuring |
| `chore/` | Tooling, CI, dependencies |

Examples: `feat/scanner-directory-walk`, `fix/cleanup-identity-check`.

## Commit conventions

Use [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<scope>): <summary>`.

- **Types:** `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `chore`, `ci`, `build`.
- **Scopes:** `core`, `scanner`, `analyzers`, `classifier`, `recommendation`, `safety`, `cleanup`, `database`, `integrations`, `api`, `cli`, `desktop`, `docs`, `ci`, `claude`.
- Write the summary in the imperative mood, in lowercase, with no trailing period, and keep it to 72 characters or fewer.
- Mark breaking changes with `!` (for example `feat(api)!: ...`) and a `BREAKING CHANGE:` footer.

Examples:

```text
feat(scanner): implement directory traversal
fix(cleanup): validate file identity before execution
test(safety): add protected path regression tests
docs(architecture): document analyzer boundaries
```

Keep each commit to one logical change.

## Code formatting and linting

Every change must pass these checks without warnings:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Do not silence a lint with `#[allow(...)]` unless you have a documented reason. Prefer `#[expect(lint, reason = "...")]` so that the suppression fails once it is no longer needed. (Integration-test crates may allow `unwrap`/`expect`/`panic` at crate level for test helpers.) See [docs/engineering/coding-standards.md](docs/engineering/coding-standards.md).

## Testing requirements

```bash
cargo test --workspace
cargo check --workspace
```

- Add unit tests for non-trivial logic, next to the code.
- Add cross-crate tests under `tests/`.
- Filesystem tests must run inside temporary directories (`tempfile`). **Never** point a test at real user directories.
- Any change to safety or cleanup code needs regression tests showing that unsafe plans are rejected.
- `tests/integration/architecture.rs` checks the dependencies each crate declares, as parsed by Cargo (`cargo metadata --no-deps`), against the allowed directions. It validates declared boundaries only; it cannot see what code does with an allowed dependency or with `std` at runtime. If it fails, fix the dependency rather than the test, unless an accepted ADR changes the architecture.

See [docs/engineering/testing-strategy.md](docs/engineering/testing-strategy.md).

## Pull request requirements

- Fill in every section of the [pull request template](.github/pull_request_template.md).
- CI must be green (format, Clippy, tests, check). The security audit must not report new advisories.
- Keep each PR to one logical unit and avoid unrelated refactors.
- **Safety-sensitive changes** to the scanner, safety, cleanup, integrations, or anything that touches paths, symlinks, permissions or deletion need an explicit filesystem-safety review against [docs/security/safety-model.md](docs/security/safety-model.md) and `.claude/rules/03-filesystem-safety.md`. Flag them in the PR.
- Explain any new dependency: why it is needed, why this crate and what its maintenance and security status is.

## Architecture changes

Changes to crate boundaries, dependency direction, the technology stack or the safety model need an **Architecture Decision Record** in [docs/adr/](docs/adr/) before or alongside the code. Use the next number and the format of the existing ADRs: Context, Problem, Considered options, Decision, Consequences, Alternatives rejected.

## Documentation expectations

- Update documentation in the same PR as the behaviour change.
- Public Rust items need doc comments, and the workspace warns on `missing_docs`.
- A significant subsystem needs documentation covering its purpose, responsibilities, inputs and outputs, dependencies, public interfaces, error handling, testing strategy and security considerations.
- Add a line to the `[Unreleased]` section of [CHANGELOG.md](CHANGELOG.md) for user-visible changes.
- Keep the README honest: never describe planned features as implemented.

## Reporting security issues

Do not open public issues for vulnerabilities. See [SECURITY.md](SECURITY.md).
