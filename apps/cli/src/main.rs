//! `macagent` — command-line interface for Mac Storage Agent.
//!
//! This binary is a thin interface layer. It parses arguments, calls the
//! engine through `macagent-api`, and renders results. It must not contain
//! filesystem scanning, classification, safety or cleanup logic.
//!
//! See `.claude/rules/07-cli.md` for CLI conventions and exit codes.

mod commands;
mod output;
mod tui;

use std::io::IsTerminal;
use std::process::ExitCode;

use clap::Parser;
use tracing::level_filters::LevelFilter;

use crate::commands::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_tracing(cli.global.verbose);

    tracing::debug!(command = cli.command.name(), "dispatching command");
    let outcome = commands::dispatch(&cli.command);
    output::render(&outcome, cli.global.format)
}

/// Logs go to stderr so stdout stays clean for human or JSON output.
fn init_tracing(verbosity: u8) {
    let level = match verbosity {
        0 => LevelFilter::WARN,
        1 => LevelFilter::INFO,
        2 => LevelFilter::DEBUG,
        _ => LevelFilter::TRACE,
    };
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_writer(std::io::stderr)
        .with_ansi(colour_enabled())
        .with_target(false)
        .init();
}

/// Colour only on a terminal, and never when `NO_COLOR` is set to a non-empty
/// value (<https://no-color.org>).
fn colour_enabled() -> bool {
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    !no_color && std::io::stderr().is_terminal()
}
