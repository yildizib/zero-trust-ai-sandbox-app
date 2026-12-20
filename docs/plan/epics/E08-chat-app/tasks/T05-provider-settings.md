---
id: T05
epic: E08
title: Add provider and basic settings
status: created
issue:
branch:
pr:
---
## Goal
Providers are added without a key ever touching the webview.

## Acceptance criteria
- E08-C18: Adding, changing and removing a provider needs a confirmation outside the webview.
- E08-C19: The key is typed in the native window and shown nowhere afterwards.
- E08-C20: The test call reports success or a clear reason.
- E08-C21: The price table can be edited.
- E08-C38: ChatGPT can be connected and disconnected, and the window shows when the ChatGPT plan is in use.
- E08-C39: Idle time, vault time, automatic summary, spending limits, language and the general and project instructions can be changed in a simple settings view, and the change takes effect without a restart.

## Out of scope
- All other settings (why: E11)

## Notes
Wireframe Ayarlar; K42.
