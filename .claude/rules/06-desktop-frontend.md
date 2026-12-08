---
paths:
  - "apps/desktop/**"
---

# Desktop frontend rules (Tauri 2 + React + TypeScript + Tailwind)

The desktop app is not scaffolded yet (milestone 8). These rules apply from the first commit.

## Boundaries
- The frontend renders state and collects user intent. **No business logic**: no size
  calculations, risk decisions, path filtering or cleanup sequencing in TypeScript.
- Tauri Rust commands in `apps/desktop/src/` are thin adapters over `macagent-api`.
- No unrestricted filesystem or shell access from frontend code: do not enable `fs`, `shell`
  or `process` plugins for the webview. Capabilities in `apps/desktop/capabilities/` grant
  only the specific custom commands the UI needs.
- Cleanup from the UI goes through the same plan → safety → explicit approval flow as the CLI.

## TypeScript
- `strict: true`, no `any` (use `unknown` + narrowing), no non-null assertions without reason.
- Tauri command payloads/results are typed once in `frontend/src/types/` and called only via
  `frontend/src/services/` wrappers (generate types from Rust when tooling is chosen — ADR).
- Handle every command error explicitly; show actionable messages.

## Structure (feature-based)
- `app/` (shell, routing, providers) · `features/<feature>/` (scan, recommendations, cleanup,
  history — components, hooks and state local to the feature) · `components/` (shared,
  presentational) · `hooks/` · `services/` (IPC) · `stores/` (global state only when shared) ·
  `types/` · `styles/`.
- Components are small and presentational where possible; side effects live in hooks/services.

## Design system and accessibility
- One Tailwind theme (tokens for colour, spacing, type). No ad-hoc hex values in components.
- Semantic HTML, keyboard navigation for every action, visible focus, labels for controls,
  WCAG AA contrast, respects reduced motion and dark mode.
- Destructive actions: distinct styling, confirmation dialog stating exactly what happens
  (Trash vs permanent, item count, estimated size).

## Checks
- `scripts/check.sh` already runs the frontend `typecheck`, `lint` and `test` scripts once
  `apps/desktop/frontend/package.json` exists; define those scripts, and add frontend jobs
  (including `build`) to CI when the frontend is scaffolded.
