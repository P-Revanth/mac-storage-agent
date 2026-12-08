# `.claude/` — Claude Code project configuration

This directory configures how Claude Code works in this repository. It is shared through git,
so every contributor (and every Claude session) gets the same rules, agents and commands.
Personal overrides go in `.claude/settings.local.json` (gitignored), never here.

```text
.claude/
├── settings.json   Project permissions (shared, committed)
├── rules/          Path-scoped engineering rules, auto-loaded by Claude Code
├── agents/         Specialized review/test subagents
├── commands/       Reusable slash commands
└── README.md       This file
```

The root `CLAUDE.md` is the engineering constitution and is always loaded. Everything here
refines it; nothing here may contradict it.

## Rules (`rules/`)

Claude Code discovers every `.md` file in `.claude/rules/` automatically. Each rule here has
YAML frontmatter with a `paths:` list of globs; the rule is loaded only when Claude reads or
edits a matching file, so specialised guidance does not crowd every session.

| File | Loaded when working on |
|------|------------------------|
| `01-rust.md` | any `*.rs` or `Cargo.toml` |
| `02-architecture.md` | manifests, `crates/`, `apps/`, architecture docs, ADRs |
| `03-filesystem-safety.md` | scanner, analyzers, safety, cleanup, integrations, api, tests, config, desktop capabilities |
| `04-testing.md` | `tests/`, `apps/*/tests/`, `crates/*/tests/` |
| `05-database.md` | `crates/database/`, `*.sql` |
| `06-desktop-frontend.md` | `apps/desktop/` |
| `07-cli.md` | `apps/cli/` |
| `08-security-privacy.md` | `crates/`, `apps/`, `config/`, Cargo files, workflows |
| `09-documentation.md` | any `*.md`, `docs/` |

`paths` is the only frontmatter key Claude Code reads from a rule. If the YAML fails to parse,
the rule loads unconditionally (run `claude --debug` to see the parse error).

## Agents (`agents/`)

Four subagents, each with a narrow role and a constrained tool list:

| Agent | Role | Tools |
|-------|------|-------|
| `rust-architect` | Crate boundaries, dependency direction, API design, performance, dependencies | Read, Grep, Glob, Bash |
| `filesystem-safety-reviewer` | Strict review of anything that touches the filesystem, paths, cleanup or external tools | Read, Grep, Glob (read-only) |
| `test-engineer` | Designs and writes tests and temp-dir fixtures; does not change production code | Read, Grep, Glob, Edit, Write, Bash |
| `code-reviewer` | General correctness, security, complexity, architecture and test review of a diff | Read, Grep, Glob, Bash |

Invoke them by asking for them by name, for example:

- "Use the filesystem-safety-reviewer agent to review `crates/cleanup`."
- "Have the test-engineer agent add symlink edge-case tests for the scanner."

Claude may also delegate on its own when an agent's description matches the task (the safety
reviewer is described as "use proactively" for filesystem changes). They report findings with
severity and `file:line`.

| Agent | Tools | Write access |
|---|---|---|
| `rust-architect`, `code-reviewer`, `filesystem-safety-reviewer` | Read, Grep, Glob | None. No shell, so they cannot modify anything; the caller runs `git diff`, cargo and other commands and passes the output in |
| `test-engineer` | Read, Grep, Glob, Edit, Write, Bash | Edit/Write limited to test files by a PreToolUse hook (`hooks/test-engineer-write-guard.sh`): `tests/**`, `crates/*/tests/**`, `apps/*/tests/**`, `*/tests.rs` under `crates/` or `apps/`; never `Cargo.toml`/`Cargo.lock`. Its Bash is **not** restricted by the hook (only by its instructions and the project deny rules) |

All agents run under the same project permission rules as the main session; none is granted
extra permissions.

## Commands (`commands/`)

Type `/` in Claude Code to see them.

| Command | What it does |
|---------|--------------|
| `/project-status` | Inspects the repo and reports architecture, implemented/pending modules, build and test status, tech debt and the next task |
| `/review-architecture [range\|path]` | Architecture review of recent changes via `rust-architect`, plus the architecture test |
| `/review-safety [range\|path]` | Focused safety review via `filesystem-safety-reviewer` |
| `/run-quality-checks` | Runs fmt, clippy (`-D warnings`), tests, check (and frontend checks once initialised); reports honestly |
| `/create-adr <title>` | Creates the next numbered ADR in `docs/adr/` |

The commands do not pre-approve any shell command (`allowed-tools` is not used), so cargo and
git invocations still go through normal permission prompts. They also avoid the `` !`cmd` ``
pre-execution syntax, which would abort when a command is not pre-approved.

## Settings (`settings.json`)

**These rules are a safety net, not a security boundary.** They match command *text*. They
reduce the chance of an accidental destructive command; they cannot stop a determined or
confused agent. The real protection is the rules in `CLAUDE.md`, review, and your own
permission mode. For an enforced boundary, use Claude Code's sandbox (`/sandbox`).

What the file contains:

