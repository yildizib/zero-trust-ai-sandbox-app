---
id: T01
epic: E09
title: Write the decision function
status: created
issue:
branch:
pr:
---
## Goal
The same call under the same rules always gets the same answer.

## Acceptance criteria
- E09-C1: Without a matching rule the result is deny.
- E09-C2: Deny always wins, and between layers the stricter effect counts.
- E09-C3: A lower layer can never loosen an invariant.
- E09-C4: R3 can never become automatic through a project rule or a grant.
- E09-C5: Random input never causes a crash or an allow without a matching rule.
- E09-C6: The function uses no clock, file or network.

## Out of scope
- Storing rules (why: T04)

## Notes
Design 3.1; K23, K55, K135.
