//! Command-line grammar and dispatch.
//!
//! Each subcommand lives in its own module with its argument struct and a
//! `run` function. `run` functions translate arguments into `macagent-api`
//! calls and return an [`Outcome`]; they never print directly.

mod analyze;
mod clean;
mod config;
mod doctor;
mod history;
mod inspect;
mod recommend;
mod report;
mod scan;

use clap::{Args, Parser, Subcommand};

use crate::output::{Outcome, OutputFormat};

/// Mac Storage Agent — understand and safely reclaim storage on your Mac.
///
/// Local-first: nothing leaves this machine. Nothing is deleted without your
/// explicit approval.
#[derive(Debug, Parser)]
#[command(name = "macagent", version = macagent_api::ENGINE_VERSION, propagate_version = true)]
pub(crate) struct Cli {
    #[command(flatten)]
    pub(crate) global: GlobalArgs,

    #[command(subcommand)]
    pub(crate) command: Command,
}

/// Options accepted by every subcommand.
#[derive(Debug, Args)]
pub(crate) struct GlobalArgs {
    /// Output format. `json` is stable and intended for scripts.
    #[arg(long, value_enum, default_value_t = OutputFormat::Human, global = true)]
    pub(crate) format: OutputFormat,

    /// Never prompt. Operations that require confirmation fail instead.
    #[arg(long, global = true)]
    #[expect(
        dead_code,
        reason = "consumed by confirmation prompts once `clean` exists (milestone 6)"
    )]
    pub(crate) non_interactive: bool,

    /// Increase log verbosity on stderr (-v info, -vv debug, -vvv trace).
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub(crate) verbose: u8,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Scan directories and record storage usage (read-only).
    Scan(scan::ScanArgs),
    /// Run storage analyzers over the most recent scan.
    Analyze,
    /// Show storage details and evidence for a single path.
    Inspect(inspect::InspectArgs),
    /// Show explainable cleanup recommendations.
    Recommend,
    /// Review, approve and execute a cleanup plan (Trash-first).
    Clean,
    /// Show past scans and the cleanup audit log.
    History,
    /// Generate a storage report.
    Report,
    /// View and validate configuration.
    Config,
    /// Check environment, permissions and external tool availability.
    Doctor,
}

impl Command {
    /// Stable subcommand name, used in logs and JSON output.
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::Scan(_) => "scan",
            Self::Analyze => "analyze",
            Self::Inspect(_) => "inspect",
            Self::Recommend => "recommend",
            Self::Clean => "clean",
            Self::History => "history",
            Self::Report => "report",
            Self::Config => "config",
            Self::Doctor => "doctor",
        }
    }
}

/// Route a parsed command to its implementation.
pub(crate) fn dispatch(command: &Command) -> Outcome {
    match command {
        Command::Scan(args) => scan::run(args),
        Command::Analyze => analyze::run(),
        Command::Inspect(args) => inspect::run(args),
        Command::Recommend => recommend::run(),
        Command::Clean => clean::run(),
        Command::History => history::run(),
        Command::Report => report::run(),
        Command::Config => config::run(),
        Command::Doctor => doctor::run(),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
