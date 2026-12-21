---
id: T07
epic: E03
title: Add native unlock, secret entry and confirmation windows
status: completed
issue: 134
branch: feature/134/native-windows
pr: 135
---
## Goal
Passwords, keys and sensitive confirmations are handled outside the webview.

## Acceptance criteria
- E03-C25: The value typed into the secret window appears in no webview command, event or log.
- E03-C26: A secret shorter than 8 characters is stored with a warning that it cannot be masked in texts.
- E03-C27: Other modules can ask for a confirmation window; a webview command can open it but never answer it.
- E03-C28 [manual]: The windows are clearly recognisable as system windows of the app and work with the keyboard.

## Out of scope
- Approval window (why: E09)

## Notes
Wireframe YerelPencereler. K42.
