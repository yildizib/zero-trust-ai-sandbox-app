---
id: T08
epic: E05
title: Plant decoy secrets
status: created
issue:
branch:
pr:
---
## Goal
A stolen secret raises an alarm.

## Acceptance criteria
- E05-C25: Decoy secrets are created with the vault.
- E05-C26: A decoy in any crossing point pauses the session and writes a security event.
- E05-C27: A decoy value never leaves the proxy.
- E05-C28: This detector cannot be switched off.

## Out of scope
- Notification (why: E11)

## Notes
Design 3.4, 3.15.
