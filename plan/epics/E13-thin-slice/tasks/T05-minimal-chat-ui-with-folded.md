---
id: T05
epic: E13
title: Minimal chat UI with folded tool cards and TR/EN resources
status: created
issue:
branch:
pr: 
legacy_id: P0-13.5
legacy_issue: 48
tier: T-UI
depends_on: E13-T04
---

## Goal

Chat view with streaming text, a folded tool-call card (running, allowed, denied) and a send box, using the shared card renderer idea of K126 in its simplest form. All strings from resource files; Turkish and English present from the first screen.

## Acceptance criteria
- E13-C14: a message round trip displays tool cards with status
- E13-C15: language switch changes all visible text
- E13-C16: no hardcoded UI strings (lint rule or test)

## Out of scope

See the epic scope.

## Tests required

Component tests; string-resource completeness test.

## Notes

Context: K43, K104, K129 (feature folders), 3.13.

Security notes: Model text is rendered as clean blocks, no raw HTML (3.13 rule 4).

Tier: T-UI. Migrated from P0-13.5 (old issue #48, closed unmigrated).
