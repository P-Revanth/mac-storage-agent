#!/bin/sh
# PreToolUse hook (wired in .claude/settings.json) guarding the test-engineer
# subagent (see .claude/agents/test-engineer.md). Calls from the main session
# and from other agents pass through unchanged.
#
# For the test-engineer agent, allows Edit, Write and NotebookEdit only on test files inside the project:
#   tests/**, crates/*/tests/**, apps/*/tests/**, and files named tests.rs
#   under crates/ or apps/ (unit-test modules split out of production files).
# Everything else is blocked (exit 2; the message on stderr goes back to the
# agent). Cargo manifests are always blocked: dependencies change only through
# the main session. Fails closed: unparseable input or an unexpected path is
# blocked.
#
# Wired as `sh "$CLAUDE_PROJECT_DIR/.claude/hooks/test-engineer-write-guard.sh" || exit 2`,
# so a missing or failing script also blocks (Claude Code treats exit codes
# other than 2 as non-blocking). It is wired in settings.json rather than in
# the agent's frontmatter because frontmatter hooks were observed not to run
# for this project agent (see .claude/README.md).
#
# Limitation: this guards file-editing tools only. Shell commands run through
# Bash (redirects, `sed -i`) are not inspected; see .claude/README.md.

set -u

block() {
    echo "test-engineer write guard: $1. The test-engineer agent may only edit test files (tests/, crates/*/tests/, apps/*/tests/, */tests.rs). Ask the main session for other changes." >&2
    exit 2
}

input=$(cat) || block "cannot read hook input"

# Only the test-engineer subagent is restricted. Claude Code adds `agent_type`
# to the hook input for subagent tool calls. If the input cannot be parsed the
# caller is unknown and the call passes (failing closed here would block every
# edit in the main session).
agent=$(printf '%s' "$input" | /usr/bin/jq -r '.agent_type // empty' 2>/dev/null)
[ "$agent" = "test-engineer" ] || exit 0
path=$(printf '%s' "$input" | /usr/bin/jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' 2>/dev/null) \
    || block "cannot parse hook input"
# Project root: CLAUDE_PROJECT_DIR when Claude Code exports it, otherwise the
# session working directory from the hook input.
root=${CLAUDE_PROJECT_DIR:-$(printf '%s' "$input" | /usr/bin/jq -r '.cwd // empty' 2>/dev/null)}

[ -n "$root" ] || block "cannot determine the project root"
[ -n "$path" ] || block "no file path in tool input"

case "$path" in
    /*) ;;
    *) path="$root/$path" ;;
esac

case "$path" in
    *"/../"* | *"/./"* | */.. | */. | *"//"*) block "path is not normalised: $path" ;;
esac

case "$path" in
    "$root"/*) rel=${path#"$root"/} ;;
    *) block "path is outside the project: $path" ;;
esac

case "$rel" in
    Cargo.toml | */Cargo.toml | Cargo.lock) block "Cargo manifests and the lockfile are off limits: $rel" ;;
    tests/* | crates/*/tests/* | apps/*/tests/*) exit 0 ;;
    crates/*/tests.rs | apps/*/tests.rs) exit 0 ;;
    *) block "not a test file: $rel" ;;
esac
