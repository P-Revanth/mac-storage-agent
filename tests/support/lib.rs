//! Shared helpers for workspace-level tests.
//!
//! Future fixture builders (temporary directory trees created with `tempfile`,
//! fake `node_modules`, fake Xcode DerivedData, symlink traps, …) belong here
//! so that integration, safety and performance tests share one implementation.

use std::path::PathBuf;

/// Absolute path of the repository root.
#[must_use]
pub fn workspace_root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
}
