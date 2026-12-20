---
id: T03
epic: E06
title: Add the key in the proxy
status: created
issue:
branch:
pr:
---
## Goal
Adapter code never sees an API key.

## Acceptance criteria
- E06-C9: The test server receives the right authentication header.
- E06-C10: The adapter's interface offers no access to the key.
- E06-C11: For a domain the key is not bound to, no header is added and the request is refused.

## Out of scope
- OAuth (why: Phase 4)

## Notes
Design 2.17, 3.6.
