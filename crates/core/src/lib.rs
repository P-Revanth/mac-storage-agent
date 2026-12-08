//! # macagent-core
//!
//! Shared domain vocabulary for Mac Storage Agent.
//!
//! This crate is the root of the dependency graph: every other crate may depend
//! on it, and it depends on no other workspace crate. It contains **types and
//! pure logic only** — no filesystem access, no I/O, no process execution.
//!
//! ## Current contents
//!
//! - [`RiskLevel`] — the ordered risk scale used by classification,
//!   recommendation and the safety engine (see `docs/security/safety-model.md`).
//!
//! ## Planned contents
//!
//! Domain types shared across crate boundaries as they are needed, for example
//! scan entries, storage categories, evidence records and plan identifiers.
//! A type belongs here only when two or more crates need it.

pub mod risk;

pub use risk::RiskLevel;
