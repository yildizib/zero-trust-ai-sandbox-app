---
id: T04
epic: E03
title: Offer operations instead of secrets
status: completed
issue: 128
branch: feature/128/vault-operations
pr: 129
---
## Goal
Other modules say what to do with a secret; they never receive it.

## Acceptance criteria
- E03-C13: The vault interface has no operation that returns a stored secret to another module.
- E03-C14: A secret bound to one domain is refused for any other domain.
- E03-C15: A secret of one project is refused for another project.
- E03-C16: Every use is reported to the audit interface with the secret's name and the purpose, without its value.

## Out of scope
- Adding the header to a request (why: E06)

## Notes
Design 3.6. Showing a password the user typed (K26) is a later addition.
