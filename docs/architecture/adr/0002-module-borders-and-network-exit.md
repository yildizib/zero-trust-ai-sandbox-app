# 0002: Module borders and a single network exit

- Status: accepted
- Date: 2026-12-20
- Related issue: #74

## Context
The core holds secrets, decides what is allowed and talks to the network. If any module can reach any other one, or open its own connection, no single place can guarantee that data was checked before it left. Modules must also be replaceable and testable alone. Source: design 2.10 and 3.7; K47, K117, K124, K125, K128.

## Options
1. One core crate with folders as modules: least work at first, but the compiler does not stop a shortcut between modules.
2. Separate crates that may use each other directly: clearer, but concrete dependencies grow and modules cannot be replaced.
3. Separate crates that know each other only through interfaces, and one crate that connects them: more types and wiring code, but every border is visible and can be checked.

## Decision
Option 3.
- A module depends only on `types` and `ports`; only `app` connects concrete modules.
- `proxy` is the only exit to the network for the core and its helper processes. It cannot be switched off and stays closed on failure. Provider and local model calls go through it too.
- A module owns its tables, migrations, settings schema and event types. No other module reads its tables.
- `unsafe` code stays in the `platform-*` crates.

## Consequences
- A module can be replaced or tested with a fake behind its interface.
- A new feature often needs a change in `ports` and in `app`, not only in its module.
- Libraries that open their own connections cannot be used as they are, for example Tauri's updater.
- Interfaces change often at first; they are frozen after the thin slice (E02-T07). Look at this decision again there.
