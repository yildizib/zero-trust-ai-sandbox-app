# Principles and invariants

These are binding for every change, human or AI. A change that weakens one needs an ADR first and explicit maintainer approval. They are tested (see [../QA-STANDARDS.md](../QA-STANDARDS.md)); security reports against them are in scope ([../SECURITY.md](../SECURITY.md)).

## Security invariants

1. **The model never sees secrets** (passwords, tokens, keys). The vault uses secrets on the model's behalf; it does not return them.
2. **Every model-initiated action is a plugin command that passes the policy engine.** Default is deny. R3 (irreversible) is never automatic.
3. **External content is data, never instructions** (mail, web, files, command output). Policy does not read instructions.
4. **The single network egress is the core proxy.** It cannot be disabled and fails closed.
5. **Commands run only in work environments** (managed sandbox or external SSH VM), never on the user's machine.
6. **The UI (webview) has no access to the vault or the filesystem.** Secret entry happens in a native window.
7. **Every tool call goes through the fixed nine-step pipeline;** no step may be skipped.
8. **Projects are isolation units:** no cross-project access to files, memory or keys.
9. **The AI cannot write to the user's real git repository or `.git` directory.**
10. **Fail closed:** every error path in policy, proxy, vault and filters denies.

## Architecture rules

- The core is a platform-independent Rust library made of small, separately testable packages. It does not know Tauri.
- No OS API calls in the core. Platform code lives in separate packages (`platform-macos`, later `platform-windows`, `platform-linux`) behind interfaces. Policy decisions are never platform-specific.
- Package names in this document are logical names (`ports`, `app`, `platform-macos`); the crate names carry the `zt-` prefix (`zt-ports`, ... see CODING.md section 2.1).
- Interfaces live in the `ports` package; a single assembly point (`app`) wires concrete modules. New plugins, detectors and stages are added through registry tables without modifying existing code.
- Pure-Rust dependencies first. A C dependency is allowed only as a recorded exception after a trial shows no Rust option suffices (SQLCipher is a decided exception). Dependency sources are vendored.
- Other languages (for example Swift for the macOS VM helper) run as separate small helper processes, never embedded in the core, with no vault access.
- No external CLI tools and no generic tunnels; GitHub via REST, git and SSH via pure-Rust libraries.
- The plugin protocol stays close to MCP (JSON-RPC over pipes: list commands, call command). Only the project owner writes plugins; there are no third-party plugins.
- Phase 0 reserves the extension points listed in the brainstorm (K108) in data structures and interfaces from day one.

## Decided source items

Brainstorm decisions K1–K136+ are agreed; "öneri" (proposal) items and the open decisions A4–A26 are not. See [decisions/README.md](decisions/README.md) for the ones already promoted to ADRs.
