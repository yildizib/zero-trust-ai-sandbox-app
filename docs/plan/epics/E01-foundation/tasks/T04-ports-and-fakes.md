---
id: T04
epic: E01
title: Define the ports and test fakes
status: created
issue: 76
branch:
pr:
---
## Goal
Every module can be tested alone against fake neighbours.

## Acceptance criteria
- E01-C14: Each module group has its own ports crate, and no ports crate depends on a module crate.
- E01-C15: Every port has a fake, and a test runs a module against fakes only.
- E01-C16: A release build that contains a fake fails.

## Out of scope
- Freezing the interfaces (why: only after the thin slice, E02-T07)

## Notes
Design 2.10; K117, K130.
