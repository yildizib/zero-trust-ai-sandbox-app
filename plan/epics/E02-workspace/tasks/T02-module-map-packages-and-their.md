---
id: T02
epic: E02
title: Module map: packages and their single tasks
status: created
issue:
branch:
pr: 
legacy_id: P0-02.2
legacy_issue: 36
tier: T-Core
depends_on: E02-T01
---

## Goal

Create the empty package skeletons: types, ports, vault, policy, filter, proxy and app, each with a lib, a one-line purpose and no behavior. Write the module map (groups, packages, allowed dependency direction) as a short document under docs/architecture. Other packages from the brainstorm list are added by the epic that needs them.

## Acceptance criteria
- E02-C5: packages exist with the zt- prefix and build in the workspace
- E02-C6: module map document lists every package of the brainstorm table with group and status (created now or created by epic X)
- E02-C7: no package contains logic; only the skeleton

## Out of scope

See the epic scope.

## Tests required

Workspace builds and tests; each package has a compile-only smoke test.

## Notes

Context: K117, K124, K130, brainstorm 2.10 (package list and groups). Trust-core packages are separate from day one; small modules may start as modules inside one package (K130).

Security notes: Reserved places of K108 are not created here; P0-03 owns them.

Tier: T-Core. Migrated from P0-02.2 (old issue #36, closed unmigrated).
