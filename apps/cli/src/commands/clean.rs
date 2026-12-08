//! `macagent clean` — build a cleanup plan, show it, require explicit approval, then move approved items to the Trash.
//!
//! **Status: not implemented** (milestone 6: safety and cleanup engine).

use crate::output::Outcome;

/// Execute `macagent clean`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented("clean", "milestone 6: safety and cleanup engine")
}
