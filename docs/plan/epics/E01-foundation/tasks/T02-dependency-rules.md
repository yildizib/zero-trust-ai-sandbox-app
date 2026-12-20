---
id: T02
epic: E01
title: Enforce the dependency rules
status: created
issue: 74
branch:
pr:
---
## Goal
A change that crosses a module border fails the build instead of a review.

## Acceptance criteria
- E01-C4: A test crate that depends on the concrete crate of another module is rejected; only `app` may wire modules.
- E01-C5: A test crate other than `proxy` that adds a network library is rejected.
- E01-C6: `unsafe` code outside the platform crates is rejected.
- E01-C7: A dependency with a license outside the allowed list is rejected.
- E01-C8: The real workspace passes all four checks.

## Out of scope
- Known-vulnerability scan (why: part of T05)

## Notes
Design 2.10 rules 1, 2, 4, 8; K47, K100.
