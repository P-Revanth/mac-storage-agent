//! # macagent-safety
//!
//! Independent validation of every cleanup request.
//!
//! **Status: not implemented** (roadmap milestone 6). The rules this crate will
//! enforce are specified in `docs/security/safety-model.md`.
//!
//! ## Responsibilities
//!
//! - Re-validate every target at execution time, independently of whatever the
//!   scanner, classifier or recommendation engine concluded earlier.
//! - Reject protected paths, paths outside allowed roots, path traversal,
//!   symlink redirection and targets whose identity (device + inode, size,
//!   modification time) changed since the scan.
//! - Produce a *validated plan* type that only this crate can construct, so the
//!   cleanup engine cannot be handed an unvalidated plan by construction.
//!
//! ## Must not
//!
//! - Perform any filesystem mutation.
//! - Trust upstream risk levels, AI output or UI state as authorization.
//!
//! ## Dependencies
//!
//! `macagent-core` only. Keeping this crate small and dependency-light is a
//! security property: it must be easy to audit.
