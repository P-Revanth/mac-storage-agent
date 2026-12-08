//! # macagent-api
//!
//! Application service facade: the **only** entry point the CLI and the
//! desktop app use to reach the engine.
//!
//! **Status: not implemented.** Use cases will be added here as the engine
//! crates they orchestrate become real.
//!
//! ## Responsibilities
//!
//! - Expose use cases (scan, analyze, recommend, plan cleanup, execute an
//!   approved plan, read history) with typed, serializable inputs and outputs.
//! - Orchestrate the pipeline: scanner → analyzers → classifier →
//!   recommendation → safety → cleanup, persisting through `macagent-database`.
//! - Own async orchestration (planned: `tokio`) and progress reporting.
//! - Keep interfaces thin: anything the CLI or desktop needs beyond formatting
//!   belongs here, not in the interface.
//!
//! ## Must not
//!
//! - Contain presentation logic (terminal formatting, React state).
//! - Skip the safety crate on any path that leads to cleanup.
//!
//! ## Dependencies
//!
//! Every engine crate. Nothing in `crates/` may depend on this crate.

/// Version of the engine, reported by `macagent --version` (and, once implemented, `macagent doctor`).
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
