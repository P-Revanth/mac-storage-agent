# Mac Storage Agent

Mac Storage Agent is a local-first macOS storage intelligence and cleanup tool. It is meant to help you understand where your disk space went, find files and development artifacts you no longer need, and recover space safely, with an explanation for every recommendation and nothing removed without your explicit approval.

It will ship with two interfaces built on one shared Rust engine:

- **`macagent`**: a command-line interface, with an interactive terminal UI planned.
- **Desktop app**: a native macOS app (Tauri 2 + React).

> **Implementation status: milestone 1 (repository and engineering foundation) is complete.**
> No scanning, analysis, recommendation or cleanup is implemented yet. The CLI defines its full command set, but every subcommand currently exits with code `3` and a "not implemented yet" message. Nothing in this repository reads your files for analysis or modifies them.

---

## The problem

macOS reports large, vague categories such as "System Data" and "Documents". It does not tell you how much of that is old Xcode DerivedData, forgotten `node_modules` folders, Docker images or installers sitting in Downloads. Cleanup tools that delete aggressively, explain little, or send data off the machine make that problem worse rather than better.

Mac Storage Agent aims to be the opposite: transparent, explainable, conservative by default and fully local.

## Planned features

Everything in this section is **planned, not implemented**. See the [roadmap](docs/product/roadmap.md) for the order of delivery.

**For all Mac users**

- Size breakdown of folders and files, including hidden ones.
- Large and old files, Downloads and leftover installers (`.dmg`, `.pkg`).
- Duplicate files (size grouping, then BLAKE3 content hashing).
- Application caches and leftovers from uninstalled apps.
- Clear explanations of macOS storage categories, including APFS snapshots and purgeable space.

**For developers**

- Node.js: `node_modules`, and npm, pnpm and Yarn caches.
- Python: virtual environments, `__pycache__` and pip caches.
- Docker: images, containers, volumes and build cache, managed through the Docker CLI and never by touching `Docker.raw`.
- Xcode: DerivedData, Archives, simulators and device support files.
- Homebrew, Cargo, Go, Gradle and Maven caches.

**Cleanup model**

- Recommendations are deterministic and come with evidence: which rule matched, the measured size, timestamps and the reason.
- An independent safety engine validates every cleanup plan.
- Items go to the Trash by default, and every action is written to an audit log.
- Nothing is cleaned automatically or in the background.

## Architecture overview

The project is a **modular monolith**: one Cargo workspace whose crates have strict dependency directions. A test (`tests/integration/architecture.rs`) checks every dependency each workspace crate declares on another, as Cargo parses it from the manifests (`cargo metadata --no-deps`), against the allowed matrix. It validates declared dependency boundaries only; it does not prove what code does with an allowed dependency at runtime. Both interfaces call the engine only through the `macagent-api` facade.

```text
   CLI (macagent)        Desktop (Tauri 2 + React)
          \                     /
           └──── macagent-api ─┘          ← use cases, orchestration
                      │
 scanner → analyzers → classifier → recommendation → safety → cleanup
                      │                                   ↑
                  database                          integrations
                      │
                    core                           ← shared domain types
```

The middle row shows how **data flows** through the pipeline, not crate dependencies: each engine crate depends only on `macagent-core` (plus analyzers → integrations, cleanup → safety and integrations), and only `macagent-api` depends on the engine crates. The allowed crate dependencies are listed in [CLAUDE.md](CLAUDE.md) §C and checked by `tests/integration/architecture.rs`.

Further reading:

- [System overview](docs/architecture/system-overview.md)
- [Crate responsibilities](docs/architecture/crate-responsibilities.md)
- [Data flow](docs/architecture/data-flow.md)
- [Architecture Decision Records](docs/adr/)

## Technology stack

| Layer | Technology | Status |
|---|---|---|
| Core engine | Rust (edition 2024), Cargo workspace | In use |
| CLI | Clap | In use |
| Logging | Tracing | In use |
| Serialization | Serde / serde_json | In use |
| Interactive terminal UI | Ratatui | Planned |
| Desktop | Tauri 2, React, TypeScript, Tailwind CSS | Planned |
| Database | SQLite via SQLx | Planned |
| Async / parallelism | Tokio, Rayon | Planned |
| Traversal / hashing | WalkDir, BLAKE3 | Planned |
| Testing | `cargo test`, `tempfile` | `cargo test` in use; `tempfile` planned |

Dependencies are added to the workspace only when a crate first uses them.

## Repository structure

```text
apps/
  cli/              macagent binary (commands/, output/, tui/)
  desktop/          Tauri desktop app (not scaffolded yet; see its README)
crates/
  core/             shared domain types (e.g. RiskLevel)
  scanner/          read-only filesystem discovery
  analyzers/        general, developer and macOS analyzers
  classifier/       deterministic categorisation and risk
  recommendation/   explainable recommendations
  safety/           independent validation of cleanup plans
  cleanup/          execution of approved plans (Trash-first)
  database/         SQLite persistence and migrations
  integrations/     Docker, Xcode, Homebrew and package-manager adapters
  api/              facade used by the CLI and the desktop app
config/             draft configuration files (not loaded yet)
tests/              workspace-level integration, safety and performance tests
docs/               architecture, security, engineering, product, ADRs
scripts/            developer scripts (check.sh)
.claude/            Claude Code rules, agents and commands
.github/            CI, security audit, issue and PR templates
```

## Development setup

Requirements:

- macOS (the product targets macOS; the engine crates are being built and tested there first).
- [rustup](https://rustup.rs). `rust-toolchain.toml` pins Rust **1.100.1** with `rustfmt` and `clippy`, and rustup installs it automatically the first time you run `cargo` in the repository.

```bash
git clone https://github.com/P-Revanth/mac-storage-agent.git
cd mac-storage-agent
cargo build
cargo run -p macagent-cli -- --help
```

The desktop app is not scaffolded yet, so Node.js is not required.

## Build and test

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
```

Or run all of them in order:

```bash
scripts/check.sh
```

CI runs the same checks on every push to `main` and on every pull request. A separate workflow audits dependencies against the RustSec advisory database.

## Roadmap

1. Repository and engineering foundation. **(done)**
2. Filesystem scanner.
3. General storage analyzers.
4. Developer analyzers.
5. Classification and recommendation engine.
6. Safety and cleanup engine.
7. CLI completion.
8. Desktop integration.
9. Testing and beta release.

Details: [docs/product/roadmap.md](docs/product/roadmap.md). Scope and deferred features: [docs/product/product-scope.md](docs/product/product-scope.md).

## Safety and privacy principles

- **Read-only by default.** Scanning and analysis never modify files.
- **No destructive action without explicit approval** of a specific, reviewed plan.
- **Trash first.** Permanent deletion will be a separate, explicitly confirmed mode.
- **Independent safety validation.** Protected paths, symlinks, path traversal and file identity are re-checked right before execution.
- **Tool-managed storage goes through the tool.** For example, Docker is cleaned through the Docker CLI and `Docker.raw` is never touched directly.
- **Local-first.** No telemetry, no accounts and no uploading of filesystem metadata.

Details: [safety model](docs/security/safety-model.md), [privacy model](docs/security/privacy-model.md). To report a vulnerability, see [SECURITY.md](SECURITY.md).

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) for setup, branch naming, Conventional Commits, quality checks and pull request requirements. The engineering rules are in [CLAUDE.md](CLAUDE.md), [coding standards](docs/engineering/coding-standards.md) and the [testing strategy](docs/engineering/testing-strategy.md).

## License

[MIT](LICENSE)
