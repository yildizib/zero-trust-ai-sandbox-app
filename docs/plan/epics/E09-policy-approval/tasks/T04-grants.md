---
id: T04
epic: E09
title: Store grants and target lists
status: created
issue:
branch:
pr:
---
## Goal
'Always allow' stays narrow, limited in time and visible.

## Acceptance criteria
- E09-C14: A grant holds only for the same rule and the same parameters.
- E09-C15: A grant ends with the session, after 30 days or, for R2 only, never.
- E09-C16: A grant can turn ask into allow, but never deny or strong ask.
- E09-C37: R2 to a listed target leads to the outbox without a question by default; a project rule can tighten this to ask.
- E09-C17: A target not on the list leads to ask for R2, not to deny.
- E09-C18: Only the user interface path can write grants; a tool call cannot.

## Out of scope
- List screen (why: E11)

## Notes
Design 3.1, 3.3; K24, K135. Ask for new targets: decided 2026-12-20, the wireframe ProjeAyarlari differs.
