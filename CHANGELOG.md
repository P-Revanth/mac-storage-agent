# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Milestone 1: repository and engineering foundation.
- Cargo workspace (edition 2024, Rust 1.100.1 pinned) with crates `core`, `scanner`, `analyzers`, `classifier`, `recommendation`, `safety`, `cleanup`, `database`, `integrations` and `api`, each documenting its responsibilities and boundaries.
- `macagent-core`: `RiskLevel`, the ordered risk scale shared across the pipeline.
- `macagent` CLI with the subcommands `scan`, `analyze`, `inspect`, `recommend`, `clean`, `history`, `report`, `config` and `doctor`. All currently exit with code 3 ("not implemented yet").
- Global CLI options `--format human|json`, `--non-interactive` and `-v/--verbose`, and documented stable exit codes.
- An architecture test that checks every dependency declared between workspace crates, as parsed by Cargo (`cargo metadata --no-deps`, offline), against the allowed dependency matrix. It validates declared boundaries only, not what code does with an allowed dependency at runtime.
- Draft configuration files in `config/` (not loaded yet).
- Engineering documentation (architecture, security and privacy, coding standards, testing strategy, product scope, roadmap) and ADRs 0001–0003.
- Claude Code configuration: `CLAUDE.md`, path-scoped rules, review agents and reusable commands.
- GitHub Actions CI (fmt, Clippy, tests, check on macOS) and a cargo-audit security workflow.
- Pull request and issue templates.
