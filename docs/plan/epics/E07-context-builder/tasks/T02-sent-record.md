---
id: T02
epic: E07
title: Record what was sent
status: created
issue:
branch:
pr:
---
## Goal
Every request can be shown later exactly as it was.

## Acceptance criteria
- E07-C5: Every request event holds its hash, the added part and the variable layer.
- E07-C6: The request rebuilt from the events has the recorded hash.
- E07-C7: A request made with an older builder version is still shown correctly.

## Out of scope
- The screen (why: E11)

## Notes
Design 2.14, 2.15.
