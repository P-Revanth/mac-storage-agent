# Pre-Commit Audit — Mac Storage Agent

| | |
|---|---|
| **Audit date** | 2026-12-08 |
| **Scope** | Entire working tree of `mac-storage-agent` before its first commit |
| **Mode** | Read-only. This report is the only file created; no other file was created, modified, staged or committed |
| **Auditor** | Claude Code (Claude Opus 5.5), with two independent read-only reviewer subagents (`filesystem-safety-reviewer`, `code-reviewer`) whose findings were checked against the files before inclusion |
| **Remediation** | 2026-12-08, same session, with write access to repository files only (no staging, commits, pushes or GitHub settings changes). Sections 1–18 are the **original audit, kept unchanged** as a record. Remediation status, changes and the updated verdict are in **§19**. Final release verification is in **§20** |
| **Conflict of interest** | The same Claude Code session generated this repository earlier. To counter that bias, reviewers were given the files rather than the author's conclusions, and every claim in the docs was treated as unverified until checked against code, config or tool output |

---

## 1. Executive summary

The repository is a **coherent, compiling engineering foundation**. All four Rust quality gates pass with `--locked`: fmt, Clippy with `-D warnings` (0 warnings), 13 tests, and check. There are no secrets, personal paths or binaries. Nothing in the repository can scan, delete or modify user files, and the CLI does not pretend otherwise: every subcommand exits with code 3 and says it is not implemented.

The audit nonetheless found material problems in three areas:

1. **The public security contact does not work.** `SECURITY.md` and the issue-template contact link send reporters to GitHub Private Vulnerability Reporting, which the GitHub API shows is **disabled** on the remote (`{"enabled":false}`).
2. **The draft safety specification contradicts itself in ways that would be unsafe if implemented as written.**
   - Two draft cleanup rules use whole-scope destructive tool commands: `docker image prune --all --force` and `brew cleanup --prune=all`.
   - Tool-method actions have no defined validation.
   - Mutating tool entry points are planned for a crate that the analyzers depend on.
   - Several protected-path gaps are significant on macOS, notably `~/Library/CloudStorage`, `/opt/homebrew` and `~/Library/Group Containers`.
3. **Several "enforced" claims are stronger than the enforcement.**
   - The architecture test parses `Cargo.toml` line by line and can be bypassed by valid TOML forms.
   - The Claude Code deny and ask rules can be bypassed by ordinary argument variations. That matters because the user's global Claude Code mode is `auto`.

None of these block a **local** commit. Items 1–3 should be resolved, or explicitly accepted, before the repository is **published**.

## 2. Overall readiness verdict

| Decision | Verdict |
|---|---|
| Initial local commit | **APPROVED, with conditions** (see §16). No blocking issue for a local, reversible commit. |
| Public push to `origin` | **NOT APPROVED YET.** Three items must be fixed first, plus two recommended (see §17). |

> **Update after remediation (§19.7):** blockers H2/H3 and H6 are fixed. H1 needs a manual GitHub setting. The original verdicts above are kept as a record.

---

## 3. Repository inventory and Git status

### 3.1 Git state (verified with read-only git commands)

| Item | Value |
|---|---|
| Current branch | `main` (unborn: `git rev-parse HEAD` → "Needed a single revision") |
| Current commit | None |
| Remotes | `origin` → `https://github.com/P-Revanth/mac-storage-agent.git` (fetch and push). No embedded credentials |
| Remote state (GitHub API, read-only) | Public, empty (`isEmpty: true`), default branch `main`, issues enabled, **private vulnerability reporting disabled** |
| Working tree | Not clean: everything is untracked |
| Untracked files | **106** |
| Tracked, modified or deleted files | **0** (nothing is tracked) |
| Ignored entries | `target/` (via `.gitignore:3`) and `.claude/scheduled_tasks.lock` (via **`.git/info/exclude:8`**, not `.gitignore`) |
| Local git config | Defaults only (`core.*`, `remote.origin.*`). No `commit.*`, `push.*`, `url.*`, `core.hooksPath` or `init.templateDir` |
| Hooks | Only `*.sample` files in `.git/hooks`; no active hooks |
| Empty files or directories | None |
| Binary files | None (every untracked file is `us-ascii` or `utf-8`) |

### 3.2 File inventory (106 files, exact counts)

| # | Class | Count | Contents |
|---|---|---|---|
| 1 | Source code | 27 | `apps/cli/src/**/*.rs` (13) and `crates/*/src/**/*.rs` (14) |
| 2 | Configuration | 22 | Root `Cargo.toml`, 12 member `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.rustfmt.toml`, `clippy.toml`, `.editorconfig`, `.gitignore`, `config/*.toml` (3) |
| 3 | Documentation | 24 | 5 root docs (README, CONTRIBUTING, CHANGELOG, SECURITY, LICENSE), 14 under `docs/`, `apps/desktop/README.md`, `crates/database/migrations/README.md`, 3 READMEs under `tests/` |
| 4 | Tests | 4 | `apps/cli/tests/cli.rs`, `tests/integration/{main,architecture}.rs`, `tests/support/lib.rs` |
| 5 | CI/CD and tooling | 8 | 2 workflows, 4 issue-template files, PR template, `scripts/check.sh` |
| 6 | Claude Code instructions | 21 | `CLAUDE.md`, `.claude/README.md`, `.claude/settings.json`, 9 rules, 4 agents, 5 commands |
| 7 | Generated or temporary files | 0 untracked | `Cargo.lock` is generated but intentionally committed. `target/` and `scheduled_tasks.lock` are ignored |
| 8 | Potentially sensitive | 0 | See §4 |
| 9 | Placeholders or empty | 0 empty; **12 documentation-only `.rs` files** | `apps/cli/src/tui/mod.rs`, `crates/analyzers/src/{lib,general/mod,developer/mod,macos/mod}.rs`, and `crates/{classifier,cleanup,database,integrations,recommendation,safety,scanner}/src/lib.rs`. These contain only `//!` docs (and `mod` declarations). They are intentional and labelled "Status: not implemented"; they are not empty stubs that pretend to work |

Total: 27 + 22 + 24 + 4 + 8 + 21 = **106** ✓.

### 3.3 `.gitignore` coverage

Covered:
- Rust: `target/`, `*.rs.bk`
- Tauri: `apps/desktop/gen/`, `apps/desktop/target/`
- Node: `node_modules/`, `dist/`, `.vite/`, `*.tsbuildinfo`, package-manager logs, `.pnpm-store/`, `coverage/`
- macOS: `.DS_Store`, `._*`, `.Spotlight-V100`, `.Trashes`, `Icon?`
- IDEs: `.idea/`, `.vscode/*`, swap files
- Local data: `*.db*`, `*.sqlite*`, `*.log`
- Secrets: `.env*` (keeping `.env.example`), `*.pem`, `*.key`, `*.p12`, `config/local.toml`
- Claude Code: `.claude/settings.local.json`, `CLAUDE.local.md`

Gap: `.claude/scheduled_tasks.lock` (Claude Code runtime state containing a session id and pid) is excluded only by this machine's `.git/info/exclude`. Another clone would commit it. **Low** (finding L1).

---

## 4. Sensitive-data exposure findings

**Method.** No dedicated scanner is installed: `gitleaks`, `trufflehog`, `detect-secrets` and `osv-scanner` were all absent, and installing tools was out of scope. A regex scan over all 106 untracked files covered:
- AWS `AKIA…` keys, GitHub `ghp_`/`gh[ousr]_`/`github_pat_` tokens, Slack `xox*`, `sk-`/`sk-ant-` keys, Google `AIza…` keys
- PEM private-key headers
- `password|secret|token|api_key = "<6+ chars>"`
- e-mail addresses, `/Users/`, `/home/`, RFC 1918 IPs, the local hostname, the local account name, and the user's e-mail domain

Matches were suppressed before display. **Limitation:** a regex scan is weaker than an entropy-aware scanner. Git history scanning does not apply because there are no commits.

| Finding | File | Severity | Evidence | Recommendation |
|---|---|---|---|---|
| No credentials, keys or tokens found | All 106 files | Informational | 0 regex hits. The 15 keyword hits (`secret`, `token`, `credential`…) are all policy prose, e.g. `.claude/rules/08-security-privacy.md:23` | Run `gitleaks detect --no-git` once a scanner is installed, and add it to CI |
| No absolute personal paths | All files | Informational | The only `/Users/` hits are illustrative placeholders: `.claude/rules/03-filesystem-safety.md:37` (`/Users/<name>`), `docs/security/safety-model.md:77` (`/Users/a/Library`), `.claude/agents/filesystem-safety-reviewer.md:24` | None |
| No e-mail addresses, private IPs or hostnames | All files | Informational | 0 matches | None |
| Public GitHub handle `P-Revanth` appears 7 times | `LICENSE:3`, `Cargo.toml:33`, `README.md:123`, `CONTRIBUTING.md:11`, `SECURITY.md:11`, `.github/ISSUE_TEMPLATE/config.yml:4`, `security_concern.yml:14` | Informational | The repository owner's public handle, already part of the remote URL | Intended. Confirm the copyright holder name (§5) |
| Claude Code runtime file not in `.gitignore` | `.claude/scheduled_tasks.lock` | Low | Ignored only via `.git/info/exclude:8` | Add `.claude/scheduled_tasks.lock` (and similar runtime files) to `.gitignore` |
| No database, log, env or binary files | — | Informational | `file --mime-encoding`: all text; no `*.db`, `*.log` or `.env*` present | None |

