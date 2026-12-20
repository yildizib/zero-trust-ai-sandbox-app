---
id: T09
epic: E10
title: Change model or provider in a session
status: created
issue:
branch:
pr:
---
## Goal
A conversation can move to another vendor.

## Acceptance criteria
- E10-C28: The history is translated and the next answer works with the other adapter.
- E10-C29: The data class is checked again before the first request.
- E10-C30: Limits are calculated again for the new model.
- E10-C31: The change is an event.

## Out of scope
- Automatic choice of a model (why: later token phases)

## Notes
Design 2.13, 2.17.
