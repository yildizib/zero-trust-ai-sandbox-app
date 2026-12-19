---
id: T01
epic: E13
title: Provisional types and the common model message format
status: created
issue:
branch:
pr: 
legacy_id: P0-13.1
legacy_issue: 44
tier: T-Core
depends_on: 
---

## Goal

Common message, content block, tool call, tool result and stream event types in the types package; provisional, not frozen. Check them against hand-written, synthetic sample streams in the shape of the OpenAI-compatible and the Anthropic APIs.

## Acceptance criteria
- E13-C1: types cover text, tool call, tool result, usage and stream events
- E13-C2: sample streams of both families parse into the format; fields lost are listed
- E13-C3: documented as provisional

## Out of scope

See the epic scope.

## Tests required

Round-trip and fixture tests for both stream shapes.

## Notes

Context: K36, brainstorm 2.17. The format is validated now with two providers so P0-08 does not force a rewrite.

Security notes: Samples are synthetic; no real keys or conversations.

Tier: T-Core. Migrated from P0-13.1 (old issue #44, closed unmigrated).
