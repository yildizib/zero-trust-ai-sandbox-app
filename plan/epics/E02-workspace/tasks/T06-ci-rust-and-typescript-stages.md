---
id: T06
epic: E02
title: CI: Rust and TypeScript stages on three platforms
status: created
issue:
branch:
pr: 
legacy_id: P0-02.6
legacy_issue: 40
tier: T-Core
depends_on: E02-T03, E02-T05
---

## Goal

Extend ci.yml: toolchain setup from the pinned files, Rust and TS stages, tests on macOS, Linux and Windows, dependency gates from E02-T05, secret scan (gitleaks) on the PR diff, build in release profile. Actions stay pinned to commit SHAs. Required check name stays check.

## Acceptance criteria
- E02-C18: CI green on all three platforms for the workspace
- E02-C19: a pull request with a forbidden dependency edge makes CI fail (shown on a scratch branch, closed unmerged)
- E02-C20: required check name unchanged
- E02-C21: workflow permissions stay read-only

## Out of scope

See the epic scope.

## Tests required

The negative PR above; run links recorded in EVIDENCE.

## Notes

Context: QA-STANDARDS 3.7 and 4, CI today runs only scripts/check.sh on Linux and skips code stages. .github/ is on the merge-hold list: maintainer approves the diff.

Security notes: Workflow files are a guardrail (merge hold). No secrets in the workflow; third-party actions pinned by SHA.

Tier: T-Core. Migrated from P0-02.6 (old issue #40, closed unmigrated).