- **No `allow` rules.** Nothing is auto-approved by project settings.
- **`deny`** (blocked in every mode, including `auto`; applies to subagents too):
  - reading secrets: `**/.env`, `**/.env.*` (this also blocks `.env.example`), `*.pem`, `*.p12`,
    `~/.ssh`, `~/.gnupg`, `~/.aws`, `~/.kube`, `~/.config/gh`, `~/.config/gcloud`,
    `~/.docker/config.json`, `~/.cargo/credentials*`, `~/.netrc`, `~/.git-credentials`,
    `~/.npmrc`, keychains. A `Read` deny also blocks Edit/Write on the same path, and Claude Code
    applies it to file commands it recognises in Bash (`cat`, `head`, `tail`, `sed`, …), but not
    to every possible reader (`grep -r`, scripts);
  - `sudo`; recursive `rm` (`-r`, `-R`, `--recursive`, in any flag position); `find -delete` and
    `find -exec rm`;
  - force or destructive pushes: `--force*`, `-f`, `+refspec`, `--mirror`, `--delete`, `-d`,
    `:ref`; `git reset --hard`; `git clean` (including the harmless `-n`); `git branch -D`;
    `git stash drop|clear`;
  - Docker prune/`rm`/`rmi`/`image rm`/`volume rm`; `brew cleanup|uninstall|autoremove`;
    `npm cache clean`; `simctl delete|erase`; `tmutil delete*|thin*`; every `diskutil` command
    (including read-only ones such as `diskutil list`: run those yourself with `! diskutil …`).
- **`ask`:** any `git push`, `gh pr create`, `gh pr merge`, `gh release`, `gh repo …` and
  `gh api …` prompt for approval, even in `auto` mode (Claude Code documents that content-matching
  ask rules fall back to a prompt there).
- **`disableBypassPermissionsMode: "disable"`:** bypass-permissions mode cannot be used here.

How matching works, and why patterns start with `*`: a `*` matches any text including spaces,
and deny/ask rules are checked against every subcommand of `a && b`, `a | b`, `$(…)` and
similar. Claude Code strips a few wrappers (`timeout`, `nice`, `nohup`, leading `VAR=x`
assignments, …) but **not** absolute paths (`/bin/rm`), `env`, or `bash -c "…"`. A leading `*`
makes a rule match those forms too, because it matches whatever comes before the command
name, including `bash -c "`.

**Known gaps (not closed by any pattern):** commands assembled at run time (`$CMD`, `eval`,
`xargs` with input from a file, base64), git aliases (`git config alias.p push`), shell
functions, scripts written to disk and then executed, and other programs that delete files
(`python -c`, `perl`, `cargo run` of a deleting binary). Under `auto` mode, commands that match
no rule are decided by Claude Code's classifier, not by a prompt.

**Known false positives:** because the patterns are broad, harmless commands that merely
contain the text are also denied, e.g. `echo "git push --force"`, `grep -r "rm -rf" docs`
(use the Grep tool instead), `git rm -r --cached`, or `git log --grep=push` with `-f` later in
the line. `gh api` reads also prompt.

`deny`/`ask` rules apply immediately; `allow` rules (should any be added) apply only after a
user trusts the folder. Validate after editing: the file must be strict JSON and must validate
against `https://json.schemastore.org/claude-code-settings.json` (the `$schema` key lets
editors check it). Schema validation does not check what a pattern matches; probe new deny
rules with a harmless `echo <command text>`, which should be denied.

## Hooks (`hooks/`)

| Hook | Wired in | Purpose |
|---|---|---|
| `test-engineer-write-guard.sh` | `settings.json` → `hooks.PreToolUse`, matcher `Edit\|Write\|NotebookEdit` | When the caller is the `test-engineer` subagent (`agent_type` in the hook input), blocks edits outside test files and to any `Cargo.toml`/`Cargo.lock`. Other callers pass through. Wired as `sh "…" \|\| exit 2`, so a missing or failing script blocks. Uses `/usr/bin/jq` (bundled with recent macOS). Does not inspect Bash |

The guard was first placed in the agent's frontmatter (`hooks:`), which Claude Code documents,
but two live probes showed it never ran for this project agent, so it lives in `settings.json`.
Project hooks run only after the folder is trusted. Add a hook only with a clear, tested
purpose, and document it here.

## Maintaining this configuration

- Change rules, agents and commands through normal PRs; review them like code.
- Keep rules short and specific. If guidance applies everywhere, it belongs in `CLAUDE.md`;
  if it applies to some paths, put it in a rule with `paths:`.
- When crates or directories move, update the `paths:` globs and the table above.
- When the dependency graph changes, update `tests/integration/architecture.rs`,
  `CLAUDE.md` §C, `02-architecture.md` and `docs/architecture/crate-responsibilities.md`
  together (with an ADR).
- Don't add agents just to have more. Add one only for a recurring task that needs a distinct
  perspective or tool set.
- Never add `allow` rules that auto-approve destructive or outward-facing commands.
