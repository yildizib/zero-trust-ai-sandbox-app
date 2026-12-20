---
id: T02
epic: E10
title: Complete the tool call pipeline
status: created
issue:
branch:
pr:
---
## Goal
Every call passes nine steps in a fixed order.

## Acceptance criteria
- E10-C4: The order of the nine steps is fixed and a test shows that none can be skipped.
- E10-C5: The intent is in the audit log before the tool runs.
- E10-C6: The output is filtered before it is stored or shown to the model.
- E10-C7: If a security step fails, the call does not run or its result does not reach the model.

## Out of scope
- Starting plugin processes (why: Phase 1)

## Notes
Design 2.4; K118, K134.
