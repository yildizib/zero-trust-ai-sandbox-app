---
id: T05
epic: E01
title: Set up the quality checks
status: created
issue: 77
branch:
pr:
---
## Goal
The kit's quick layer and evidence work for Rust and TypeScript.

## Acceptance criteria
- E01-C17: `quick.sh` fails for a formatting error, a lint error, a failing unit test and a planted fake secret.
- E01-C18: The test run writes JUnit XML in which the criterion ID of a Rust and of a TypeScript test can be read.
- E01-C19: The dependency scan fails for a crate version with a known vulnerability.
- E01-C20 [manual]: `docs/coding-standards.md` is filled in and you agree with it.

## Out of scope
- Coverage threshold (why: there is no code to measure yet)

## Notes
Use `/devflow qa`. Ask before installing a tool.
