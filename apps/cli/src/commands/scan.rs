//! `macagent scan` — discover files and record storage usage. Read-only.
//!
//! **Status: not implemented** (milestone 2: filesystem scanner).

use std::path::PathBuf;

use clap::Args;

use crate::output::Outcome;

/// Arguments for `macagent scan`.
#[derive(Debug, Args)]
pub(crate) struct ScanArgs {
    /// Directories to scan. Defaults to your home directory when omitted.
    #[arg(value_name = "PATH")]
    #[expect(dead_code, reason = "passed to macagent-api once the scanner exists")]
    pub(crate) paths: Vec<PathBuf>,
}

/// Execute `macagent scan`.
pub(crate) fn run(_args: &ScanArgs) -> Outcome {
    Outcome::not_implemented("scan", "milestone 2: filesystem scanner")
}
