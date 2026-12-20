---
id: T07
epic: E04
title: Write the audit log
status: created
issue:
branch:
pr:
---
## Goal
What happened can be checked later, and tampering is visible.

## Acceptance criteria
- E04-C25: Changing, inserting or removing a record breaks the chain and is reported with its position.
- E04-C26: The log is encrypted with a key of its own.
- E04-C27: A record holds no message or file content.
- E04-C28: An action whose intent cannot be written does not run.
- E04-C29: An intent without a result is shown as unknown result.

## Out of scope
- The audit screen (why: E11)

## Notes
Design 3.14; K71, K72, K134.
