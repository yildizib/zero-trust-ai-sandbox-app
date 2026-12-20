---
id: T02
epic: E04
title: Give every project its own database and key
status: created
issue:
branch:
pr:
---
## Goal
A leak of one project does not open the others.

## Acceptance criteria
- E04-C5: Two projects have different keys; the key of one does not open the other.
- E04-C6: Project keys are stored only wrapped by the vault.
- E04-C7: While the vault is locked no project database can be opened.
- E04-C8: After a project is deleted its wrapped key is gone and its database can no longer be opened.

## Out of scope
- Moving conversations between projects (why: Phase 1)

## Notes
Design 2.15, 3.6.
