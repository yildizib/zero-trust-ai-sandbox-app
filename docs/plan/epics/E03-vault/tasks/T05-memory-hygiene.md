---
id: T05
epic: E03
title: Protect secrets in memory
status: completed
issue: 130
branch: feature/130/secrets-in-memory
pr: 131
---
## Goal
A secret exists in plain form only for the moment it is used.

## Acceptance criteria
- E03-C17: Types that hold secrets cannot be printed; a debug or error output shows a placeholder.
- E03-C18: The memory of a secret is overwritten when it is released.
- E03-C19: Core dumps are disabled for the process.

## Out of scope
- Protection against malware running as the same user (why: stated limit in design 3.6)

## Notes
Design 3.6, 3.17.
