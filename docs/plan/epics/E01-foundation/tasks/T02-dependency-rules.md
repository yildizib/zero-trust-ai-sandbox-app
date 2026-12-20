---
id: T02
epic: E01
title: Enforce the dependency rules
status: completed
issue: 74
branch: feature/74/dependency-rules
pr: 81
---
## Goal
A change that crosses a module border fails the build instead of a review.

## Acceptance criteria
- E01-C4: A test crate that depends on the concrete crate of another module is rejected; only `app` may wire modules.
- E01-C5: A test crate other than `proxy` that adds a network library is rejected.
- E01-C6: `unsafe` code outside the platform crates is rejected.
- E01-C7: A dependency with a license outside the allowed list is rejected.
- E01-C8: The real workspace passes all four checks.

## Out of scope
- Known-vulnerability scan (why: part of T05)

## Notes
Design 2.10 rules 1, 2, 4, 8; K47, K100.
How it works: `tools/workspace-checks` reads the package graph from cargo and checks the four rules; tests build small workspaces for each rule. Limits, known and accepted:
- Rule 2 looks at declared dependencies of our own crates and at socket types in their source, not at what a third-party crate does inside. Tokio with the `net` or `full` feature counts as a network library.
- Rule 3 is also enforced by the compiler: every crate except `platform-*` inherits `unsafe_code = "forbid"` from the workspace.
- Rule 4 uses a license list in `license.rs` (permissive licenses, plus `MPL-2.0`; all GPL variants and other weak copyleft licenses are out). Adding a license is a decision for the user. `MPL-2.0` was added on 2026-12-20 (E01-T07) for five packages that Tauri needs (`cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext`): its duty covers only changes to the files of those packages, which we do not make.
- A crate named `platform-*` may use `unsafe`; other crates must be named by the design to be exempt.

Why our own checks (decided 2026-12-20): review by hand is not reliable. `cargo-deny` covers licenses and bans but not the module borders, so there would be one more tool and two places with rules. One small crate covers all four, but we maintain it. Look at it again if it needs much maintenance, or if a needed package has a license outside the list (Tauri's dependencies may, T07). The borders themselves are in `docs/architecture/adr/0002-module-borders-and-network-exit.md`.
