//! # macagent-cleanup
//!
//! Execution of validated, user-approved cleanup plans.
//!
//! **Status: not implemented** (roadmap milestone 6). No code in this
//! repository deletes, moves or modifies user files.
//!
//! ## Responsibilities
//!
//! - Accept **only** a validated plan produced by `macagent-safety`, plus an
//!   explicit user approval for that exact plan.
//! - Move files to the Trash by default; permanent deletion is a separate,
//!   explicitly confirmed mode.
//! - Use tool-native commands (via `macagent-integrations`) for tool-managed
//!   storage such as Docker.
//! - Re-check identity immediately before each operation, stop on the first
//!   unexpected condition, and write an audit record for every action.
//!
//! ## Must not
//!
//! - Run shell commands such as `rm -rf`.
//! - Decide what to clean. It executes decisions; it never makes them.
//!
//! ## Dependencies
//!
//! `macagent-core`, `macagent-safety`, `macagent-integrations`.