**Verdict: Pass** (no material exposure), with the regex-only limitation stated.

---

## 5. License assessment

- `LICENSE` is the standard MIT text (all three paragraphs, matching the SPDX `MIT` template). `Copyright (c) 2026 P-Revanth`.
- It is consistent with `Cargo.toml:32` (`license = "MIT"`), inherited by all 12 members through `license.workspace = true`, and with `README.md:177-179`.
- No contradictory license declaration exists anywhere. The GitHub API currently reports `license: null`, which is expected for an empty repository.
- The holder is a GitHub handle, not a legal name. That is legally workable, but the owner should confirm it is intended. MIT was chosen by the generating session because the original task did not name a license; the user has not yet explicitly confirmed it.

**MIT is acceptable** for this project: permissive, compatible with every current dependency (MIT and/or Apache-2.0), and standard in the Rust ecosystem. **Rating: Conditional.** Only owner confirmation of the holder name and the license choice is pending.

---

## 6. Claude Code configuration review

### 6.1 `settings.json`

What is verified:
- Strict JSON. **Validates against `https://json.schemastore.org/claude-code-settings.json` with 0 errors** (jsonschema, run in a scratch virtualenv outside the repository).
- No `allow` rules, so nothing is auto-approved by project settings.
- `disableBypassPermissionsMode: "disable"` is a schema-valid enum value.
- `git push *`, `gh pr create *`, `gh pr merge *` and `gh release *` are in `ask`.

Semantic problems (verified by reading the patterns against documented matching: a prefix match with `*` wildcards, Read denies do not govern Bash, deny > ask > allow):

| ID | Sev | Evidence | Why it matters |
|---|---|---|---|
| H7 | **High** | `settings.json:12-19` deny only literal prefixes. **Neither deny nor ask** matches `git -C . push --force`, `git -c k=v push -f`, `env git push -f`, `bash -c "git push --force"`, `/bin/rm -rf x`, `rm -r -f x`, `rm -Rf x`, `rm --recursive --force x`, `find . -delete`, `xargs rm -rf`. **Caught only by `ask`, not deny:** `git push origin +main` (force via refspec), `git push --force-with-lease=main`, `git push origin -f main`, `git push --mirror`, `git push origin :main` | The user's global setting is `defaultMode: "auto"`. Commands that match neither list are decided by the auto classifier, not by a prompt. `.claude/README.md:80-81` says shell commands "prompt as usual (subject to each user's own mode)", which hides this. The original requirement "never run `git push --force`" therefore rests on model behaviour, not configuration |
| M2 | Medium | `settings.json:5-10`: `Read(./.env)` covers only the project root, not `crates/x/.env`. Read denies do not stop `cat .env` through Bash. Missing: `~/.cargo/credentials.toml`, `~/.config/gh/**`, `~/.netrc`, `~/.git-credentials`, `~/.docker/config.json`, `~/.npmrc`, `~/.kube/**`. `Read(./.env.*)` also blocks `.env.example`, which `.gitignore:60` deliberately allows | Partial secret protection, presented in `.claude/README.md:82-83` as "reading secrets" being denied |
| M3 | Medium | `settings.json:26` `Bash(diskutil *)` also blocks the read-only `diskutil list/info/apfs list` that a storage project will need. `:25` `tmutil delete *` does not match `tmutil deletelocalsnapshots` (no space after `delete`). `gh api …/pulls`, `gh api -X PUT …/merge`, `gh repo delete/edit`, `docker builder/container prune`, `docker rmi`, `xcrun simctl delete/erase`, `brew cleanup/uninstall`, `git stash drop/clear`, `git branch -D`, `git restore .` are uncovered. `git clean *` also blocks the harmless `git clean -n` | Some rules block legitimate work; some destructive, storage-relevant commands pass through |

The `.claude/README.md:93` statement that deny rules are "a safety net, not a sandbox" is accurate and should be the headline, not a footnote.

### 6.2 Rules (`.claude/rules/01…09`)

- All 9 have valid YAML frontmatter with only the `paths:` key, which is the only key Claude Code reads (verified by parsing).
- The scopes are relevant. Content is specific and actionable.

Problems found:

| ID | Sev | Evidence |
|---|---|---|
| M4 | Medium | **Contradiction on identity mismatch.** `03-filesystem-safety.md:46` says "Any mismatch → **skip** that item … record it". `docs/security/safety-model.md:25,124` and `crates/cleanup/src/lib.rs:16` say **stop** on the first anomaly. `safety-model.md:151` says "rejects the item". A future implementer can follow either. Stopping is the safer choice |
| M12 | Medium | `03-filesystem-safety.md:2-11` scopes omit `apps/cli/**`, where the `clean` confirmation and `--non-interactive` behaviour required by that rule will live, and `crates/database/**`, which creates the database file. Rule 08 already covers member manifests through `crates/**` and `apps/**`; the reviewer's contrary claim was checked and rejected. `tests/Cargo.toml` and `scripts/**` are outside rule 08's scope |
| L11 | Low | `03-filesystem-safety.md:76` "Homebrew: `brew cleanup`, not deleting the Cellar". `brew cleanup` itself removes old formula versions from the Cellar, so the rule as written cannot be followed (see H3) |
| I | Info | `03-filesystem-safety.md:62` names `NSFileManager trashItemAtURL`. With `unsafe_code = "forbid"` (`Cargo.toml:52`), this requires a third-party FFI crate. This is not a conflict, but it is an undecided dependency (see M7) |

No rule weakens the filesystem-safety rule. `CLAUDE.md` §G (development workflow) and §H (scope discipline) are consistent with rules 01 and 03.

### 6.3 Agents

- Frontmatter is valid in all 4 (`name`, `description`, `tools`). Names match file names.
- None has `permissionMode`, so none can run in bypass mode, and project bypass mode is disabled anyway.

| ID | Sev | Evidence |
|---|---|---|
| M1 | Medium | `code-reviewer.md:3` says "Read-only" but `:4` grants `Bash`. `rust-architect.md:4` also grants `Bash`. Bash can write files (`sed -i`, redirects) and `git commit`; no deny or ask rule covers commit, so under `auto` mode the classifier decides. `test-engineer.md:4` has unrestricted `Edit, Write, Bash`: "tests only" (`:29`) is prose, not a limit. `.claude/README.md:59` "reviewers never edit files" is true only for `filesystem-safety-reviewer` (`tools: Read, Grep, Glob`). No agent can force-push except through the H7 bypasses |
| L13 | Low | `code-reviewer.md:10` defaults to "merge base with `main`", and `review-safety.md:8` uses "vs `main`". The repository has no commits, so both will misfire until the first commit. `review-architecture.md` handles this case |
| I | Info | Overlap: `code-reviewer` checklist items 5–6 (architecture, performance) duplicate `rust-architect`. Acceptable, but it could hand off to `rust-architect` as it does to the safety reviewer |

### 6.4 Commands

- All 5 have valid frontmatter. Claude Code registered them: they appear as available skills in this session.
- Every referenced file and script exists (`scripts/check.sh`, `docs/adr/0000-template.md`, `docs/adr/README.md`, `tests/integration/architecture.rs`, the agent names).
- None uses `allowed-tools` or `` !`cmd` `` pre-execution, so none pre-authorizes anything.
- Low issues:
  - `project-status.md:24` and `run-quality-checks.md:25` append `$ARGUMENTS` with no framing or `argument-hint`.
  - `run-quality-checks.md` runs the checks without `--locked` (see L5).

---

## 7. Rust workspace and architecture review

### 7.1 Workspace (verified)

- **Members:** 12 (`Cargo.toml:15-28`): `apps/cli`, 10 crates and `tests`. `cargo metadata` lists the same 12 packages and nothing extra.
- **Desktop exclusion:** `apps/desktop` is correctly excluded, with only a README.
- **Names:** binary `macagent` (`apps/cli/Cargo.toml:13`), package `macagent-cli`. These are consistent with the docs and CI.
- **Dependencies:**
  - Third-party crates are declared once in the workspace (`Cargo.toml:41-46`). Only `macagent-cli` has dependencies: clap, serde, serde_json, tracing, tracing-subscriber and `macagent-api`. All are used.
  - `Cargo.lock` has 54 packages. `--locked` builds succeed, so the lockfile is consistent with the manifests.
  - Edition 2024 with toolchain `1.100.1` (`rust-toolchain.toml:4`, `rust-version = "1.100"`). rustup 1.29.3 auto-installed the pinned toolchain as a separate entry (`rustup toolchain list` → `1.100.1-aarch64-apple-darwin (active)`), so the README setup claim is verified.
- **Duplicate versions (L4, Low):** `cargo tree -d` shows `syn` v2.0.119 (through `tracing-attributes`) and v3.0.10 (through `clap_derive`, `serde_derive`). `CLAUDE.md` §E says "avoid duplicate versions". Disabling `tracing`'s default `attributes` feature would remove it.

### 7.2 Architecture

- The dependency direction designed in `CLAUDE.md` §C and `tests/integration/architecture.rs:13-45` is acyclic and points toward `core`.
- The actual graph (from `cargo metadata`) has **one internal edge**: `macagent-cli → macagent-api`. The other edges are "allowed", not declared. That is consistent with the documentation after the earlier fix.

