//! # macagent-integrations
//!
//! Adapters for external tools whose storage cannot be measured or reclaimed
//! correctly by walking the filesystem.
//!
//! **Status: not implemented.**
//!
//! ## Responsibilities
//!
//! - Query tool-managed storage through the tool's own interface, for example
//!   `docker system df`, `xcrun simctl list`, `brew --cache`, `npm config get cache`.
//! - Detect whether a tool is installed and which version is present.
//! - Expose typed results; never leak raw command output across the boundary.
//! - Later, provide the tool-native cleanup entry points (e.g. `docker image rm`)
//!   that `macagent-cleanup` calls for tool-managed storage.
//!
//! ## Rules
//!
//! - Invoke executables directly with explicit arguments — never through a shell
//!   string, never with user-controlled interpolation.
//! - Query operations are read-only. Mutating operations exist only to be
//!   called by `macagent-cleanup` with a safety-validated plan.
//! - Never touch Docker's virtual disk (`Docker.raw`) or other tool-managed
//!   files directly.
//!
//! ## Dependencies
//!
//! `macagent-core` only.
