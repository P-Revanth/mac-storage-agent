//! `macagent doctor` — check macOS version, Full Disk Access, database health and external tools.
//!
//! **Status: not implemented** (milestone 7: CLI completion).

use crate::output::Outcome;

/// Execute `macagent doctor`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented("doctor", "milestone 7: CLI completion")
}
