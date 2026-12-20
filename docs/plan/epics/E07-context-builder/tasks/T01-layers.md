---
id: T01
epic: E07
title: Build the four layers
status: created
issue:
branch:
pr:
---
## Goal
Stable content comes first, changing content last.

## Acceptance criteria
- E07-C1: The order is always fixed, semi-fixed, conversation, variable.
- E07-C2: The same input gives the same bytes in 1000 repeated runs.
- E07-C3: A new message changes only bytes after the previous conversation layer.
- E07-C4: The module uses no network, file, clock or random source; the date is an input.

## Out of scope
- Optional saving stages (why: T2 and later)

## Notes
Design 2.14; K109.
