---
id: T06
epic: E07
title: Calculate the context limits
status: created
issue:
branch:
pr:
---
## Goal
A conversation never hits the real limit of the model.

## Acceptance criteria
- E07-C19: The hard limit is the smaller of the percentage and the model limit minus the fixed reserve.
- E07-C20: The fill level is reported after every answer.
- E07-C21: A model too small for the reserve is offered for chat only.
- E07-C22: Before a switch to a smaller model the user is told when the history would be summarised.

## Out of scope
- Final values (why: A23, measured in use; start with 70 and 85 percent)

## Notes
Design 2.13; K121, K137.
