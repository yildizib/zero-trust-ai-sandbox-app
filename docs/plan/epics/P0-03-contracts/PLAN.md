# P0-03 Common contracts, registries and lifecycle hooks

- Phase: 0  ·  Highest tier: T-Sec (tier is set per sub-task)
- Epic issue: #8 (tracking only, no branch)  ·  Status: todo
- Depends on: P0-13  ·  Blocked by: none
- Related: brainstorm K108, K117, K125, K127, K128, K134, 2.10, 2.13, 4; principles.md

## Goal

After this epic the common base that every later module builds on is frozen and tested: identifiers and the event envelope, the places reserved for later phases (K108), the registry mechanism and the session lifecycle hooks. Each module's own port is frozen in the epic that implements it; this epic freezes only what everyone shares.

## Scope

In scope:
- Review of the slice's provisional types and ports; freeze of the shared base (ids, timestamps, event envelope, schema version).
- The reserved places of K108 as real fields, types and trait shapes.
- The approval request format that does not depend on the channel (single-use number, argument digest binding, expiry, defer result, signature slot).
- The compile-time registry mechanism and the registry tables of K125.
- The module data contract (K128): event type declaration, settings schema declaration, migration slot.
- Session lifecycle hooks (K127) and their restrictions.
- Contract tests and a freeze record.

Out of scope:
- Module ports other than the shared base (frozen in their own epics).
- Any storage, crypto or network behavior.
- Sub-agent, scheduled job and mobile behavior (only the reserved places).

## Design notes

- The reserved places are shape only: a field or type with a default and a test; no feature behind them.
- Registries are filled in the app package at compile time; nothing registers at run time (K2, K125).
- Hooks cannot start tool calls and cannot skip policy, filter or audit (K127); a crashing strategy is skipped and logged.
- Changes after the freeze need an ADR (principles.md).

## Acceptance criteria

- [ ] Every item of the K108 table exists as a type or field and is covered by a test.
- [ ] A new registry entry of each kind can be added without changing existing code (demonstrated by a test entry).
- [ ] Hooks run in the fixed order; a failing strategy is isolated; a strategy cannot start a tool call (compile-time or test).
- [ ] The event envelope serializes to the same bytes on all three platforms (golden test).
- [ ] The freeze record lists what is frozen, what stays provisional and who owns the rest.

## Security and quality

- Invariants 2, 7 and 10 (policy, fixed pipeline, fail closed) are kept by hooks that cannot bypass them. Risks: freezing too much (only the shared base is frozen); K108 field shapes proving wrong later (each one has a test and an owner in the freeze record).
- Required tests per QA-STANDARDS: stated per sub-task.

## Sub-task breakdown

See [TASKS.md](TASKS.md). Changes to the breakdown are made there; the last sub-task is always **Epic acceptance**.
