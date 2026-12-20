---
id: T02
epic: E12
title: Define the local model service, with Ollama first
status: created
issue:
branch:
pr:
---
## Goal
The rest of the app asks for a classification and does not know which model answers.

## Acceptance criteria
- E12-C5: The answer always follows the given schema; anything else counts as a failure, not as an empty result.
- E12-C6: The contract tests pass for the fake and for Ollama.
- E12-C7: An Ollama cloud model is refused for this service.
- E12-C8: The main model has no tool that reaches the service.
- E12-C9: A call has a time limit and can be cancelled.

## Out of scope
- The embedded runner (why: T06)

## Notes
Development uses Ollama until T06 is done (decided 2026-12-20). Design 2.7 `Classifier`, K18. Memory uses the same interface in Phase 1.
