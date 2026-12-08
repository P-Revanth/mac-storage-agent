//! # macagent-scanner
//!
//! Read-only filesystem discovery.
//!
//! **Status: not implemented.** This crate defines a boundary; it contains no
//! traversal code yet (roadmap milestone 2).
//!
//! ## Responsibilities
//!
//! - Walk directory trees (planned: `walkdir`, parallelised with `rayon`).
//! - Record size, allocated size, timestamps, file type and file identity
//!   (device + inode) for each entry.
//! - Never follow symlinks by default; report them as symlinks.
//! - Never enter skipped roots (`[[skip]]` in `config/exclusions.toml`). Protected
//!   roots may be measured for size reporting, but their entries are marked
//!   protected so no later stage can propose them.
//! - Report permission errors (e.g. missing Full Disk Access) as data, not panics.
//!
//! ## Must not
//!
//! - Modify, move or delete anything. Scanning is strictly read-only.
//! - Classify, score or recommend. It emits facts; analyzers interpret them.
//! - Access the database directly. Persistence goes through `macagent-api`
//!   and `macagent-database`.
//!
//! ## Dependencies
//!
//! `macagent-core` only.
//!
//! See `docs/architecture/crate-responsibilities.md` and
//! `.claude/rules/03-filesystem-safety.md`.
