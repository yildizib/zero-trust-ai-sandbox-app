---
id: T07
epic: E12
title: Download models from Hugging Face
status: created
issue:
branch:
pr:
---
## Goal
The right model file arrives safely and only with the user's consent.

## Acceptance criteria
- E12-C31: Only models on the list built into the app can be downloaded; each entry has repository, fixed revision, hash, size and license.
- E12-C32: The download starts only after the user has seen size, source and license and agreed.
- E12-C33: It runs through the proxy; any other address is refused.
- E12-C34: A file with a wrong hash is deleted and never loaded.
- E12-C35: An interrupted download continues; too little disk space is reported before it starts.
- E12-C36: The user can delete a downloaded model.

## Out of scope
- Any model the user types in (why: unchecked files)

## Notes
Nothing is downloaded silently. No Hugging Face account or token is used.
