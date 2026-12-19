---
id: T03
epic: E02
title: Dependency-direction check in the build
status: created
issue:
branch:
pr: 
legacy_id: P0-02.3
legacy_issue: 37
tier: T-Core
depends_on: E02-T02
---

## Goal

A test package that reads cargo metadata and checks the rules from the module map: allowed edges, no cycles, only app depends on concrete packages, deny list of network and TLS client crates outside proxy. Rules live in one data file next to the test.

## Acceptance criteria
- E02-C8: the check passes on the real workspace
- E02-C9: fixture tests prove it fails for: a forbidden package edge, a cycle, a network crate in a non-proxy package
- E02-C10: the rule file is documented in the module map

## Out of scope

See the epic scope.

## Tests required

Negative fixtures (synthetic metadata) must fail against the checker; a deliberately weakened rule makes a fixture test fail (mutation check, QA-STANDARDS 7).

## Notes

Context: K117 rule 4, K47: every package may depend only on types and ports; only app wires concrete modules; network client libraries only in proxy; builds fail otherwise. Implemented as a test inside the workspace (reads cargo metadata) so no change to scripts/ or .github/ is needed.

Security notes: This enforces invariant 4 (single egress) at build time. Failure mode: a parse error in metadata fails the check (fail closed).

Tier: T-Core. Migrated from P0-02.3 (old issue #37, closed unmigrated).
