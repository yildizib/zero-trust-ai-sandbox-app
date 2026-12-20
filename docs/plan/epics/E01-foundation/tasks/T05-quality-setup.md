---
id: T05
epic: E01
title: Set up the quality checks
status: completed
issue: 77
branch: feature/77/quality-setup
pr: 86
---
## Goal
The kit's quick layer and evidence work for Rust and TypeScript.

## Acceptance criteria
- E01-C17: `quick.sh` fails for a formatting error, a lint error, a failing unit test and a planted fake secret.
- E01-C18: The test run writes JUnit XML in which the criterion ID of a Rust test can be read.
- E01-C19: The dependency scan fails for a crate version with a known vulnerability.
- E01-C20 [manual]: `docs/coding-standards.md` is filled in and you agree with it.
- E01-C44: The secret scan of the whole history reports no finding for the checksum files of the old `vendor/` folder (commit 99649f5). It still reports the same content in any other commit or any other file, and a value that is not a SHA-256 checksum in those files.

## Out of scope
- Coverage threshold (why: there is no code to measure yet)

## Notes
Use `/devflow qa`. Ask before installing a tool.

Decisions (2026-12-20): `cargo-nextest` writes the JUnit XML (installed once on the machine, no dependency in the repository). The TypeScript half of the JUnit criterion moved to T07 as E01-C32, because the interface scaffold is created there; Prettier and ESLint come with it. The secret scan runs inside `STATIC_CMD`, because `quick.sh` does not run the secret scan itself; the commit hook runs it as well. The dependency scan is `cargo audit` (advisory database from RustSec), part of full QA; its test uses a lock file with a known vulnerable version instead of waiting for a real one. `.gitleaks.toml` once skipped the checksums of `vendor/`; the exception went away with the folder (issue 88).
Issue 102 (2026-12-20): the full QA scans the whole history, where the folder still exists, so the scan stayed red. `.gitleaks.toml` has an exception again, limited to one rule, one commit, the checksum files and SHA-256 values (E01-C44). Rewriting the history was rejected: it needs a force push and only removes file checksums.
Limits: nextest does not run doc tests; there are none yet. The test of C17 runs `quick.sh` in a copy of the staged files and replaces `QUICK_TEST_CMD` with the tests of one crate, otherwise the test would start itself.
