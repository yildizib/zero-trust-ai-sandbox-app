# 0001. Tauri 2 with a Rust core and web UI

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K11, K13, K14

## Context

The app needs a small attack surface, a clear separation between the trusted core and the UI that renders untrusted model output, and reliable wiping of secrets from memory. It must be cross-platform with macOS first.

## Decision

We will use Tauri 2 or later. The core and all plugins are written in Rust as a platform-independent library that does not know Tauri. The UI is TypeScript and React (Vite, single-page app) inside the Tauri webview. One codebase; platform-specific code is limited and behind interfaces.

## Alternatives considered

- Electron: larger attack surface, weaker core/UI separation, harder secret hygiene.

## Consequences

- Smaller attack surface and a natural core/UI split; Rust helps with secret zeroization.
- Each OS uses its own webview, so UI behavior must be tested on all three.
- Core, plugins, memory and tasks are all Rust; Swift appears only as a separate helper process for the managed macOS sandbox (Phase 2).
- Tested by building and running core tests on macOS, Windows and Linux from day one.
