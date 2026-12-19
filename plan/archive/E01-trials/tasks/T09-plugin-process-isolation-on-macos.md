---
id: T09
epic: E01
title: Plugin process isolation on macOS (no network, restricted file view)
status: completed
issue:
branch:
pr: 61
legacy_id: P0-01.9
legacy_issue: 33
tier: T-Sec
depends_on: 
---

## Goal

Try the available macOS ways to start a helper process with no network and a restricted file view (for example the sandbox profile route, a signed helper with entitlements, a dedicated helper user), with the project's own certificate. Measure what works, under which signing conditions, and what the fallback would be.

## Acceptance criteria
- E01-C7: Findings and recommendation in EVIDENCE.md
- E01-C8: ADR drafted for the plugin isolation mechanism, incl. any weaker fallback and its effect on invariant 4 (single egress)

## Out of scope

See the epic scope.

## Notes

Context: Brainstorm 2.11 and 3.7 require plugin processes with no network and a restricted file view at OS level. On macOS the old `sandbox_init` interface is marked deprecated in the SDK headers, and restrictions may depend on code signing (see A20). The mechanism is not decided anywhere.

Security notes: Synthetic data only; the spike is throwaway and stays outside the workspace.

Tier: T-Sec. Migrated from P0-01.9 (old issue #33, closed unmigrated).
