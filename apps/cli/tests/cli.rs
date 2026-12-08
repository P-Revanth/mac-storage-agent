//! Black-box tests of the `macagent` binary's public contract:
//! help, version, subcommand grammar, exit codes and JSON output.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: failing loudly is the desired behaviour"
)]

use std::process::{Command, Output};

const SUBCOMMANDS: [&str; 9] = [
    "scan",
    "analyze",
    "inspect",
    "recommend",
    "clean",
    "history",
    "report",
    "config",
    "doctor",
];

fn macagent(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_macagent"))
        .args(args)
        .output()
        .expect("failed to launch macagent binary")
}

/// Arguments that make each subcommand parse successfully.
fn invocation(subcommand: &str) -> Vec<&str> {
    match subcommand {
        "inspect" => vec!["inspect", "."],
        other => vec![other],
    }
}

#[test]
fn help_lists_every_subcommand() {
    let out = macagent(&["--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    for sub in SUBCOMMANDS {
        assert!(stdout.contains(sub), "--help is missing `{sub}`:\n{stdout}");
    }
}

#[test]
fn version_reports_binary_name_and_crate_version() {
    let out = macagent(&["--version"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.trim(),
        format!("macagent {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unimplemented_subcommands_exit_with_code_3_and_explain_why() {
    for sub in SUBCOMMANDS {
        let out = macagent(&invocation(sub));
        assert_eq!(out.status.code(), Some(3), "`{sub}` exit code");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("not implemented yet"),
            "`{sub}` stderr: {stderr}"
        );
        assert!(
            out.stdout.is_empty(),
            "`{sub}` wrote to stdout in human mode"
        );
    }
}

#[test]
fn json_format_emits_one_parseable_document_on_stdout() {
    for sub in SUBCOMMANDS {
        let mut args = vec!["--format", "json"];
        args.extend(invocation(sub));
        let out = macagent(&args);
        assert_eq!(out.status.code(), Some(3), "`{sub}` exit code");
        let value: serde_json::Value =
            serde_json::from_slice(&out.stdout).expect("stdout is not valid JSON");
        assert_eq!(value["status"], "not_implemented");
        assert_eq!(value["command"], sub);
    }
}

#[test]
fn invalid_usage_exits_with_code_2() {
    assert_eq!(macagent(&["no-such-command"]).status.code(), Some(2));
    assert_eq!(
        macagent(&["inspect"]).status.code(),
        Some(2),
        "missing PATH"
    );
    assert_eq!(
        macagent(&["--format", "xml", "scan"]).status.code(),
        Some(2)
    );
}
