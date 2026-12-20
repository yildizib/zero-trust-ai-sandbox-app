---
id: T05
epic: E09
title: Define the approval request
status: created
issue:
branch:
pr:
---
## Goal
An approval counts for exactly one action.

## Acceptance criteria
- E09-C19: An approval for changed parameters is refused.
- E09-C20: An approval can be used once.
- E09-C21: While the screen is unlocked, a request without an answer for 10 minutes counts as refused and the session pauses.
- E09-C22: The result 'later' exists and is stored.
- E09-C23: The request is signed and does not depend on the channel.
- E09-C36: While the screen is locked a request waits and does not expire; after unlocking it is shown again with its current content, needs a new confirmation, and its 10 minutes start then.

## Out of scope
- Delivery to a phone (why: Phase 6)

## Notes
Waiting while the user is away: decided 2026-12-20, differs from design 3.1.
Design 3.1; K25, K108.
