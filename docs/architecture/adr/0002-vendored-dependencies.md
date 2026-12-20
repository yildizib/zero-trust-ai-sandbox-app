# 0002: Dependencies are copied into the repository

- Status: accepted
- Date: 2026-12-20
- Related issue: #73

## Context
A security app must know exactly which code it is built from. A dependency that changes or disappears at its source must not change a build. Source: design 3.17; K53.

## Options
1. `Cargo.lock` only: small repository, versions and hashes are fixed, but every new machine needs the network and the registry.
2. `Cargo.lock` and a copy of all sources in `vendor/`: builds offline, and an update is visible as a diff. The repository grows.

## Decision
Option 2. `.cargo/config.toml` points cargo to `vendor/`, and a test builds a fresh checkout offline with an empty cargo home (E01-C1). Pure Rust packages are preferred. A C dependency needs a record of its own.

The privacy scan skips `vendor/`, because public author addresses in third-party code stopped the commits (user's decision). In return a test compares `vendor/` with `Cargo.lock` and the file list of each package (E01-C31).

## Consequences
- After each dependency change run `cargo vendor --versioned-dirs vendor`; such diffs are large.
- The check finds additions and changes made by accident. It does not stop someone who changes a file together with its list.
- `privacy-scan.py` and `pre-commit` differ from devflow kit 0.8.0 until the kit has the same setting.
- Look at it again if the size of the repository becomes a problem, for example when Tauri is added (E01-T07).
