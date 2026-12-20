---
id: T08
epic: E12
title: Fit the model to the machine
status: created
issue:
branch:
pr:
---
## Goal
A small computer gets a small model, or an honest no.

## Acceptance criteria
- E12-C37: The app suggests a model by memory size and the user can choose another one from the list.
- E12-C38: A model that does not reach the limits of T01 is not offered for masking, whatever the machine.
- E12-C39: On a machine without a suitable model name masking cannot be switched on, and the app says why.
- E12-C40 [manual]: You accepted the record of the comparison: one model for masking and memory, or two.

## Out of scope
- Measuring speed on foreign hardware (why: only this Mac is available)

## Notes
Start with one model for both jobs; a second one only if the measurement shows a clear gain. Memory tasks are compared with invented examples, since memory itself is Phase 1.
