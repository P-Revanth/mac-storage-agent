//! # macagent-analyzers
//!
//! Interpretation of scan results into storage findings.
//!
//! **Status: not implemented.** Analyzer modules document their planned scope.
//!
//! ## Responsibilities
//!
//! - Turn raw scan entries into findings with evidence: *what* the item is,
//!   *why* it is believed to be that, and *how large* it is.
//! - Group analyzers by audience: [`general`], [`developer`], [`macos`].
//! - Be extensible: each analyzer is independent, side-effect free and testable
//!   against fixtures (the analyzer trait will be introduced with the first
//!   real analyzer, not before).
//!
//! ## Must not
//!
//! - Delete, move or modify files.
//! - Assign final cleanup decisions (that is classification + recommendation).
//! - Access the database directly.
//!
//! ## Dependencies
//!
//! `macagent-core`, `macagent-integrations` (read-only queries only).

pub mod developer;
pub mod general;
pub mod macos;
