---
id: T02
epic: E03
title: Write the vault file format
status: completed
issue: 124
branch: feature/124/vault-file
pr: 125
---
## Goal
One file holds all secrets and can be opened in more than one way.

## Acceptance criteria
- E03-C4: The vault opens with the right password and stays closed with a wrong one.
- E03-C5: Any changed byte in the file is detected when it is opened.
- E03-C6: Swapping two records inside the file is detected.
- E03-C7: Name, type and scope of a secret do not appear in plain text in the file.
- E03-C8: Changing the password rewrites only the password slot; the records stay byte-identical.

## Out of scope
- Project database keys (why: E04)

## Notes
Design 3.6. Argon2id for the password.