| ID | Sev | Evidence | Why it matters |
|---|---|---|---|
| H6 | **High** | `tests/integration/architecture.rs:72-87` treats lines as dependencies only if they sit under the exact headers `[dependencies]` or `[build-dependencies]` and the key starts with `macagent-`. Forbidden edges pass if written as `[dependencies.macagent-cleanup]`, `[target.'cfg(target_os="macos")'.dependencies]`, `cleanup = { package = "macagent-cleanup", … }`, `"macagent-cleanup" = …`, or with a commented header (`[dependencies] # x`). In the other direction, the valid `macagent-core.workspace = true` is recorded as key `macagent-core.workspace` and fails. `:57` `find("members = [")` would also match `default-members = [`. `:131-142` (`nothing_in_crates_depends_on_interfaces_or_api`) only inspects the `ALLOWED` constant, so it is tautological. The test also cannot see `std::fs` or `std::process` use, so it does not enforce "only cleanup mutates" | Multiple documents present it as enforcement: `README.md:50` ("test-enforced"), `docs/architecture/system-overview.md:19`, `crate-responsibilities.md:20`, `docs/security/safety-model.md:21` ("enforced by …"), `CHANGELOG.md:17`, `docs/adr/0001-modular-monolith.md:36`. Future developers will rely on a guard that catches only the simplest form. Fix: derive the graph from `cargo metadata --format-version 1` (resolves renames, targets, tables and kinds) and add a grep/lint check for mutating APIs outside `macagent-cleanup` |
| H5 | **High** (design) | `crates/integrations/src/lib.rs:14-15,21-22` and `crate-responsibilities.md:94-96`: integrations will contain mutating tool entry points ("e.g. `docker image rm`"), and `ALLOWED` lets `macagent-analyzers` depend on integrations. Integrations may depend only on core, so its mutating functions cannot require safety's validated-plan type | `safety-model.md:21` ("scanner, analyzers … have no dependency path to it") becomes false as soon as the planned mutators exist. Fix now, before code: split integrations into query and execute crates, or move tool execution into `macagent-cleanup` |

### 7.3 Rust quality (verified)

- **`unsafe_code`:** `forbid` (`Cargo.toml:52`), inherited by all members through `[lints] workspace = true`. There is no `unsafe` anywhere.
- **Lints:** workspace levels (`Cargo.toml:51-64`, including `too_many_lines`) apply to every member, and CI adds `-D warnings`. `clippy.toml` allows `unwrap`/`expect`/`panic` in `#[test]` and `#[cfg(test)]` code only. The two integration-test crates use a crate-level `#![allow(…, reason=…)]`, which is documented as the single exception.
- **Production code:**
  - No `unwrap()`, `expect()` or `panic!`.
  - Three `#[expect(dead_code)]` with reasons: `commands/mod.rs:44`, `scan.rs:16`, `inspect.rs:16`.
  - No global mutable state, no network, no filesystem access.
  - The only side effects are writes to stdout and stderr, plus process exit codes.
- **Public APIs:** every public item has docs (`missing_docs` is on and passes).
- **Error handling:** consistent for the current size. No typed error types exist yet because there are no fallible operations.

---

## 8. CLI implementation review

All 9 subcommands were inspected (`apps/cli/src/commands/*.rs`). Each `run()` returns `Outcome::not_implemented(<name>, <milestone>)` and never touches the filesystem. The `PATH` arguments of `scan` and `inspect` are parsed but unused (marked `#[expect(dead_code)]`) and never echoed.

| Behaviour | Result (observed with the built binary) |
|---|---|
| `--help`, `--version` | Exit 0. `macagent 0.1.0` |
| Human mode, not implemented | Exit **3**. Message on stderr; stdout empty. Example: `macagent clean: not implemented yet (planned for milestone 6: safety and cleanup engine).` |
| `--format json scan` / `scan --format json` | Exit 3. One line on stdout: `{"status":"not_implemented","command":"scan","planned_for":"milestone 2: filesystem scanner"}`. The global flag works in both positions |
| Usage errors | Exit **2** (`no-such`, missing `<PATH>`, `--format xml`) |
| `--format json` combined with a usage error | Exit 2 with **clap's plain-text error on stderr and empty stdout** (L2, Low) |
| `-vvv history` | A DEBUG line on stderr (`dispatching command command="history"`). Works |
| `--non-interactive clean` | No observable effect. The flag is parsed but has no behaviour, which is documented with `#[expect(dead_code, reason=…)]` at `commands/mod.rs:44-47`. Acceptable while `clean` does nothing |
| Broken pipe | `macagent: failed to write output: Broken pipe (os error 32)`, exit 1 (consistent with the exit-code table) |
| Sensitive output | None. Paths passed in are not printed; errors contain no local information |
| `NO_COLOR` | Respected for log output (`main.rs` `colour_enabled()`). Not tested |

Notes:
- **L2:** `.claude/rules/07-cli.md:19` ("`--format json` emits exactly one JSON document on stdout") and `apps/cli/src/output/mod.rs:3-6` are not true for usage errors, because clap exits before the formatter runs. Fix the documentation to say "for every successfully parsed invocation", or emit a JSON error document.
- **JSON stability:** `status`, `command` and `planned_for` are covered by a unit test (`output/mod.rs` tests) and black-box tests (`apps/cli/tests/cli.rs`). The schema has no version field; consider adding `"schema": 1` before the first real output.
- **Test gaps (L15):** there are no tests for `-v`, `--non-interactive`, `NO_COLOR`, or flag position.

---

## 9. Filesystem safety review

**Bottom line:** **no safety policy is implemented.** Apart from the `RiskLevel` scale (`crates/core/src/risk.rs`, 3 unit tests), every safety property exists only as documentation or draft configuration. The repository is safe today **only because it contains no code that touches the filesystem**. The findings below concern the specification that milestone 6 will implement.

### 9.1 Documented but not implemented (expected at this stage)

Not implemented:
- protected paths
- symlink handling
- path validation
- file identity and TOCTOU checks
- Trash-first deletion
- approval binding
- audit log
- Full Disk Access reporting
- APFS accounting
- dataless detection
- tool-managed storage

`docs/security/safety-model.md:3-7` states this honestly. **Implemented and tested:** only `RiskLevel` ordering, identifiers, and the rule that `Protected` is never proposable.

### 9.2 Ambiguous, contradictory or unsafe-as-written specification

