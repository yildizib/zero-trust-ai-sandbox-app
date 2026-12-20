---
id: T02
epic: E05
title: Find vault secrets in text
status: created
issue:
branch:
pr:
---
## Goal
A known secret is always masked, without keeping it open in memory.

## Acceptance criteria
- E05-C6: A vault secret anywhere in a text is replaced by a placeholder with its name.
- E05-C7: The filter receives only the matching ranges, never the secret.
- E05-C8: A matching value is written neither to the event log nor to the blob store.
- E05-C9: The fingerprints differ after every unlock and are gone after the lock.

## Out of scope
- Split or encoded secrets (why: stated limit in design 3.4)

## Notes
K132.
