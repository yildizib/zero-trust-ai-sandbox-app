# 0003: Dependency rules are checked by our own tests

- Status: accepted
- Date: 2026-12-20
- Related issue: #74

## Context
The design relies on borders: modules know each other only through interfaces, only `proxy` reaches the network, and `unsafe` code stays in the platform crates. A rule that is only written down gets broken unnoticed. Licenses that require opening our source must not enter either. Source: design 2.10 and 2.24; K47, K100, K117.

## Options
1. Review by hand: no code, but not reliable.
2. `cargo-deny` for licenses and bans, and something else for the module borders: widely used, but one more tool to install and two places with rules.
3. A small crate, `tools/workspace-checks`, that reads the package graph from cargo: one place and no extra tool, but we maintain it.

## Decision
Option 3. Four checks run with the normal tests before every commit: module borders, network use, `unsafe` code and licenses (E01-C4 to E01-C8). The compiler also refuses `unsafe`, through `unsafe_code = "forbid"` in the workspace.

Allowed licenses are permissive ones only; the list is in `tools/workspace-checks/src/license.rs`. GPL, LGPL, AGPL and MPL are not on it. Only the user adds a license.

## Consequences
- A violation fails before the commit, with the rule in the message.
- The network check sees declared dependencies and socket types in our own source, not what a third-party package does inside.
- Known vulnerabilities are not covered; that scan comes with E01-T05.
- Look at it again if the checks need much maintenance, or if a needed package has a license outside the list (Tauri's dependencies may, E01-T07).
