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
- E01-C1: `cargo build --locked --offline` succeeds from a fresh checkout with the vendored dependencies.
- E01-C2: `vault`, `policy`, `filter` and `proxy` are separate crates.
- E01-C3: No core crate depends on Tauri; only the shell crate does.
- E01-C31: A file in `vendor/` that is added, changed or missing compared with `Cargo.lock` and the package's own file list is found by a test.

## Out of scope
- One crate for every small module (why: K130, they may share a crate at first)

## Notes
Design 2.10, 3.17; K117, K124, K130, K53.
Only the modules Phase 0 needs have a crate; later ones (index, memory, backup and so on) are added with their first code. Ports crates come with T04, the Tauri dependency with T07.
Why `vendor/` and not only `Cargo.lock` (decided 2026-12-20): the lock file fixes versions and hashes, but a new machine still needs the network and the registry. With the copy the build works offline and an update is visible as a diff. The price is a larger repository and large diffs; look at it again if the size becomes a problem, for example with Tauri (T07). Pure Rust packages are preferred; a C dependency needs a recorded reason.
After a dependency change: `cargo vendor --versioned-dirs vendor`. Minimal quick-layer commands are set here because the commit hook needs them; T05 completes them.
`vendor/` is skipped by the privacy scan because it holds public third-party code (decided 2026-12-20); E01-C31 closes that gap. It does not stop someone who changes a file together with its list.
