//! `macagent analyze` — run analyzers over the most recent scan and record findings with evidence.
//!
//! **Status: not implemented** (milestones 3–4: storage analyzers).

use crate::output::Outcome;

/// Execute `macagent analyze`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented("analyze", "milestones 3–4: storage analyzers")
}
