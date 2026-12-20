---
id: T03
epic: E05
title: Detect known key formats
status: created
issue:
branch:
pr:
---
## Goal
Keys the vault does not know are caught by their form.

## Acceptance criteria
- E05-C10: Every format in the fixture list (private key headers, prefixed service keys) is masked.
- E05-C11: Git commit IDs and UUIDs are not masked.
- E05-C12: After a hit the user is offered to move the value to the vault.

## Out of scope
- Checking a key with its provider (why: that would send it out)

## Notes
Design 3.4; K70, K131.
