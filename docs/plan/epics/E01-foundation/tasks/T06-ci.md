---
id: T06
epic: E01
title: Add the CI workflow and platform builds
status: completed
issue: 78
branch: feature/78/ci-and-builds
pr: 87
---
## Goal
A pull request shows quickly whether it may be merged; the full builds for all platforms run once per epic.

## Acceptance criteria
- E01-C21: The task check fails when a pull request completes a sub-task whose criterion has no tagged test.
- E01-C22: The task check passes for a pull request that completes no sub-task.
- E01-C23 [manual]: A merge into `develop` with a failing quick layer is shown as failed on GitHub.
- E01-C24: The full QA fails when the macOS app, or the core for Linux or Windows, does not build.
- E01-C30: The full QA runs the core tests on macOS and on Linux and fails when one of them fails.

## Out of scope
- Signing and releases (why: distribution track)
- Full builds on pull requests (why: slow; decided 2026-12-20, they run at the end of an epic)
- Running the tests on Windows (why: no Windows machine; the build only proves that the code compiles)

## Notes
On a pull request only the task check and a secret scan of its commits run, on a Linux runner. The quick layer runs on `develop` after a merge (decided 2026-12-20, issue 94: it already passed locally before the commit, and the commit hook demands its receipt). macOS-only code is checked by the local quick layer before the commit.
Full builds run on the developer's Mac: macOS directly, Linux in a container, Windows by cross-compiling. If cross-compiling fails because of C code (SQLCipher in E04), a GitHub Windows runner at the end of the epic is the fallback.
Branch protection is a setting only the user changes.

How it is built (2026-12-20): `.github/workflows/pull-request.yml` has two jobs on a Linux runner. "Quick layer" installs the tools (`cargo-nextest`, `cargo-audit`, `gitleaks`, pinned, the gitleaks download checked against its hash) and runs `.devflow/scripts/quick.sh`, then scans the commits of the pull request. "Task check" runs `tools/task-check`: a task that the change moves to `completed` needs a test named with the ID for every criterion that is not `[manual]`. The two actions are pinned to a commit. Full builds are `scripts/full-build.sh` (`BUILD_CMD` and `REGRESSION_CMD` in `qa.conf`): release builds for macOS and Linux (container `rust:1.97-slim`, build cache in a docker volume), a type check for Windows, and the core tests on macOS and Linux. The tools of the build are not core and are left out of the core tests (they run in the quick layer).
The workflow could not be run before the pull request: GitHub shows the first result on the pull request of this task (E01-C23 is checked by the user there). The tests of the full builds exist on macOS only (`#![cfg(target_os = "macos")]`), because they need the Mac's tools.
Windows runs through `cargo check` only (no linker needed for pure Rust). A rust target was installed for it once: `rustup target add x86_64-pc-windows-msvc`. The macOS app itself is built from E01-T07 on (`cargo tauri build`); until then the build covers the workspace.
Also renewed: the pull request template and the issue templates, which named the old plan.
Cache (issue 90): the workflow keeps the cargo registry and `target/` in `actions/cache`, keyed by the Rust version and `Cargo.lock`, with a prefix fallback so a changed lock file still starts from the last build. A run on `develop` after a merge fills the cache for new pull requests. Before: the quick layer took 5 min 18 s on a clean runner.
Measured (issue 90): first run on a cold cache 7 min 56 s (it fills the cache); the second run is measured on the same pull request.
Issue 94 (user's decision, 2026-12-20): the quick layer left the pull requests. Measured before: 5 min 18 s without cache, 7 min 56 s on a cold cache, 43 s on a warm one. It runs on a push to `develop`, which also fills the cache. A pull request has two jobs: Task check and Secret scan (the only secret check that does not depend on the local hooks). E01-C23 changed with it and is checked by the user after the first merge.
