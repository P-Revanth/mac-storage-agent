//! `macagent report` — generate a storage report in human or JSON form.
//!
//! **Status: not implemented** (milestone 7: CLI completion).

use crate::output::Outcome;

/// Execute `macagent report`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented("report", "milestone 7: CLI completion")
}
