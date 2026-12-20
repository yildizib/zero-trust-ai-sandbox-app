# 0003: Layers of the interface

- Status: accepted
- Date: 2026-12-20
- Related issue: #79

## Context
The interface is the untrusted part: it shows what the core decided and decides nothing. It will grow to many screens (chat, vault, approvals, settings). Without borders a screen calls the core directly, screens reach into each other, and a change of the core interface touches the whole tree.

## Options
1. Flat `src/` with components and hooks mixed: fastest at first, but nothing stops a shortcut.
2. Packages per layer (a monorepo inside `ui/`): hard borders, but heavy for one interface.
3. Folders per layer with lint rules that check the borders: the same result without the weight of packages.

## Decision
Option 3. Layers, from the inside out; a layer may import only from the layers before it:
`generated` (types made from Rust, never written by hand) → `domain` (plain TypeScript, no React) → `bridge` (the only place that talks to the core) → `state` → `ui` (dumb, reusable parts) → `features/<name>` (screens) → `app` (wiring).
- Only `bridge` imports `@tauri-apps/api`.
- A feature never imports another feature; shared things move down to `ui` or `domain`.
- `ui` knows no feature, no state and no bridge.
- The interface holds no secret; it asks the core for an operation.
- ESLint checks the borders (`no-restricted-imports`) and a test proves that a forbidden import is reported (E01-C40).

## Consequences
- A new feature is a new folder plus one bridge function and one allow-list entry in the core.
- A library for state (small store) or components arrives with the first screen that needs it (E02, E08); a UI kit that creates CSS at run time is out, because the content security policy allows only `'self'` styles.
- If the interface grows much larger, look again at packages (option 2).
