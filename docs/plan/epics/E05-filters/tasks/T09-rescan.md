---
id: T09
epic: E05
title: Rescan after a secret is added
status: created
issue:
branch:
pr:
---
## Goal
A secret added later is also removed from old conversations.

## Acceptance criteria
- E05-C29: After adding a secret its older occurrences are masked and the originals removed.
- E05-C30: If the value was already sent, the user sees in how many sessions and requests and to which provider.
- E05-C31: The number of secrets found by rescans is counted.

## Out of scope
- Recalling what a provider received (why: not possible)

## Notes
K118.
