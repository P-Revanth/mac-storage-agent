//! # macagent-classifier
//!
//! Deterministic classification of analyzer findings.
//!
//! **Status: not implemented** (roadmap milestone 5).
//!
//! ## Responsibilities
//!
//! - Assign each finding a category and a `macagent_core::RiskLevel` using
//!   rules from `config/cleanup_rules.toml`.
//! - Produce the same output for the same input — no randomness, no network,
//!   no machine learning in the decision path.
//! - Record which rule matched, so every classification is explainable.
//!
//! ## Must not
//!
//! - Execute or schedule any action.
//! - Downgrade a protected path's risk.
//!
//! ## Dependencies
//!
//! `macagent-core` only.
