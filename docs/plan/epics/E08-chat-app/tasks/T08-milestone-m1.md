---
id: T08
epic: E08
title: Accept milestone M1
status: created
issue:
branch:
pr:
---
## Goal
The app is safe enough for real keys and real conversations.

## Acceptance criteria
- E08-C31: End to end: a planted vault secret in a message appears in no request, file or log.
- E08-C32: End to end: without the password neither keys nor conversations can be read from the data folder.
- E08-C33: End to end: no process of the app opens a connection outside the proxy.
- E08-C34: No tool is registered in the release build, and a tool call from the model is refused.
- E08-C35 [manual]: You used the app for your own chats on at least three days and the problems found are issues.

## Out of scope
- Distribution to others (why: distribution track)

## Notes
Until a backup exists (Phase 1) the data has no second copy; tell the user.
