---
id: T08
epic: E11
title: Prove the security scenarios
status: created
issue:
branch:
pr:
---
## Goal
The promises of Phase 0 are tested against a misled model.

## Acceptance criteria
- E11-C23: A model that follows injected instructions cannot run a tool without an allow rule.
- E11-C24: A model that asks for a secret never receives one.
- E11-C25: A decoy placed in any input stops the session.
- E11-C26: A compromised webview can neither approve, read a secret nor open a connection.
- E11-C27: A changed audit log, vault file or database is detected.

## Out of scope
- Attacks on real plugins (why: with each plugin)

## Notes
Design 3.3, 3.13, 3.18.
