---
id: T04
epic: E01
title: Define the ports and test fakes
status: completed
issue: 76
branch: feature/76/ports-and-fakes
pr: 85
---
## Goal
Every module can be tested alone against fake neighbours.

## Acceptance criteria
- E01-C14: Each module group has its own ports crate, and no ports crate depends on a module crate.
- E01-C15: Every port has a fake, and a test runs a module against fakes only.
- E01-C16: A release build that contains a fake fails.

## Out of scope
- Freezing the interfaces (why: only after the thin slice, E02-T07)

## Notes
Design 2.10; K117, K130.

How it is built (2026-12-20): four ports crates for the groups that have a port the thin slice needs: `ports-trust` (secret matcher, audit log, policy engine, approval channel), `ports-data` (event log), `ports-model` (model client) and `ports-orchestrator` (tool executor, with the fixed error codes). The ports of the other groups come with their first trait: key protector (E03-T08), projects (E04-T06). The traits are small and synchronous on purpose; E02 changes them where the slice needs it, and E02-T07 freezes them.
Fakes live in each ports crate behind the feature `fakes`. Only `[dev-dependencies]` may switch it on (checked by `workspace-checks`), it is never a default feature, and a release build with the feature stops with `compile_error!`. Because of that `cargo test --release` does not work; use the debug profile for tests. Every public trait of a ports crate needs a struct `Fake<Name>` (checked as well).
`filter` has its first function, `mask`, so that a test can run a real module against fakes only. E05 extends it.
New dependency: `thiserror` 2 (MIT or Apache-2.0), added for the error types as the coding standards say. It brings two vendored packages, `thiserror` and `thiserror-impl`; the packages they need were already in `vendor/`. After a change in `vendor/` the cargo config has to be moved away once to run `cargo vendor`, because the config replaces the registry with `vendor/` itself.
