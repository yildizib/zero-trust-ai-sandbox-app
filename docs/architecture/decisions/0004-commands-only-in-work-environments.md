# 0004. Commands run only in work environments

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K73, K74, K75

## Context

AI-written code and commands are the highest risk if run on the user's computer.

## Decision

No command runs on the user's machine, without exception. Commands run in a work environment: managed Linux sandbox (Phase 2, second step), managed macOS if needed, or an external environment the user sets up and the app reaches over SSH (Phase 2, first). Without a defined environment the AI cannot run commands. Order: external first, then managed Linux. The plugin is named `env`.

## Alternatives considered

- Local execution with approval prompts: relies on user vigilance.
- Container-only on the host: weaker isolation than a micro VM.

## Consequences

- Phase 1 AI can write code but not run it; Phase 2 lets it test its own work.
- External environments are labeled "user managed"; their isolation is the user's responsibility.
- Secrets reach an environment only if marked for it and each transfer needs local approval.