| ID | Sev | Evidence | Risk if implemented as written |
|---|---|---|---|
| H2 | **High** | `config/cleanup_rules.toml:66-74`: `docker-unused-images` → `["docker","image","prune","--all","--force"]`, `risk = "low"`, `regenerable = true` | Removes **every** image not used by a container, across the whole active Docker context (possibly remote), regardless of what the user approved; `--force` skips Docker's own prompt. Locally built or unpushed images are not regenerable. Contradicts `safety-model.md:106-108` and `03-filesystem-safety.md:73` (`docker image rm`). *The reviewer rated this Critical; the auditor rates it High because the file is not loaded by any code (header line 3).* |
| H3 | **High** | `config/cleanup_rules.toml:56-64`: `homebrew-cache` → `["brew","cleanup","--prune=all"]`, `risk = "safe"` | `brew cleanup` also removes outdated versions of installed formulae from the Cellar (`/opt/homebrew` or `/usr/local`), which goes beyond the measured `~/Library/Caches/Homebrew`. It conflicts with the `/usr/local` protection (`config/exclusions.toml:27-30`) and with rule 03:76. Whether it also triggers `autoremove` was not verified |
| H4 | **High** | `cleanup_rules.toml:13-14` ("for tool-managed storage … `match` is informational") and `:20-21`, against `safety-model.md:69-85` (path checks only) | Tool actions have **no defined validation**: no protected-path check, no identity check, no per-item target list, no pinned executable, working directory or environment. Example: `npm cache clean --force` acts on whatever cache the active `.npmrc` points to |
| H8 | **High** | `safety-model.md:14` (re-validate everything at execution) against `docs/architecture/data-flow.md:109-110` and `03-filesystem-safety.md:46` (only identity re-checked). Identity is dev + inode + size + mtime | For a **directory**, those fields say almost nothing about its contents. A directory's mtime changes only when its direct entries change. New user files created deep inside an approved folder pass the check, and the whole tree is trashed. `03-filesystem-safety.md:69` requires "per-entry, identity-checked" tree removal, but a Trash move is a single rename. The two requirements are incompatible and the conflict is unresolved |
| H9 | **High** | `cleanup_rules.toml:36-44` `match = "**/node_modules"`, `risk = "medium"` | Matches node_modules under `~/Library/CloudStorage` (trashing deletes in the cloud), `~/.vscode/extensions/*/node_modules`, app data under Application Support, global installs (`~/.nvm/versions/node/*/lib/node_modules`) and pnpm hard-link trees. "Provided a lockfile exists" (`:38`) is description text, not a schema field. "Inactive" is undefined |
| H10 | **High** | `config/exclusions.toml` lacks a number of locations (each checked against the file): `~/Library/CloudStorage`, `~/Library/Group Containers`, `/opt/homebrew` (while `/usr/local` *is* protected), `/Library` (only `/Library/Apple`), `/private/etc`, `/private/var/folders`, other users' home folders under `/Users/*`, `~/.Trash`, the application's own database directory (`config/default.toml:26`), `.git` directories, VM disks (`*.utm`, `*.pvm`, `~/.colima`, `~/.orbstack`), `~/Library/Developer/CoreSimulator` (rule 03:75 says `simctl` only), `~/Library/Developer/Xcode/Archives` (dSYMs), `~/.aws`/`~/.kube`/`~/.config` | Combined with M8 ("allowed root = scan root"), `macagent scan /` would make these eligible for proposals. Files synced through File Provider or iCloud Desktop & Documents delete on every device |
| M4 | Medium | Skip vs stop (see §6.2) | Inconsistent failure semantics |
| M5 | Medium | `safety-model.md:22,24,94`, `data-flow.md:92-99`. `.claude/rules/02-architecture.md` allows `serde` on api-boundary types. Approval is "bound to the plan's hash", but the hash contents and the owner of the approval token are undefined. The desktop approval would be an IPC call from the webview | A `ValidatedPlan` that derives `Deserialize` can be rebuilt from the database without going through `macagent-safety`, which defeats "only safety can construct it". A compromised webview can both select and approve. The threat table row at `safety-model.md:152` covers raw paths, not forged approval |
| M7 | Medium | `safety-model.md:102-103` says Trash moves keep Finder's "Put Back". `:126-127` says Trash is recoverable until emptied | **Unverified, and likely wrong** for `NSFileManager trashItemAtURL`, which is widely reported not to record Put Back data (only Finder via Apple Events does, which needs Automation TCC). The claims also ignore the 30-day auto-empty setting and File Provider trash behaviour. Combined with `unsafe_code = "forbid"`, the trash mechanism and its dependency need an ADR |
| M8 | Medium | `safety-model.md:75` (allowed root = scan roots). Rule `risk` comes from user-editable `cleanup_rules.toml`. How the shipped `exclusions.toml` merges with a user file is unclear (`exclusions.toml:18` vs `safety-model.md:47-50`). `/Volumes` is skipped (`exclusions.toml:124-126`) while entries inside `/Volumes` are protected. `permanent_delete_enabled` (`default.toml:34`) is a plain config flag | Configuration and roots can widen eligibility. Precedence is undefined |
| M9 | Medium | `safety-model.md:71-72` "reject non-normalised forms" does not say whether that means Unicode NFC/NFD. Case-insensitive comparison appears only in `03-filesystem-safety.md:36`. With `cross_filesystems = false` (`default.toml:19`) and root `/`, the firmlinked Data volume (`/Users`, `/Library`) has a different `st_dev` | Either every NFD filename is rejected or protected paths fail to match. A `/` scan either misses all user data or needs firmlink handling, and neither is specified. Folder sizes need (dev, inode) de-duplication for hard links |
| M10 | Medium | Duplicate detection hashes contents (`crates/analyzers/src/general/mod.rs:8`, `privacy-model.md:24-26`). Dataless exclusion is specified only at safety time (`safety-model.md:84-85`) | Hashing dataless (iCloud or File Provider) files triggers downloads, and reads Mail and Messages content if those are measured (`exclusions.toml:9-10` allows measuring protected roots) |
| M11 | Medium | Tools run during "read-only" analysis (`data-flow.md:22,39-42`). `08-security-privacy.md:33` allows PATH-resolved executables | npm update-notifier, `brew` auto-update and a remote Docker context mean network access and side effects. A planted `npm` or `brew` earlier on PATH would be executed |
| M14 | Medium | Audit fail-closed behaviour is undefined: cleanup cannot reach the database (matrix), and nothing says execution must stop if the "before" record cannot be written. Ctrl-C handling is in `07-cli.md` only. Permanent deletion of a directory has no mechanism other than the banned `remove_dir_all` | Silent loss of audit guarantees |
| L11 | Low | `safety-model.md:56` lists `/usr/local` under "Operating system; **SIP-protected**" | `/usr/local` is not SIP-protected. The statement is factually wrong |
| L16 | Low | `safety-model.md:141-142`, `data-flow.md:117-118` say the product "measures actual reclaimed space" | In Trash mode, freed space is about 0 until the Trash is emptied, and stays about 0 while local snapshots hold the blocks |
| L17 | Low | `safety-model.md:36-39`: "per-item review" (Medium) vs "per-item confirmation" (High) are not defined. "Never auto-proposed" (`cleanup_rules.toml:78`) is not defined | UX ambiguity in a safety-relevant flow |
| L14 | Low | `privacy-model.md:22-23` "does not read keychains or `~/.ssh`" vs `default.toml:20-22` (hidden files included) and protected roots that "may still be measured" | Metadata of those paths will be stat'ed and stored. Reword to "contents are never read" |

### 9.3 Claims that could mislead future developers

- "Enforced by `tests/integration/architecture.rs`" (H6): it enforces less than claimed.
- "Only `macagent-cleanup` may mutate the filesystem" (`safety-model.md:21`): contradicted by the planned integrations mutators (H5).
- "Homebrew: `brew cleanup`, not deleting the Cellar" (rule 03:76): `brew cleanup` deletes from the Cellar (H3).
- Present-tense safety principles in `README.md:164-169` ("Scanning and analysis never modify files", "re-checked right before execution") are framed by the status banner at `README.md:10-11`. **Low** risk of misreading, but phrasing them as design rules ("will", "must") would be clearer.

### 9.4 Proposed scanner architecture (milestone 2): risks to resolve before code

- **Symlinks:** `symlink_metadata` and `follow_links(false)` are specified (good). Missing:
  - whether a symlinked *scan root* is resolved;
  - `/etc`, `/tmp` and `/var` are symlinks into `/private`, so "canonical == scanned" fails for any path under them unless roots are canonicalised first.
- **File identity:** dev + inode + size + mtime are recorded. ctime is mentioned only in rule 03, and directory identity is weak (H8).
- **Permission errors:** `EPERM`/`EACCES` are recorded as data (good). TCC prompts can appear *during* a scan for certain folders (Desktop, Documents, Downloads, removable volumes) when the app lacks Full Disk Access; prompt behaviour is not specified.
- **Changes during the scan:** the testing strategy lists files that vanish or grow mid-scan (`testing-strategy.md:76`), but scanner semantics for these cases are not specified.

---

## 10. Dependency and supply-chain review

