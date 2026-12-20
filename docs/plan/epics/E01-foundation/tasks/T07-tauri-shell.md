---
id: T07
epic: E01
title: Create the desktop shell
status: created
issue: 79
branch:
pr:
---
## Goal
An empty macOS window runs on top of the core with almost no rights.

## Acceptance criteria
- E01-C25: The webview can call only the commands on the allow list; any other command is refused.
- E01-C26: The content security policy contains no remote source, and file, shell and network plugins are not enabled.
- E01-C27: The build fails when the generated TypeScript types differ from the Rust types.
- E01-C28: The build fails when a text key exists in only one of the Turkish and English files.
- E01-C32: The test run of the interface writes JUnit XML in which the criterion ID of a TypeScript test can be read.
- E01-C29 [manual]: The app opens on macOS and shows its version, read from the core.

## Out of scope
- Screens (why: E02 and E08)

## Notes
Provisional name and identifier: zero-trust-ai-sandbox. Design 2.12, 3.13; K14, K104.
