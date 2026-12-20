# 0001: Rust core, Tauri 2 shell, React interface

- Status: accepted
- Date: 2026-12-20
- Related issue: #82

## Context
The app shows untrusted content (model output) and keeps secrets at the same time. The core must not depend on the interface, so that a compromised interface reaches neither the vault nor the file system. macOS comes first; Windows and Linux follow. Source: design 2.3, 2.9, 2.10 and 3.13; K11, K13, K14.

## Options
1. Rust core with Tauri 2, and TypeScript with React (Vite) in the system webview: clear border between core and interface, smaller attack surface than Electron, secrets can be wiped from memory. Each system has its own webview, so the interface can look and behave differently.
2. Electron: the same browser everywhere, but a larger attack surface.
3. Other Rust interfaces: Dioxus (before 1.0, the border is not structural), GPUI (no mobile, more work by hand), Rust with WASM (few ready components).
4. Flutter with Rust: desktop is a second-class target and its dependencies are not confined.

## Decision
Option 1. The core is a library that does not know Tauri; `app-tauri` is a thin layer and the only crate that may use it (checked by the tests for E01-C3). The interface holds no secrets and makes no decisions. Heavy work on untrusted content, such as reading Markdown, happens in the core.

## Consequences
- The shell can be replaced without touching the core.
- There are two languages and two toolchains, and the types must be generated from Rust (E01-T07).
- The interface must be tested in the webview of each system before a release there.
- Look at it again if the webview of a target system cannot show the app properly, or if Tauri is no longer maintained.
