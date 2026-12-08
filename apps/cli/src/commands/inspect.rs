//! `macagent inspect` — show size, category, risk and evidence for one path.
//!
//! **Status: not implemented** (milestones 3–5: analyzers and classification).

use std::path::PathBuf;

use clap::Args;

use crate::output::Outcome;

/// Arguments for `macagent inspect`.
#[derive(Debug, Args)]
pub(crate) struct InspectArgs {
    /// File or directory to inspect.
    #[arg(value_name = "PATH")]
    #[expect(dead_code, reason = "passed to macagent-api once analyzers exist")]
    pub(crate) path: PathBuf,
}

/// Execute `macagent inspect`.
pub(crate) fn run(_args: &InspectArgs) -> Outcome {
    Outcome::not_implemented("inspect", "milestones 3–5: analyzers and classification")
}
