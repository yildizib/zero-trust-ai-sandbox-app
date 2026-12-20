---
id: T01
epic: E04
title: Bring in SQLCipher
status: created
issue:
branch:
pr:
---
## Goal
The database engine encrypts everything it writes.

## Acceptance criteria
- E04-C1: A database file opened without the key shows neither table names nor content.
- E04-C2: A wrong key is refused without changing the file.
- E04-C3: The build needs no internet connection.
- E04-C4 [manual]: You accepted the decision record on how SQLCipher is built on each platform.

## Out of scope
- Schema (why: following sub-tasks)

## Notes
K29.
