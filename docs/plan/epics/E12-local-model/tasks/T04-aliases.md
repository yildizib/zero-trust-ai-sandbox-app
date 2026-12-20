---
id: T04
epic: E12
title: Use aliases for personal data
status: created
issue:
branch:
pr:
---
## Goal
The provider sees 'Person 1', the user sees the real name.

## Acceptance criteria
- E12-C17: The same value has the same alias in the whole project, and different values never share one.
- E12-C18: The request to the provider contains the alias and not the value.
- E12-C19: In the window the alias in an answer is shown with the real value and can be recognised as masked.
- E12-C20: The list of aliases is stored only in the encrypted project database and is gone with the project.
- E12-C21: E-mail and phone masks of E05 use aliases too; credentials never do.

## Out of scope
- Putting real values into tool calls (why: decided with the first real tools)

## Notes
Aliases belong to personal data only; K133 (7 days) stays valid for credentials.
