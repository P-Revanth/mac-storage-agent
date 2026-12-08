//! `macagent config` — show the effective configuration and validate config files.
//!
//! **Status: not implemented** (milestone 7: CLI completion).

use crate::output::Outcome;

/// Execute `macagent config`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented("config", "milestone 7: CLI completion")
}
