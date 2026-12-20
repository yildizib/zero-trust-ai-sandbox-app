---
id: T01
epic: E06
title: Check every target
status: created
issue:
branch:
pr:
---
## Goal
A request reaches only the address it was allowed for.

## Acceptance criteria
- E06-C1: A domain outside the caller's network policy is refused.
- E06-C2: The core resolves the name and connects to exactly the checked address.
- E06-C3: Private, local and cloud metadata addresses are refused unless the user defined them.
- E06-C4: Each redirect is checked again; a redirect to a forbidden target is refused.
- E06-C5: Unencrypted connections are refused except to the configured local Ollama.

## Out of scope
- Path rules per repository (why: Phase 2)

## Notes
Design 3.7; K47.
