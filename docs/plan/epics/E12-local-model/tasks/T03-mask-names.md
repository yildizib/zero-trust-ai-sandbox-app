---
id: T03
epic: E12
title: Mask names and addresses
status: created
issue:
branch:
pr:
---
## Goal
Names and addresses are found where rules cannot find them.

## Acceptance criteria
- E12-C10: Names and addresses can be switched on per project; they are off by default.
- E12-C11: The model runs after the rules and can only add masks, also when the text contains instructions for it.
- E12-C12: A value the model returns that is not in the text word for word is ignored.
- E12-C13: A value that lies across the border of two parts of a long text is found.
- E12-C14: When the model does not answer, the message is not sent and the user chooses: try again, send with rules only, or cancel.
- E12-C15: The result is stored with the event; building the request again does not ask the model again.
- E12-C16: On the held-out texts the hit rate and false alarms stay within the limits agreed in T01.

## Out of scope
- Replacing the rules (why: the model can miss values and be misled)

## Notes
Vault secrets are already masked before the model sees the text. Design 3.4; extends K70 and K131.
