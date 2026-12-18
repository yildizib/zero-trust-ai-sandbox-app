# 0007. Plugins as separate processes, MCP-like protocol, owner-only

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K2, K15, K16

## Context

Plugins can be misdirected by the model and need narrow authority; third-party plugins would enlarge the trust surface.

## Decision

Plugins that touch the outside world run as separate processes with narrow authority. The protocol stays close to MCP (JSON-RPC over pipes: list commands, call command). Task and memory are core-internal modules implementing the same interface and passing the same policy gate. Only the project owner writes plugins; there are no external plugins. External MCP servers may later run inside a work environment with the core as gateway.

## Alternatives considered

- In-process plugins: no isolation.
- Open plugin ecosystem: unacceptable trust surface for now.

## Consequences

- Isolation and a small, fixed command set per plugin.
- Process management and IPC overhead.
- Adding a plugin means adding a registry entry, not changing existing code (see principles).
