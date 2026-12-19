---
id: T01
epic: E02
title: Cargo workspace, toolchain and lint baseline
status: created
issue:
branch:
pr: 
legacy_id: P0-02.1
legacy_issue: 35
tier: T-Core
depends_on: 
---

## Goal

Root Cargo.toml workspace (resolver, shared package metadata, workspace lints), rust-toolchain.toml pin, rustfmt and clippy config, .editorconfig. The throwaway spike under spikes/ stays outside the workspace (exclude). Confirm the CODING proposals (crate prefix zt-, line width 100) or record the change.

## Acceptance criteria
- E02-C1: cargo fmt, clippy -D warnings, build and test run through scripts/check.sh on a minimal member crate
- E02-C2: workspace lints forbid unsafe code and deny unused imports and variables
- E02-C3: spikes/ is not picked up by the workspace; its own tests still pass
- E02-C4: confirmed or changed CODING proposals are written down

## Out of scope

See the epic scope.

## Tests required

A smoke test in the member crate; check.sh shows the Rust stages running (not skipped).

## Notes

Context: K13, K117 (rule 8: no unsafe in core), CODING 1 and 3, QA-STANDARDS 4. Today there is no root Cargo.toml, so scripts/check.sh and CI skip every Rust stage.

Security notes: No secrets or local paths in config files. Toolchain pinned so builds are repeatable (distribution rule 2, brainstorm 2.24).

Tier: T-Core. Migrated from P0-02.1 (old issue #35, closed unmigrated).
