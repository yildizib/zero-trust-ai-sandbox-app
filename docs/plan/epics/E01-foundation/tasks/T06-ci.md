---
id: T06
epic: E01
title: Add the CI workflow and platform builds
status: created
issue: 78
branch:
pr:
---
## Goal
A pull request shows quickly whether it may be merged; the full builds for all platforms run once per epic.

## Acceptance criteria
- E01-C21: The task check fails when a pull request completes a sub-task whose criterion has no tagged test.
- E01-C22: The task check passes for a pull request that completes no sub-task.
- E01-C23 [manual]: A pull request with a failing quick layer is shown as failed on GitHub.
- E01-C24: The full QA fails when the macOS app, or the core for Linux or Windows, does not build.
- E01-C30: The full QA runs the core tests on macOS and on Linux and fails when one of them fails.

## Out of scope
- Signing and releases (why: distribution track)
- Full builds on pull requests (why: slow; decided 2026-12-20, they run at the end of an epic)
- Running the tests on Windows (why: no Windows machine; the build only proves that the code compiles)

## Notes
On a pull request only the quick layer and the task check run, on a Linux runner; macOS-only code is checked by the local quick layer before the commit.
Full builds run on the developer's Mac: macOS directly, Linux in a container, Windows by cross-compiling. If cross-compiling fails because of C code (SQLCipher in E04), a GitHub Windows runner at the end of the epic is the fallback.
Branch protection is a setting only the user changes.
