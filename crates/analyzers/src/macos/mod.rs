//! Analyzers for macOS-specific storage.
//!
//! **Status: not implemented.** Planned scope:
//!
//! - Explaining system categories (System Data, purgeable space, APFS
//!   snapshots) as *information*, not as cleanup targets.
//! - User-level logs and diagnostic reports.
//! - iOS/iPadOS device backups (reported, high risk, never auto-proposed).
//!
//! APFS clones and snapshots mean logical file size is not always reclaimable
//! space. Analyzers must report that uncertainty rather than hide it.
