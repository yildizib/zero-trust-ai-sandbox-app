---
id: T03
epic: E10
title: Read command manifests
status: created
issue:
branch:
pr:
---
## Goal
What a tool may do is defined in the core, not by the tool.

## Acceptance criteria
- E10-C8: A command without risk class, schema or output contract fails the build.
- E10-C9: The descriptions given to the model come from the manifest.
- E10-C10: Commands of a tool that is not active are not offered to the model.
- E10-C11: Nothing can be registered while the app is running.

## Out of scope
- Manifests of real plugins (why: Phase 1)

## Notes
Design 2.11; K125, K126.
