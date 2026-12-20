---
id: T04
epic: E05
title: Detect numbers with a checksum
status: created
issue:
branch:
pr:
---
## Goal
Cards, IBANs and Turkish ID numbers are masked without many false alarms.

## Acceptance criteria
- E05-C13: Valid card, IBAN and Turkish ID numbers are masked, also with spaces.
- E05-C14: Numbers of the same length with a wrong checksum are not masked by this detector.

## Out of scope
- ID numbers of other countries (why: added on demand)

## Notes
K131.
