---
id: T07
epic: E01
title: Create the desktop shell
status: completed
issue: 79
branch: feature/79/desktop-shell
pr: 98
---
## Goal
An empty macOS window runs on top of the core with almost no rights.

## Acceptance criteria
- E01-C25: The webview can call only the commands on the allow list; any other command is refused.
- E01-C26: The content security policy contains no remote source, and file, shell and network plugins are not enabled.
- E01-C27: The build fails when the generated TypeScript types differ from the Rust types.
- E01-C28: The build fails when a text key exists in only one of the Turkish and English files.
- E01-C32: The test run of the interface writes JUnit XML in which the criterion ID of a TypeScript test can be read.
- E01-C40: The lint check of the interface fails when only-the-bridge-talks-to-the-core or a layer border of ADR 0003 is broken (a layer imports a layer above it, or a feature imports another feature).
- E01-C41: The interface boundary tests do not fail from the default test timeout on a slow runner (added by issue 100).
- E01-C42: The full build fails when the interface does not build, and the macOS release build holds the real interface, not the placeholder page (added by issue 100).
- E01-C43: The lint check of the interface also reports another feature reached through a path that goes up to `features`, `app` imported from a nested feature folder, a dynamic `import()` or `require` of the Tauri API outside the bridge, and React in `domain` (added by issue 100).
- E01-C29 [manual]: The app opens on macOS and shows its version, read from the core.

## Out of scope
- Screens (why: E02 and E08)

## Notes
Provisional name and identifier: zero-trust-ai-sandbox. Design 2.12, 3.13; K14, K104.

How it is built (2026-12-20):
- `crates/app-tauri` is the shell: one command, `app_version`, which returns `VersionInfo` from `app::version()`. The allow list (`src/allow_list.rs`) is the only source of the permissions: `build.rs` makes `allow-app-version` from it, and `capabilities/default.json` gives the main window that permission and nothing else (no `core:` permissions either). A command that is registered but not on the list is refused by Tauri (test E01-C25). The tests run on Tauri's mock runtime with the real compiled-in permissions.
- The content security policy allows only `'self'`, `data:` for images and the local `ipc:` channel; no plugin is in `Cargo.lock` (E01-C26).
- `ui/` is the interface (React, Vite, TypeScript). Layers are in ADR 0003 (`generated → domain → bridge → state → ui → features → app`), checked by ESLint `no-restricted-imports` and proved by `src/boundaries.test.ts` (E01-C40; it lints existing files with planted imports). The version is read by `bridge/getVersion`, held by `state/useVersion` and shown by `features/about`. Texts are in `src/ui/i18n/locales/{tr,en}.json` with a tiny `translate`; the library for plurals and the like comes with E08 when a screen needs it. The language check is a test (E01-C28).
- TypeScript types are generated with `ts-rs` from `crates/app-tauri/src/messages.rs` into `ui/src/generated/` and committed; the test fails when they differ (E01-C27). After a change: `UPDATE_BINDINGS=1 cargo test -p app-tauri --test bindings`.
- JUnit: `vitest` writes `target/vitest/ui/junit.xml`, next to nextest's file; `JUNIT_GLOB` is `target/*/*/junit.xml` (E01-C32).
- Linux and Windows build and test the core only (`--exclude app-tauri`): the shell is a macOS application, and the web view needs system libraries. The CI quick layer on `develop` installs them and builds everything.
- To see it (E01-C29, manual): `pnpm --dir ui install && pnpm --dir ui build && cargo run -p app-tauri`.

Issue 100 (2026-12-20, found in the review after PR 98): the run on `develop` failed because the first type-aware lint of `boundaries.test.ts` took longer than vitest's 5 s default on the runner, so `testTimeout` is 60 s (E01-C41). The border rules are one small ESLint rule in `ui/eslint.config.js` that resolves each import path and looks up the layer table (E01-C43); it replaced the per-folder regex patterns, which missed paths such as `../../features/x` and `import()`. `scripts/full-build.sh build macos` runs `pnpm --dir ui build` first and skips the shell build when it fails, so the shell never embeds the placeholder (E01-C42).

Dependencies (reasons, versions in `Cargo.toml` / `ui/package.json`, lock files committed, no vendor):
- Rust: `tauri` 2 (features `wry`, `compression`; no plugin), `tauri-build` 2, `ts-rs` 12 (no extra features), `serde` (already used).
- Interface: `react` and `react-dom` (K14), `@tauri-apps/api` (the call to the shell), `vite` and `@vitejs/plugin-react` (build), `@types/node` (for the boundary test), `typescript` (6.0.3, because `typescript-eslint` does not support 7 yet), `vitest` (tests and JUnit), `eslint`, `@eslint/js`, `typescript-eslint`, `globals`, `prettier`, `@types/react`, `@types/react-dom`. Versions are exact. `@tauri-apps/cli` is not added: `cargo run` needs no CLI; it arrives with the first bundle.
- Not added: a library for translations, a test library for React (no screen yet).

