---
id: T03
epic: E03
title: Add the recovery key
status: completed
issue: 126
branch: feature/126/recovery-key
pr: 127
---
## Goal
A forgotten password does not mean lost data.

## Acceptance criteria
- E03-C9: The vault opens with the recovery key alone.
- E03-C10: A recovery key with a typing error is recognised as mistyped before any decryption is tried.
- E03-C11: After renewal the old recovery key no longer opens the vault.
- E03-C12: The recovery key appears in no log, event or error message.

## Out of scope
- Backup (why: Phase 1)

## Notes
Design 3.16; K101.
