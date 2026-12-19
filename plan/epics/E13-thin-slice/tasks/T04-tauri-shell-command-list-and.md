---
id: T04
epic: E13
title: Tauri shell, command list and event channel with generated types
status: created
issue:
branch:
pr: 
legacy_id: P0-13.4
legacy_issue: 47
tier: T-UI
depends_on: E13-T03
---

## Goal

Tauri 2 shell as a thin layer over the core: a short, explicit command list, an ordered event stream with sequence numbers, reconnect from a given number, and TypeScript types generated from the Rust types.

## Acceptance criteria
- E13-C10: only listed commands are callable; the permission file lists exactly them
- E13-C11: events carry sequence numbers; reconnect replays missing events once
- E13-C12: TypeScript types are generated, not hand-written; a stale type fails the build
- E13-C13: CSP forbids remote loads

## Out of scope

See the epic scope.

## Tests required

Command-list test; replay test; build check for generated types.

## Notes

Context: K11, K14, 2.12, 3.13 (UI has near-zero authority, strict CSP).

Security notes: UI cannot reach filesystem, shell or network. Hardened by default.

Tier: T-UI. Migrated from P0-13.4 (old issue #47, closed unmigrated).
