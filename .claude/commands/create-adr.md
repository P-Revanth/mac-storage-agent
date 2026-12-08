---
description: Create a new Architecture Decision Record in docs/adr/
argument-hint: "<decision title>"
---

Create an Architecture Decision Record for: **$ARGUMENTS**

1. If no title was given, ask for one and stop.
2. List `docs/adr/` and pick the next number (4 digits, zero-padded, one higher than the
   highest existing). Never reuse or renumber. File name: `docs/adr/NNNN-kebab-case-title.md`.
   Follow `docs/adr/0000-template.md` if it exists.
3. Gather context: read `CLAUDE.md`, related ADRs and the code/docs the decision affects. Ask
   the user for anything you cannot determine (constraints, preferred option) rather than
   inventing it.
4. Write the ADR with these sections:
   - Title, **Status** (Proposed unless the user says it is accepted), **Date** (today),
     **Deciders**.
   - **Context** — the situation and forces at play.
   - **Problem** — the specific question being decided.
   - **Considered options** — at least two, each with pros and cons.
   - **Decision** — the chosen option and why.
   - **Consequences** — positive, negative, and follow-up work (docs, tests, `ALLOWED` matrix).
   - **Alternatives rejected** — and the reason for each.
   If it supersedes an ADR, mark the old one "Superseded by NNNN" (status line only).
5. Add it to the index in `docs/adr/README.md` if that file exists.
6. Show the user the file path and a short summary. Do not commit.
