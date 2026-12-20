---
id: T01
epic: E01
title: Create the Cargo workspace
status: created
issue:
branch:
pr:
---
## Goal
The module map of the design exists as crates that build reproducibly.

## Acceptance criteria
- E01-C1: `cargo build --locked --offline` succeeds from a fresh checkout with the vendored dependencies.
- E01-C2: `vault`, `policy`, `filter` and `proxy` are separate crates.
- E01-C3: No core crate depends on Tauri; only the shell crate does.

## Out of scope
- One crate for every small module (why: K130, they may share a crate at first)

## Notes
Design 2.10, 3.17; K117, K124, K130, K53.
