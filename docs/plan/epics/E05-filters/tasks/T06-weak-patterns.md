---
id: T06
epic: E05
title: Detect likely secrets
status: created
issue:
branch:
pr:
---
## Goal
Values that only look like a secret are masked but do not stop the work.

## Acceptance criteria
- E05-C18: Password-like words and long random strings from the fixture list are masked as a possible secret.
- E05-C19: The session continues after such a hit.
- E05-C20: On the clean text corpus the share of false hits stays below the limit written in the fixture.

## Out of scope
- Tuning on real conversations (why: needs use first)

## Notes
K70, K131. Set the limit from the first measurement.