- **Runtime dependency tree (CLI):** 42 unique crates; 54 packages in `Cargo.lock`. Direct third-party dependencies: clap 4.6, serde 1.0, serde_json 1.0, tracing 0.1, tracing-subscriber 0.3 (`fmt`, `ansi`, `std` only). All are widely used and actively maintained, with no suspicious names and no `build.rs` dependencies beyond the standard proc-macro stack. That assessment is based on ecosystem knowledge, not a fresh check.
- **Lockfile:** present, consistent (`--locked` build passes), and will be committed. CI uses `--locked` (`ci.yml:43-49`).
- **`cargo audit`: NOT RUN. It is not installed**, and installing it was outside this audit's permissions. **Vulnerability status of the 54 locked packages is unverified.** A clean compile proves nothing about advisories.
- **Workflow (M6, Medium):** `security-audit.yml:41` runs plain `cargo audit`, which fails only on vulnerability advisories. Advisories for unmaintained, unsound or yanked crates are warnings and exit 0, so the scheduled run never surfaces them. That conflicts with `08-security-privacy.md:44` ("fix or document every advisory"). The `cargo-audit` version is unpinned (`taiki-e/install-action@v2` installs the latest).
- **Third-party binaries:** `taiki-e/install-action` downloads a prebuilt `cargo-audit` with checksum verification (the action's documented behaviour; not verified here). No `curl | sh` appears in any repository file.
- **Not verified:** on `ubuntu-latest`, `cargo audit` runs through the rustup proxy, which with `rust-toolchain.toml` present may first download 1.100.1 plus components. This adds time but is not a correctness issue.

---

## 11. GitHub Actions review

**No workflow has ever run.** The remote is empty, so there are no runs. The YAML parses (Ruby `YAML.load_file`), but valid YAML is not evidence that a workflow works.

| Aspect | `ci.yml` | `security-audit.yml` |
|---|---|---|
| Triggers | `push` to `main`, all `pull_request` | `push`/`pull_request` on `**/Cargo.toml`, `Cargo.lock`, and the workflow file; weekly cron (Mon 06:00 UTC); `workflow_dispatch`. The first push adds `Cargo.lock`, so it will run |
| Permissions | `contents: read` (top level) | `contents: read` |
| Runner | `macos-latest` (arm64; 10× billing on private repos, free on public) | `ubuntu-latest` |
| Actions | `actions/checkout@v4`, `Swatinem/rust-cache@v2` (**tags, not SHAs**) | `actions/checkout@v4`, `taiki-e/install-action@v2` (**tags**) |
| Secrets | None referenced | None referenced |
| Fork PRs | `pull_request` (not `pull_request_target`): read-only token, no secrets. Safe | Same |
| Commands | `rustup toolchain install` (rustup 1.28+ honours `rust-toolchain.toml`), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo check --workspace --locked`. These match the documentation | `cargo audit` |
| Can write to the repo? | No | No |

Findings:
- **M6 (Medium):** actions are pinned to moving tags, including two third-party actions, and there is no `.github/dependabot.yml` for `github-actions` or `cargo`. Pin full commit SHAs and add Dependabot.
- **L6 (Low):**
  - No `timeout-minutes` (default 360).
  - `cancel-in-progress: true` also cancels consecutive pushes to `main` (`ci.yml:13-14`), and the audit's shared concurrency group lets cron and push runs cancel each other.
  - `rust-cache` saves caches from PR runs (PR-scoped, mostly quota churn; set `save-if` to the main ref).
  - `actions/checkout` keeps the read-only token in `.git/config` (`persist-credentials` defaults to true), where dependency build scripts can read it.
  - `ci.yml`'s `cargo check` is redundant after `clippy --all-targets`.
- **Issue forms:** valid (`name`, `description`, `body` present; `id`s unique; `config.yml` disables blank issues).
  - **L7 (Low):** `security_concern.yml:4` applies label `security`, which does not exist on the remote. The verified label list is `bug, accessibility, documentation, duplicate, enhancement, good first issue, help wanted, invalid, question, wontfix`, so the label will not be applied.
  - **H1:** see §12.
- **PR template:** contains all required sections. Low issues:
  - the security checkbox (`:20`) combines "touches X" with "was reviewed", so an unaffected PR has nothing accurate to tick;
  - the checklist (`:38-41`) omits `--locked`.

---

## 12. Documentation consistency findings

| # | Document | Claim | Actual state | Severity | Recommended correction |
|---|---|---|---|---|---|
| H1 | `SECURITY.md:9-14`; `.github/ISSUE_TEMPLATE/config.yml:3-5`; `security_concern.yml:13-14` | Report privately via `…/security/advisories/new` | `gh api repos/P-Revanth/mac-storage-agent/private-vulnerability-reporting` → `{"enabled":false}`. Reporters reach a dead end; the fallback (`SECURITY.md:14`) is a public issue | **High** (publication) | Enable Private Vulnerability Reporting in the repository settings before pushing, or provide another private channel |
| H6 | `README.md:50`, `system-overview.md:19`, `crate-responsibilities.md:20`, `safety-model.md:21`, `CHANGELOG.md:17`, `adr/0001:36` | Dependency directions are "test-enforced" | Parser bypassable (§7.2); one check is tautological | High | Switch the test to `cargo metadata`, or soften the wording to "checked for the standard manifest form" |
| D1 | `safety-model.md:21` | "scanner, analyzers … have no dependency path to [mutation]" | analyzers → integrations, and integrations will hold mutators (H5) | High (same root cause as H5) | Resolve the H5 design, then update the text |
| D2 | `.claude/rules/03-filesystem-safety.md:46` vs `safety-model.md:25,124`, `crates/cleanup/src/lib.rs:16`, `data-flow.md:110` | Skip the item vs stop the plan on identity mismatch | Contradictory | Medium (M4) | Choose "stop" and align all four |
| D3 | `.claude/rules/03-filesystem-safety.md:76` | `brew cleanup` does not touch the Cellar | It removes old Cellar versions | Medium | Rewrite the rule and fix H3 |
| D4 | `.claude/README.md:80-81` | Shell commands "prompt as usual (subject to each user's own mode)" | Under the user's `auto` mode, unmatched commands are classifier-decided, not prompted (H7) | Medium | State explicitly what happens under `auto` and `acceptEdits` |
| D5 | `.claude/README.md:59`; `code-reviewer.md:3` | Reviewers are read-only and never edit files | Two of the three reviewers have `Bash` (M1) | Medium | Remove Bash or remove the claim |
| D6 | `.claude/rules/07-cli.md:19`; `apps/cli/src/output/mod.rs:3-6` | `--format json` always emits one JSON document | Usage errors (exit 2) emit plain text on stderr and nothing on stdout | Low (L2) | Qualify the claim, or render clap errors as JSON |
| D7 | `scripts/check.sh:2` | Runs "in the same order as CI" | Same order, but **without `--locked`** (`:20-26`); also `README.md:133-137`, `CONTRIBUTING.md:58-69`, PR template `:38-41`, `run-quality-checks.md:9-11` | Low (L5) | Add `--locked` |
| D8 | `docs/product/roadmap.md:3-4` with `:8` | Each milestone ends with "CI green", and milestone 1 is **Done** | CI has never run | Low (L10) | Mark milestone 1 "done locally; CI pending first push" until the first green run |
| D9 | `CLAUDE.md:17`; `product-scope.md:33` | Supports Apple silicon **and Intel** | CI runs only `macos-latest` (arm64). Intel is untested | Low (L9) | Say "Intel: untested", or add a `macos-13` job later |
| D10 | `safety-model.md:56` | `/usr/local` is SIP-protected | It is not | Low (L11) | Correct the reason column |
| D11 | `privacy-model.md:22-23` | "does not read … `~/.ssh`" | Metadata will be stat'ed under the default config | Low (L14) | "never reads the contents of …" |
| D12 | `safety-model.md:102-103` | The Trash API preserves "Put Back" | Unverified; likely false for `NSFileManager` | Medium (M7) | Mark as an open question; decide in an ADR |
| D13 | `CLAUDE.md` §E | "Avoid duplicate dependency versions" | `syn` 2 and 3 are both present | Low (L4) | Accept with a note, or disable `tracing`'s `attributes` feature |

Checked and found consistent:
- crate names and paths across all docs;
- CLI subcommands, flags and exit codes 0–3 across README, CHANGELOG, rules and code;
- milestone numbering and names (README, roadmap, CLI strings);
- toolchain and edition;
- config draft headers ("not yet loaded");
- ADRs 0001–0003 against the workspace shape (modular monolith, shared core through `macagent-api`, no network code);
- every relative link and path referenced (checked by the earlier consistency pass and spot-checked here);
- `testing-strategy.md:35-46` lists the existing tests accurately.

---

## 13. Quality-check results

All commands ran in the repository root with rustc/cargo **1.100.1**. `scripts/check.sh` was read in full before it was run: it runs only the four cargo commands, plus `npm run` in `apps/desktop/frontend` if a `package.json` exists, which it does not.

Before-and-after `shasum` of all 106 files: **identical**, so no file was modified. Only the ignored `target/` changed.

| Command | Result | Exit | Relevant output |
|---|---|---|---|
| `cargo fmt --all -- --check` | Pass | 0 | No diff |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Pass | 0 | `Finished`, 0 warnings |
| `cargo test --workspace --locked` | Pass | 0 | 13 passed, 0 failed: core 3, CLI unit 2, CLI contract tests 5, architecture 3. 19 empty test harnesses (doc-only crates and doctests) |
| `cargo check --workspace --locked` | Pass | 0 | `Finished` |
| `scripts/check.sh` | Pass | 0 | `All checks passed.` Frontend step skipped (no `package.json`) |
| `cargo run -p macagent-cli -- --help` | Pass | 0 | Lists 9 subcommands and the global options |
| `cargo run -p macagent-cli -- --version` | Pass | 0 | `macagent 0.1.0` |
| Additional CLI probes (§8) | As expected | 2/3/1 | See §8 |
| `settings.json` against the published schema | Pass | — | 0 errors |
| YAML parse (6 files), TOML parse (3), frontmatter parse (18) | Pass | — | — |
| `cargo audit` | **Skipped** | — | Not installed; installing was not permitted |
| GitHub Actions | **Not run** | — | No remote runs exist |

Limitations:
- The builds were incremental: `target/` already existed and `cargo clean` was not run, to keep side effects minimal. Cargo replays cached diagnostics, so cached warnings would still have appeared.
- The tests do not exercise any filesystem-safety behaviour, because none exists.

---

## 14. Findings by severity

**Critical: 0.** No finding involves executable code that can lose data or leak secrets today. The two draft tool rules (H2, H3) were proposed as Critical by the safety reviewer and are rated High here *only* because no code loads `config/cleanup_rules.toml`. They must not be implemented as written.

**High (10)**

| ID | Finding | Location |
|---|---|---|
| H1 | Private vulnerability reporting disabled while SECURITY.md depends on it | `SECURITY.md:9-14`, `ISSUE_TEMPLATE/config.yml:3-5` |
| H2 | `docker image prune --all --force`: whole-daemon, beyond approval, possibly remote | `config/cleanup_rules.toml:66-74` |
| H3 | `brew cleanup --prune=all` removes Cellar versions; risk "safe"; conflicts with `/usr/local` protection | `config/cleanup_rules.toml:56-64` |
| H4 | Tool-method actions have no defined validation | `config/cleanup_rules.toml:13-21`, `safety-model.md:69-85` |
| H5 | Planned mutators in integrations, which analyzers depend on; cannot require a validated plan | `crates/integrations/src/lib.rs:14-22`, `architecture.rs:22-25` |
| H6 | Architecture test bypassable and overclaimed as enforcement | `tests/integration/architecture.rs:57,72-87,131-142` + 6 documents |
| H7 | Permission deny/ask rules bypassable; under `auto` mode the classifier decides force-push and `rm` variants | `.claude/settings.json:12-19,29-32` |
| H8 | Execution-time re-validation limited to identity, which is meaningless for directories; Trash vs per-entry conflict | `safety-model.md:14`, `data-flow.md:109-110`, rule 03:46,69 |
| H9 | `**/node_modules` rule overbroad (cloud storage, extensions, global installs) | `config/cleanup_rules.toml:36-44` |
| H10 | Protected-path gaps (CloudStorage, Group Containers, `/opt/homebrew`, `/Library`, other users, `~/.Trash`, own DB, VMs, `.git`, CoreSimulator, Archives, credential directories) | `config/exclusions.toml` |

**Medium (13):**
- M1 agent least privilege
- M2 partial secret denies
- M3 deny/ask coverage gaps and obstructions
- M4 skip vs stop
- M5 approval and `ValidatedPlan` forgeability unspecified
- M6 audit failure policy, unpinned actions, no Dependabot
- M7 Trash / Put Back claims and FFI decision
- M8 roots and configuration can widen eligibility
- M9 normalisation, case and firmlinks unspecified
- M10 hashing of dataless or protected content
- M11 tool invocation side effects and PATH
- M12 rule 03 path scope gaps
- M14 audit log fail-closed behaviour undefined

**Low (14):**
- L1 `scheduled_tasks.lock` not in `.gitignore`
- L2 JSON contract on usage errors
- L4 duplicate `syn`
- L5 `--locked` missing outside CI
- L6 workflow timeouts, concurrency, caching, credentials
- L7 missing `security` label
- L9 Intel untested
- L10 roadmap "CI green"
- L11 `/usr/local` SIP claim and the rule 03 Homebrew wording
- L13 commands and agents assume `main`
- L14 privacy wording on `~/.ssh`
- L15 CLI flag test gaps
- L16 reclaimed-space measurement in Trash mode
- L17 undefined review/confirmation terms

**Informational:**
- MIT is standard and consistent.
- The public handle appears in 7 places.
- No secrets were found; the scan was regex-only.
- No hooks.
- Fork-PR safety is OK.
- rustup auto-install was verified.
- Issue-form schema is valid.
- `$ARGUMENTS` has no framing.
- `code-reviewer` overlaps `rust-architect`.
- The JSON output has no schema version.

---

## 15. Recommended corrections, in priority order

**Before public push**
1. **Enable Private Vulnerability Reporting** on GitHub (Settings → Code security), or give `SECURITY.md` a working private channel (H1). *This is a repository setting, not a file change.*
2. **Rewrite the two tool rules** in `config/cleanup_rules.toml` (H2, H3):
   - per-item `docker image rm <id>` with a pinned Docker context;
   - Homebrew cache cleaned through Trash of `$(brew --cache)` entries, or a cache-only command, at risk `low`.
   - If not rewritten now, remove them from the draft and keep a TODO in the safety model.
3. **Correct the enforcement claims** (H6), or replace the parser with `cargo metadata`. The latter is preferred and small: `serde_json` is already a workspace dependency.

**Before relying on Claude Code in `auto` mode (recommended before push)**
4. Harden `.claude/settings.json` (H7, M2, M3):
   - add a PreToolUse hook that parses `git push` and `rm` arguments, or at least broader deny patterns (`git * push *--force*`, `git push *+*`, `rm -r*`, `rm -R*`, `*/rm *`, `find * -delete*`);
   - add `gh api *` and `gh repo *` to `ask`;
   - replace `diskutil *` with specific destructive subcommands;
   - fix the `tmutil` pattern;
   - use `**/.env` and `**/.env.*`;
   - add the missing credential paths.
   - Update `.claude/README.md` to describe `auto`-mode behaviour.
5. Remove `Bash` from `code-reviewer` and `rust-architect`, or drop the "read-only" claims. Constrain `test-engineer` (hook or prose plus review) (M1).
6. Add `.claude/scheduled_tasks.lock` to `.gitignore` (L1).

**Before milestone 2 (scanner)**

7. Specify in the safety model and an ADR:
   - Unicode and case normalisation;
   - firmlink handling and `cross_filesystems` semantics for `/`;
   - canonicalisation of scan roots (`/etc`, `/tmp`);
   - hard-link de-duplication in folder totals;
   - dataless detection *at scan time*;
   - TCC prompt behaviour (M9, M10).
8. Close the protected-path gaps (H10). Decide how built-in and user exclusions merge (M8).

**Before milestone 5–6 (recommendation, safety, cleanup)**

9. Split integrations into query and execute, or move execution into cleanup (H5).
10. Define tool-action validation: argv, absolute executable, working directory, environment, per-item targets (H4, M11).
11. Define directory verification and the "stop" semantics. Reconcile the per-entry requirement with an atomic Trash rename (H8, M4).
12. Define the approval token, the hash contents, non-deserialisable `ValidatedPlan`, and native (non-webview) approval in the desktop app (M5).
13. Choose the Trash mechanism and dependency in an ADR. Verify Put Back behaviour (M7).
14. Make the audit log fail-closed (M14).
15. Tighten `**/node_modules` (H9).

**Housekeeping (any time)**

16. Add `--locked` to `check.sh`, README, CONTRIBUTING, the PR template and `/run-quality-checks` (L5).
17. Workflows: pin SHAs, add Dependabot, use `cargo audit --deny warnings` with an `audit.toml` (or cargo-deny), add timeouts, set `cancel-in-progress` only for PRs, set `save-if` and `persist-credentials: false` (M6, L6).
18. Create the `security` label (L7). Fix the factual and wording issues D6–D13.

---

## 16. Initial commit readiness decision

**APPROVED for a local commit, with conditions.**

- **No blocking issue for a local commit.** There are no secrets, binaries or personal paths. All quality gates pass. Nothing executable can modify the filesystem, and the commit is local and reversible.
- **Conditions:**
  - (a) The owner confirms MIT and the copyright holder `P-Revanth`.
  - (b) Item 6 (`.gitignore` for `scheduled_tasks.lock`) is recommended before committing, so the ignore rule travels with the repository. It is not blocking, because the file is excluded locally.
  - (c) The commit message should not describe the architecture test as full enforcement.

## 17. Public push readiness decision

**NOT APPROVED YET.**

Blocking for publication:
1. **H1:** the published vulnerability-reporting path does not work.
2. **H2/H3:** a public "safety-first" project should not publish draft rules whose commands contradict its own safety policy and would destroy data beyond the user's approval. Rewriting them, or removing them from the draft, is a small change.
3. **H6:** six public documents claim enforcement that the test does not provide. Fix the test or the claims.

Strongly recommended before publication, but not blocking:
- H7, M1 and M2 (Claude Code permission hardening). These affect the maintainer's own safety, not repository users, so they do not gate publication.

Safe to defer to later milestones: H4, H5, H8, H9, H10 and M4–M14. Each is a specification gap for code that does not exist yet, provided they are tracked (for example as issues) and resolved before the milestone that implements them.

Once items 1–3 are resolved, the repository is suitable for a public push.

---

## 18. Explicit limitations and checks not performed

- **Not installed, so not run:** `cargo audit`, `cargo deny`, `gitleaks`, `trufflehog`, `detect-secrets`, `osv-scanner`, `actionlint`, `shellcheck`, `zizmor`. Dependency vulnerability status is **unverified**. Secret scanning was regex-only. Workflow and shell linting were not performed beyond YAML parsing and manual reading.
- **GitHub Actions never executed.** Correctness on GitHub runners (toolchain install, cache, `cargo audit` behaviour) is unverified.
- **Claude Code permission matching** was assessed against the documented semantics, not by trying each bypass. Executing force pushes or `rm` variants would have violated this audit's constraints.
- **Behaviour of external tools** (`brew cleanup` touching the Cellar, `docker image prune --all`, npm cache resolution) is stated from their documented behaviour, not executed. Specific points marked UNVERIFIED: `brew` autoremove, `NSFileManager` Put Back, rustup proxy downloads on the audit runner.
- **No filesystem-safety behaviour could be tested**, because none is implemented. The §9 conclusions concern the specification only.
- **Builds were incremental** (no `cargo clean`).
- **Intel macOS, older macOS versions and other runners were not tested.**
- **Independence is partial:** the auditing session also authored the repository. Two subagent reviewers were used for independent reads. Their findings were included only after being checked against the files; one reviewer claim (rule 08 missing member manifests) was checked and rejected.
- **License suitability** is an engineering assessment, not legal advice.

---

## 19. Remediation record (2026-12-08)

Scope: the findings the owner authorised for fixing: H1 (documentation only), H2, H3, H6, L1, H7, M1, and the parts of M2/M3 that fall under permission hardening. Authorisation covered repository files only. **Nothing was staged, committed or pushed, and no GitHub setting was changed.** `git log` still reports "your current branch 'main' does not have any commits yet".

### 19.1 Status of findings

| ID | Original finding | Status | What changed |
|---|---|---|---|
| H1 | Private vulnerability reporting disabled | **Open: manual action required** | Not changeable from the repository. `SECURITY.md` and the issue-template link are unchanged and correct *once the feature is enabled*. See §19.6. Last observed state (GitHub API, original audit): `{"enabled":false}`. **Not re-checked during remediation**: the new `ask` rule for `gh api` would have prompted the owner. Do not treat it as enabled until verified |
| H2 | `docker image prune --all --force` draft rule | **Fixed** | Rule removed from `config/cleanup_rules.toml`. Replaced by a comment explaining why, plus the requirements any future tool rule must meet |
| H3 | `brew cleanup --prune=all` presented as cache cleanup | **Fixed** | Rule removed. `brew cleanup` is now described everywhere as *not* cache-only: rule 03, the safety model and the `/usr` reason in `config/exclusions.toml` |
| (scope extension) | `npm cache clean --force` draft rule | **Removed** | Not listed in the remediation request, but it breaks the same requirements: `--force`, a whole-cache scope, a cache location chosen by `.npmrc`, and no validation model (H4). Removed for consistency, so **no `method = "tool"` rule remains**. Easy to restore if the owner disagrees |
| H4 | Tool actions have no validation model | **Partially addressed** | `docs/security/safety-model.md` has a new section, "Tool-managed storage", marked **Status: open**. It lists the six mandatory requirements and says no tool rule may exist until the model is accepted in an ADR. The model itself is still not designed |
| H6 | Architecture test bypassable and overclaimed | **Fixed** | Test rebuilt on `cargo metadata` (§19.3). Enforcement wording corrected in the six documents plus four more (§19.2) |
| D1 | `safety-model.md:21` "no dependency path to mutation" | **Wording fixed**; H5 still open | The Architecture row now separates the review-only rule (only cleanup mutates) from what the test checks. It names the open analyzers → integrations gap |
| L1 | `scheduled_tasks.lock` not in `.gitignore` | **Fixed** | Added to `.gitignore:69`. Verified in §19.4 |
| H7 | Deny/ask rules bypassable | **Mitigated, not closed** | Patterns rewritten with leading wildcards. All 7 live probes behaved as expected (§19.4). Residual gaps are documented in `.claude/README.md`: commands built at run time, aliases, scripts, other interpreters. The rules are a safety net, not a boundary |
| M1 | Reviewers with Bash; test-engineer unrestricted | **Fixed**, with one limitation | `code-reviewer` and `rust-architect` now have `Read, Grep, Glob` only. `test-engineer` Edit/Write is limited to test files by a `PreToolUse` hook, verified live (§19.4). Its Bash is still unrestricted apart from the project deny rules and its instructions |
| M2 | Partial secret denies | **Improved** | `**/.env`, `**/.env.*`, `**/*.pem`, `**/*.p12`, plus `~/.kube`, `~/.config/gh`, `~/.config/gcloud`, `~/.docker/config.json`, `~/.cargo/credentials*`, `~/.netrc`, `~/.git-credentials`, `~/.npmrc`. Still open: Bash readers Claude Code does not recognise (`grep -r`, scripts) are not covered, and `.env.example` is blocked too |
| M3 | Deny/ask gaps and obstructions | **Mostly fixed** | Added: `tmutil delete*` (now matches `deletelocalsnapshots`), `tmutil thin*`, `gh api`/`gh repo` (ask), Docker `prune`/`rm`/`rmi`/`image rm`/`volume rm`, `brew cleanup`/`uninstall`/`autoremove`, `npm cache clean`, `simctl delete`/`erase`, `git branch -D`, `git stash drop`/`clear`. **Kept on purpose:** every `diskutil` command is still denied, including read-only ones (the owner can run `! diskutil list`), and so is `git clean -n` (the owner can run it manually) |
| D3 / L11 (Homebrew part) | Rule 03 said `brew cleanup` does not touch the Cellar | **Fixed** | Rule 03 rewritten. The `/usr/local` "SIP-protected" error (L11) is **not** fixed |
| D4, D5 | `.claude/README.md` claims about prompting and read-only reviewers | **Fixed** | README rewritten: agent tool table, what `auto` mode does, matching semantics, known gaps and false positives, hooks section |

### 19.2 Files changed

The baseline is the original audit checksums (106 files). Diff result: **23 modified, 3 added, 0 removed**, plus this report. Every change is listed below; no other file changed.

| File | Change |
|---|---|
| `tests/integration/architecture.rs` | Rewritten: `cargo metadata` graph, `ALLOWED` unchanged, new matrix checks, documented limitations |
| `tests/integration/architecture/graph.rs` | **New.** Graph loading, parsing and checking, with 7 unit tests |
| `tests/integration/architecture/fixtures.rs` | **New.** 13 end-to-end tests on generated workspaces |
| `tests/Cargo.toml` | `serde_json` dev-dependency. It was already a workspace dependency and in the lockfile |
| `Cargo.lock` | Adds `serde_json` to the dependency list of `macagent-integration-tests`. **No new packages** (54 before, 54 after) |
| `config/cleanup_rules.toml` | Docker, Homebrew and npm tool rules removed; explanation and requirements added; `tool_command` marked provisional |
| `config/exclusions.toml` | `/usr` reason no longer says `brew cleanup` reclaims space |
| `docs/security/safety-model.md` | Architecture row (H6/D1), `/usr` row, risk-table wording, Trash section, and the new "Tool-managed storage" section |
| `.claude/rules/03-filesystem-safety.md` | Tool-managed storage section rewritten with the requirements |
| `README.md`, `docs/architecture/system-overview.md` (2 places), `docs/architecture/crate-responsibilities.md` (2 places), `CHANGELOG.md`, `docs/adr/0001-modular-monolith.md` (2 places) | **The six H6 documents.** "Enforced" replaced by a precise description of what the test checks and what it cannot see |
| `CLAUDE.md` §C, `CONTRIBUTING.md`, `docs/engineering/testing-strategy.md` | Same correction where these also described the test |
| `.gitignore` | `.claude/scheduled_tasks.lock` |
| `.claude/settings.json` | Deny and ask rules rewritten; `PreToolUse` hook added |
| `.claude/hooks/test-engineer-write-guard.sh` | **New.** Write guard (mode 755) |
| `.claude/agents/code-reviewer.md`, `rust-architect.md` | Bash removed; instructions say the caller supplies command output |
| `.claude/agents/test-engineer.md` | Write scope, Bash usage rule, description |
| `.claude/agents/filesystem-safety-reviewer.md` | Scope-wide tool commands and broad flags flagged CRITICAL |
| `.claude/commands/review-architecture.md` | Main session collects the diff and cargo output for the shell-less architect |
| `.claude/README.md` | Agents, settings and hooks sections |

Not touched: the `Cargo.toml` comments `# (enforced by tests/integration/architecture.rs)` in member manifests. That wording is now accurate for Cargo dependency edges, which is all those comments refer to.

### 19.3 Implementation: architecture test (H6)

- **Source of the graph.** The test runs `cargo metadata --format-version 1 --all-features --offline` (with `--locked` for the real workspace). Edges come from Cargo's own resolver (`resolve.nodes[].deps[]` with `dep_kinds`). Package IDs are mapped to package names, which makes **renames** irrelevant.
  - `--all-features` includes optional dependencies.
  - Without `--filter-platform`, dependencies for every target are included.
  - `--offline` keeps the test network-free. `--locked` stops it from rewriting `Cargo.lock`.
  - The cargo binary is the one running the tests (`$CARGO`).
- **Checks.** A violation is reported when:
  - a member has no rule, or a rule names a crate that is not a member;
  - any normal, build or dev edge, on any platform, is not allowed for its source crate;
  - a package outside the workspace depends on a member (which could relay a forbidden edge);
  - `ALLOWED` names an unknown crate, has a cycle, or lets an engine crate depend on `macagent-api` or `macagent-cli`.
  - The old tautological check is replaced by these matrix checks, which are documented as checks of the table.
- **Strictness compared with before:** stricter, not weaker. Dev dependencies were previously unchecked and are now checked. `ALLOWED` is unchanged.
- **Non-vacuity.** `metadata_sees_the_whole_workspace` asserts all 12 members and the known edge `macagent-cli → macagent-api`.
- **Fixture tests.** The 13 fixture tests write small workspaces under `CARGO_TARGET_TMPDIR` (inside `target/`) and run real `cargo metadata` on them. The `tempfile` crate is not yet a workspace dependency, and adding it was not authorised. Forms covered:
  - *Should fail:* inline; `workspace = true`; renamed (`tidy = { package = "macagent-cleanup", … }`); `[dependencies.macagent-cleanup]` table; quoted key; header with a trailing comment; `[target.'cfg(target_os = "macos")'.dependencies]`; `optional = true`; build dependency; dev dependency; new member added through a `members` glob alongside a different `default-members`.
  - *Should pass:* an allowed path dependency, and `macagent-core.workspace = true` (the old parser rejected this valid form).
- **Mutation check against the real workspace.** The workspace was copied to the scratch directory, outside the repository. Two edges were injected:
  - `macagent-scanner → macagent-cleanup`, as a renamed, target-specific dependency;
  - `macagent-core → macagent-api`, in table form.

  `workspace_respects_dependency_matrix` failed and reported both. The old parser would have missed both.
- **Limitations** (written in the test's module docs and in `crate-responsibilities.md`):
  - Only Cargo edges are checked. The test cannot see `std::fs` or `std::process` use, `include!`/`#[path]`, copied source, or third-party crates' own dependencies.
  - It needs the dependencies to be in the local Cargo cache already, which is true after any build.

### 19.4 Tests performed and results

All commands ran on rustc/cargo 1.100.1.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass (exit 0) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Pass (exit 0), 0 warnings |
| `cargo test --workspace --locked` | Pass (exit 0): **34 passed**, 0 failed. Breakdown: core 3, CLI unit 2, CLI contract 5, integration 24 (previously 3) |
| `cargo check --workspace --locked` | Pass (exit 0) |
| `scripts/check.sh` | Pass (exit 0), "All checks passed." |
| Architecture test catches prohibited dependencies | Yes: 11 fixture rejection cases, 6 synthetic-graph cases, and the mutation check (§19.3) |
| `.claude/scheduled_tasks.lock` ignored | `git check-ignore -v` → `.gitignore:69`. Still ignored with `core.excludesFile=/dev/null`, so this does not rely on `.git/info/exclude`. File content unchanged (same SHA-1 before and after) |
| No unsafe Docker/Homebrew examples remain | Searched for `prune`, `--force`, `cache clean`, `tool_command` and `brew`. All remaining hits are prohibitions, explanations or deny patterns. No `tool_command` is left in any rule |
| `settings.json` schema | 0 errors against the current `https://json.schemastore.org/claude-code-settings.json`, re-fetched and identical to the audit copy |
| Agent frontmatter | All 4 parse as YAML. Keys are `name`, `description`, `tools`. Tools as listed in §19.1 |
| Deny rules, live | Probed with harmless `echo <text>` commands in this session. **Denied:** `git -C . push --force`, `/bin/rm -rf …`, `bash -c "git push origin +main"`, `find . -name x -delete`, `sudo -n true`. **Allowed, as intended:** `docker run --rm -it img`, `rm -f probe.txt`, `git status` |
| Deny false positives, observed | Two of the remediation's own `grep` commands were denied because their text contained `brew cleanup`, and `git -E … clean` from `--exclude-dir=.git -E "…clean…"`. That confirms the documented false-positive class |
| Write-guard hook, script | 13 input cases. The test-engineer agent is blocked for `docs/`, production `src/`, every `Cargo.toml`, `Cargo.lock`, `.claude/`, paths containing `..`, paths outside the project, unparseable input, and a missing script (`\|\| exit 2`). It is allowed for `tests/**` and `*/tests.rs`. Other callers pass through |
| Write-guard hook, live | Temporary logging (removed afterwards) showed the hook **runs** for main-session edits (`agent_type` empty, so it passes) and for test-engineer writes (`agent_type=test-engineer`). An allowed write to `tests/fixtures/` succeeded. **A live block was not observed:** when asked, the test-engineer agent declined to attempt an out-of-scope write, as its new instructions require. The blocking path is verified by the script tests only |
| Frontmatter hook (first design) | Two live probes: the agent wrote to `docs/` **unblocked**, and the hook never ran, even with a fail-closed wrapper. That design was abandoned for the settings-level hook. The cause is not established |
| Unrelated changes | None. All 4 probe files created during hook testing were deleted after checking their content (`probe`) |

### 19.5 Findings that remain unresolved

- **Before public push:** H1 (manual; §19.6). Owner confirmation of MIT and of the holder name `P-Revanth`.
- **Before milestone 2 (scanner):** M9, M10, H10, M8, and the specification items in §15 items 7–8.
- **Before milestones 5–6:**
  - H4: the tool-action validation model (now an explicit open section);
  - H5: integrations mutators reachable from analyzers;
  - H8: directory identity and the Trash conflict;
  - H9: `**/node_modules` scope;
  - M4: skip vs stop;
  - M5: approval token;
  - M7: Trash "Put Back";
  - M11: tool PATH and side effects;
  - M14: audit fail-closed.
- **Housekeeping:**
  - M6: workflow pinning, Dependabot, `cargo audit --deny warnings`;
  - M12: rule 03 path scope;
  - L2, L4, L5 (`--locked` in `check.sh` and docs), L6, L7 (`security` label), L9, L10, L13–L17;
  - L11: the `/usr/local` SIP claim.
- **Residual from H7/M2/M3:**
  - Pattern rules cannot stop commands built at run time, aliases, scripts or other interpreters.
  - `test-engineer` Bash is not path-restricted.
  - `diskutil` and `git clean -n` are blocked even though they are harmless.
  - `.env.example` is unreadable to Claude.
  - For a real boundary, use Claude Code's sandbox.
- **Not run (unchanged from §18):** `cargo audit` and other scanners are not installed. GitHub Actions have never run.

### 19.6 Manual GitHub actions required (owner)

1. **Enable private vulnerability reporting:** repository → *Settings* → *Code security* (*Security* on some accounts) → *Private vulnerability reporting* → *Enable*.
   - Verify afterwards with `gh api repos/P-Revanth/mac-storage-agent/private-vulnerability-reporting`. The expected result is `{"enabled":true}`.
   - Until verified, `SECURITY.md` and the issue-template contact link lead to a disabled page.
2. Recommended, not blocking: create a `security` label so `security_concern.yml` can apply it (L7).

### 19.7 Updated readiness verdict

| Decision | Verdict |
|---|---|
| Initial local commit | **APPROVED, with one condition:** owner confirmation of MIT and the holder name. Condition (b) from §16 is met (`.gitignore`). For condition (c), the commit message should describe the architecture test as checking Cargo dependency edges via `cargo metadata`, not as full enforcement |
| Public push | **NOT APPROVED until H1 is enabled and verified.** The other two blockers from §17 (H2/H3 and H6) are fixed and verified. Once private vulnerability reporting is confirmed enabled and MIT is confirmed, the repository is suitable for a public push. The deferred items in §19.5 should be tracked as issues |

---

## 20. Release verification note (2026-12-08)

Final pre-release verification ran before the initial commit. Sections 1–19 are kept as the historical record. This section supersedes them where they differ.

### 20.1 GitHub private vulnerability reporting: verified enabled

`GET https://api.github.com/repos/P-Revanth/mac-storage-agent/private-vulnerability-reporting` (read-only, unauthenticated) returned `{"enabled": true}` on 2026-12-08. H1 is **resolved**. `SECURITY.md` and the issue-template contact link now lead to a working private channel. The "Open: manual action required" status in §19.1, and the H1 conditions in §17 and §19.7, describe the state before the owner enabled the setting.

### 20.2 Blockers found during final verification, and their fixes

1. **Local account path in this report.** §13 originally named the absolute path of the auditing machine's working directory, including the macOS account name. It now reads "in the repository root". A whole-word search of the repository for the account name and host name finds nothing, and no other personal path exists.
2. **The architecture test would have failed on a clean CI runner.**
   - *Cause.* The §19 version ran `cargo metadata --all-features --offline`. A full resolve needs every package in `Cargo.lock`, including Windows-only `windows-sys`/`windows-link`. A macOS build never downloads those. The test passed locally only because those crates were already in the local Cargo cache.
   - *Reproduction.* A cache without them (index intact) built the workspace, then failed 2 tests with `failed to download windows-link v0.2.1`.
   - *Fix.* The test now reads the dependency declarations Cargo parses from each member's manifest: `cargo metadata --format-version 1 --no-deps --offline --locked`. This supersedes the "Source of the graph" description in §19.3. Nothing is resolved or downloaded.
   - *Matching.* Declarations are matched to members by path, not by name. Two declarations replace the earlier external-package check:
     - a path dependency outside the workspace;
     - a workspace crate's name from a registry or git source.
   - *Unchanged.* `ALLOWED` is unchanged. Every previous detection is kept: renamed, `workspace = true`, table and quoted forms, platform-specific, optional (now checked whether or not a feature enables it), build and dev dependencies, members without rules, stale rules, and the matrix cycle and interface checks.
   - *Limitation, now explicit in the test and in `crate-responsibilities.md`.* The test validates declared dependency boundaries. It does not prove what an allowed dependency, or `std`, does at runtime. Third-party crates' own dependencies are not resolved.
3. **Stale status in this report.** This section fixes it.

### 20.3 Verification after the fixes

| Check | Result |
|---|---|
| `cargo metadata --no-deps --offline --locked` with an **empty** `CARGO_HOME` and `CARGO_NET_OFFLINE=true` | Exit 0, 12 members, `resolve: null`, 0 files written to the empty Cargo home |
| Fresh-runner simulation (new target directory, so fixtures are created from scratch; cache holding only the 38 crates a macOS build uses, Windows-only crates removed, index intact; offline) | fmt exit 0; clippy `--locked -D warnings` exit 0 with 0 warnings; test `--locked` exit 0, **36 passed**, 0 failed; check `--locked` exit 0. No Windows crate was fetched |
| Fixture tests (13 earlier forms plus 2 new: path dependency outside the workspace, workspace crate name from git, parsed offline without fetching) | 15 of 15 pass |
| Mutation check on a scratch copy of the real workspace (pinned toolchain, CI-like cache, offline) | All 7 injected violations reported: renamed platform-specific `scanner → cleanup`; table-form `core → api`; inherited dev `classifier → cleanup`; quoted build `recommendation → database`; optional `database → cli`; new member `macagent-newcrate` without a rule; excluded `relay` path dependency of `safety` |
| Local `cargo fmt --all -- --check` / `clippy --workspace --all-targets --locked -- -D warnings` / `test --workspace --locked` / `check --workspace --locked` / `scripts/check.sh` | All exit 0; clippy 0 warnings; **36 tests passed** (core 3, CLI unit 2, CLI contract 5, integration 26) |

### 20.4 Status

- Blockers from §17: H1 resolved (§20.1); H2/H3 and H6 fixed (§19, §20.2).
- Open: the deferred items in §19.5. GitHub Actions have not run yet; the first push will trigger them, and their result is unverified until then. `cargo audit` has not run locally.
