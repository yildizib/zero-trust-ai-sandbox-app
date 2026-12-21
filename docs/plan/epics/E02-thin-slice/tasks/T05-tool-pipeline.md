---
id: T05
epic: E02
title: Write the first tool call pipeline
status: completed
issue: 114
branch: feature/114/tool-pipeline
pr: 115
---
## Goal
A model request becomes an action only after schema check and policy decision.

## Acceptance criteria
- E02-C14: A call with arguments that do not match the schema is refused and the tool does not run.
- E02-C15: A call without a matching allow rule is refused.
- E02-C16: The allowed test tool runs and its result reaches the model marked as data.
- E02-C17: The test tool is not part of a release build.

## Out of scope
- The full nine steps (why: E10)

## Notes
Design 2.4. The test tool only returns a fixed text.
