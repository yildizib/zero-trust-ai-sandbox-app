# 0006. SQLite + SQLCipher and an append-only event log

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K17, K29

## Context

Conversations must be replayable, auditable and encrypted at rest; context building must be deterministic for cache stability.

## Decision

Storage is SQLite with SQLCipher. Conversations are stored as an append-only event log per session (light event sourcing); the context builder derives the model request from it deterministically. The audit log is separate, chained and never deleted; it carries no content.

## Alternatives considered

- Mutable conversation rows: harder to audit and replay.
- Plain SQLite or a custom store: weaker encryption story.

## Consequences

- Replay, branching and reproducible context; cache prefix stays stable.
- A C dependency (decided exception, see 0005).
- Backups are hybrid: incremental events, files once into a pool, daily full dump of small mutable state.
