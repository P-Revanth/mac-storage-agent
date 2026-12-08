//! `macagent history` — list previous scans and the cleanup audit log.
//!
//! **Status: not implemented** (milestone 7: CLI completion).

use crate::output::Outcome;

/// Execute `macagent history`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented("history", "milestone 7: CLI completion")
}
