---
id: T07
epic: E05
title: Let the user correct a hit
status: created
issue:
branch:
pr:
---
## Goal
A false alarm costs one click, and a decision stays visible.

## Acceptance criteria
- E05-C21: 'Not a secret' works only for pattern hits, not for vault matches or decoys.
- E05-C22: The decision holds for this value in this project only and can be undone.
- E05-C23: For a strong pattern the decision needs a confirmation outside the webview.
- E05-C24: The original of a pattern hit is deleted after 7 days without a decision and never appears in a model request.

## Out of scope
- Rules for whole projects (why: not in the design)

## Notes
K118, K119, K133.
