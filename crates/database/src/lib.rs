//! # macagent-database
//!
//! Local SQLite persistence (planned: SQLx with compile-checked queries).
//!
//! **Status: not implemented.** No schema exists yet; migrations will live in
//! `crates/database/migrations/`.
//!
//! ## Responsibilities
//!
//! - Own the schema, migrations and every SQL query in the project.
//! - Store scan summaries, findings, recommendations, cleanup plans and the
//!   cleanup audit log.
//! - Enforce foreign keys and use transactions for multi-row writes.
//!
//! ## Must not
//!
//! - Store file contents. Metadata only (paths, sizes, timestamps, hashes).
//! - Be accessed by other crates except through `macagent-api`.
//!
//! ## Dependencies
//!
//! `macagent-core` only.
//!
//! See `.claude/rules/05-database.md`.
