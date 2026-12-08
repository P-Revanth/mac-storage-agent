//! `macagent recommend` — list deterministic, explainable cleanup recommendations.
//!
//! **Status: not implemented** (milestone 5: classification and recommendation engine).

use crate::output::Outcome;

/// Execute `macagent recommend`.
pub(crate) fn run() -> Outcome {
    Outcome::not_implemented(
        "recommend",
        "milestone 5: classification and recommendation engine",
    )
}
