# Mac Storage Agent: Desktop app

**Status: not scaffolded.** This directory holds only this document. The desktop app is **not** a member of the Cargo workspace yet, and no Tauri, React or Node code exists. It will be scaffolded in **roadmap milestone 8 (desktop integration)**, after the engine and CLI are functional.

## Planned stack

- **Tauri 2**: native shell and Rust backend.
- **React + TypeScript**: UI.
- **Tailwind CSS**: styling and design tokens.
- **Vite**: frontend build tool, the Tauri default.

## Intended layout

```text
apps/desktop/
├── Cargo.toml          # Tauri crate (joins the workspace at milestone 8)
├── tauri.conf.json
├── src/                # Rust: Tauri commands. Thin adapters that call macagent-api ONLY.
├── capabilities/       # Tauri 2 capability files with least privilege (see below)
├── icons/              # App icons
└── frontend/
    ├── package.json
    └── src/
        ├── app/        # App shell, routing, providers
        ├── components/ # Reusable, presentational UI components (design system)
        ├── features/   # Feature modules (scan, recommendations, cleanup review, history)
        ├── hooks/      # Shared React hooks
        ├── services/   # Typed wrappers around Tauri `invoke` calls (the only IPC entry point)
        ├── stores/     # Client-side UI state
        ├── types/      # Shared TypeScript types mirroring macagent-api DTOs
        └── styles/     # Tailwind configuration and global styles
```

## Boundaries

- **No business logic in the frontend.** Scanning, analysis, classification, recommendation, safety validation and cleanup all live in the Rust engine behind `macagent-api`. The frontend renders state and collects user intent.
- **Tauri commands are thin.** `src/` converts IPC arguments into `macagent-api` calls and nothing else. Desktop Rust code may depend only on `macagent-api` and `macagent-core`.
- **Least-privilege capabilities.** The frontend gets **no** filesystem, shell or process plugin permissions. Every file operation goes through a typed Tauri command that calls the engine, and the engine enforces the safety model. Each capability added to `capabilities/` must be justified in its PR.
- **Explicit approval.** Destructive actions require the same validated-plan and explicit-approval flow as the CLI. The UI never deletes on a single click.

See `.claude/rules/06-desktop-frontend.md` and `docs/architecture/system-overview.md`.

## Scaffolding plan (milestone 8)

1. Generate the app with the official Tauri 2 tooling (`create-tauri-app`, React + TypeScript template), then move it into the layout above.
2. Add Tailwind CSS and frontend checks (type-check, lint, test) to `package.json`. `scripts/check.sh` runs them automatically once `frontend/package.json` exists.
3. Add `apps/desktop` to `members` in the root `Cargo.toml`.
4. Add `("macagent-desktop", &["macagent-api", "macagent-core"])` to `ALLOWED` in `tests/integration/architecture.rs`.
5. Remove all default filesystem and shell permissions from the generated capabilities.
6. Add the frontend job to CI.
