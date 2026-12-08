//! Rendering of command outcomes, and the CLI's exit-code contract.
//!
//! - Human output is for people and may change between releases.
//! - JSON output (`--format json`) is a stable contract for scripts: one JSON
//!   document on stdout per invocation.
//! - Diagnostics and logs always go to stderr.
//!
//! ## Exit codes (stable — never renumber, only append)
//!
//! | Code | Meaning                                            |
//! |------|----------------------------------------------------|
//! | 0    | Success                                            |
//! | 1    | Runtime failure (I/O, engine error)                |
//! | 2    | Usage error (invalid arguments; emitted by clap)   |
//! | 3    | Command recognised but not implemented yet         |

use std::io::{self, Write};
use std::process::ExitCode;

use clap::ValueEnum;
use serde::Serialize;

/// Runtime failure.
const EXIT_FAILURE: u8 = 1;
/// Command recognised but not implemented yet.
const EXIT_NOT_IMPLEMENTED: u8 = 3;

/// How results are written to stdout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum OutputFormat {
    /// Human-readable text.
    Human,
    /// Machine-readable JSON.
    Json,
}

/// The result of running a command, independent of how it is rendered.
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub(crate) enum Outcome {
    /// The command exists in the CLI grammar but has no implementation yet.
    NotImplemented {
        /// Subcommand name.
        command: &'static str,
        /// Roadmap milestone that will deliver it.
        planned_for: &'static str,
    },
}

impl Outcome {
    /// Outcome for a command that is defined but not yet implemented.
    pub(crate) const fn not_implemented(command: &'static str, planned_for: &'static str) -> Self {
        Self::NotImplemented {
            command,
            planned_for,
        }
    }

    const fn exit_code(&self) -> u8 {
        match self {
            Self::NotImplemented { .. } => EXIT_NOT_IMPLEMENTED,
        }
    }
}

/// Render `outcome` in `format` and return the process exit code.
pub(crate) fn render(outcome: &Outcome, format: OutputFormat) -> ExitCode {
    match write_outcome(outcome, format) {
        Ok(()) => ExitCode::from(outcome.exit_code()),
        Err(err) => {
            // Writing to stderr can itself fail (closed pipe); nothing more to do then.
            let _ = writeln!(io::stderr(), "macagent: failed to write output: {err}");
            ExitCode::from(EXIT_FAILURE)
        }
    }
}

fn write_outcome(outcome: &Outcome, format: OutputFormat) -> io::Result<()> {
    match format {
        OutputFormat::Json => {
            let mut stdout = io::stdout().lock();
            serde_json::to_writer(&mut stdout, outcome)?;
            writeln!(stdout)
        }
        OutputFormat::Human => match outcome {
            Outcome::NotImplemented {
                command,
                planned_for,
            } => writeln!(
                io::stderr(),
                "macagent {command}: not implemented yet (planned for {planned_for})."
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{EXIT_NOT_IMPLEMENTED, Outcome};

    #[test]
    fn not_implemented_serializes_with_stable_field_names() {
        let outcome = Outcome::not_implemented("scan", "milestone 2");
        let json = serde_json::to_value(&outcome).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "status": "not_implemented",
                "command": "scan",
                "planned_for": "milestone 2"
            })
        );
        assert_eq!(outcome.exit_code(), EXIT_NOT_IMPLEMENTED);
    }
}
