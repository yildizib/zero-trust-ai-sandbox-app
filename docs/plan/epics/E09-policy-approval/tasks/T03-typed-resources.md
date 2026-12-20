---
id: T03
epic: E09
title: Check resources before the decision
status: created
issue:
branch:
pr:
---
## Goal
The policy decides on checked resources, not on text.

## Acceptance criteria
- E09-C11: Path tests with `..`, symlinks, absolute paths, upper and lower case and Unicode look-alikes never leave the project root.
- E09-C12: An argument that does not resolve is refused before the policy runs.
- E09-C13: A new resource type or observer is added by its own file and one registration line.

## Out of scope
- Server, repository and recipient types (why: with their plugins)

## Notes
Design 2.11, 3.1, 3.8; K125.
