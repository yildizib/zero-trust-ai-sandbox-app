---
id: T08
epic: E04
title: Delete content for good
status: created
issue:
branch:
pr:
---
## Goal
A secret pasted by mistake can be removed.

## Acceptance criteria
- E04-C30: After a permanent delete the content is found neither in the database file nor in the blob store.
- E04-C31: A deleted mark stays and the sequence numbers do not change.
- E04-C32: The deletion is an event and an audit record, both without the content.

## Out of scope
- Deleting from backups (why: backup is Phase 1)

## Notes
K88, K138.
