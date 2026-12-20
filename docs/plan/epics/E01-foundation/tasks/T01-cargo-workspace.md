---
id: T01
epic: E01
title: Create the Cargo workspace
status: completed
issue: 73
branch: feature/73/cargo-workspace
pr: 80
---
## Goal
The module map of the design exists as crates that build reproducibly.

## Acceptance criteria
- E01-C1: `cargo build --locked` succeeds from a fresh checkout.
- E01-C2: `vault`, `policy`, `filter` and `proxy` are separate crates.
- E01-C3: No core crate depends on Tauri; only the shell crate does.
- E01-C33: A build with `--locked` fails when `Cargo.lock` does not match the manifests.

## Out of scope
- One crate for every small module (why: K130, they may share a crate at first)

## Notes
Design 2.10, 3.17; K117, K124, K130, K53.
Only the modules Phase 0 needs have a crate; later ones (index, memory, backup and so on) are added with their first code. Ports crates come with T04, the Tauri dependency with T07.
No `vendor/` (decided 2026-12-20, replaces the first decision of the same day): `Cargo.lock` fixes every version and its checksum, and a build with `--locked` fails when anything differs, so a copy of the packages adds no integrity. Its price (about 370 packages with Tauri, large diffs nobody reads) was higher than its use. The repository holds only project code and lock files; the packages come from the registry (and from the cargo cache of the machine). Supply chain risk is handled by the lock, `cargo audit`, deliberate updates and a reason for each new package. The same rule holds for Node (`pnpm-lock.yaml`, `--frozen-lockfile`, from E01-T07). Pure Rust packages are preferred; a C dependency needs a recorded reason.
Minimal quick-layer commands are set here because the commit hook needs them; T05 completes them.
E01-C31 (a test that compared `vendor/` with `Cargo.lock`) was removed with the folder, in the change of issue 88; E01-C33 replaced it.
