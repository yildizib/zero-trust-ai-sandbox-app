---
id: T03
epic: E13
title: Session loop and nine-step tool-call pipeline skeleton
status: created
issue:
branch:
pr: 
legacy_id: P0-13.3
legacy_issue: 46
tier: T-Core
depends_on: E13-T02
---

## Goal

Orchestrator package with session and toolcall modules. The nine steps of brainstorm 2.4 exist as separate rings (parse, validate, resolve scope, policy, credential injection, execute, output filter, audit, return); steps that need real modules are pass-through with a recorded marker.

## Acceptance criteria
- E13-C7: session state machine covers idle, building context, answering, evaluating tools, running, paused
- E13-C8: steps run in fixed order; a test fails if one is skipped or reordered
- E13-C9: every state change and tool step writes an event

## Out of scope

See the epic scope.

## Tests required

Order test, state-transition tests, an adversarial test where a fake plugin returns a malformed result.

## Notes

Context: K124, 2.4, 2.13 (state machine), invariant 7.

Security notes: Unknown or malformed output is denied; no step may be bypassed.

Tier: T-Core. Migrated from P0-13.3 (old issue #46, closed unmigrated).
