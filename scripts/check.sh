#!/usr/bin/env bash
# Run the project's quality checks in the same order as CI.
#
# Usage: scripts/check.sh
#
# Fails on the first failing check. Warnings are errors (clippy -D warnings).
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

step() {
    printf '\n==> %s\n' "$*"
}

step "cargo fmt --all -- --check"
cargo fmt --all -- --check

step "cargo clippy --workspace --all-targets -- -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

step "cargo test --workspace"
cargo test --workspace

step "cargo check --workspace"
cargo check --workspace

frontend_dir="apps/desktop/frontend"
if [[ -f "$frontend_dir/package.json" ]]; then
    step "frontend checks ($frontend_dir)"
    # Exact scripts are defined when the frontend is scaffolded (milestone 8).
    (cd "$frontend_dir" && npm run --if-present typecheck && npm run --if-present lint && npm run --if-present test)
else
    step "frontend checks skipped: $frontend_dir/package.json does not exist yet"
fi

printf '\nAll checks passed.\n'
