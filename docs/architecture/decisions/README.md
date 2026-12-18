# Architecture Decision Records

Format and process: [../README.md](../README.md). Template: [0000-template.md](0000-template.md). Status values: `Proposed`, `Accepted`, `Superseded by NNNN`, `Rejected`.

| ADR | Title | Status | Brainstorm source |
| --- | --- | --- | --- |
| [0001](0001-tauri-rust-core.md) | Tauri 2 with a Rust core and web UI | Accepted | K11, K13, K14 |
| [0002](0002-model-untrusted-policy-engine.md) | Untrusted model, mandatory policy engine, fail closed | Accepted | K3, K22, K23 |
| [0003](0003-single-network-egress-proxy.md) | Single network egress through the core proxy | Accepted | K47, K54 |
| [0004](0004-commands-only-in-work-environments.md) | Commands run only in work environments | Accepted | K73, K74, K75 |
| [0005](0005-pure-rust-dependency-policy.md) | Pure-Rust-first dependency policy | Accepted | K53, K29 |
| [0006](0006-sqlite-sqlcipher-event-log.md) | SQLite + SQLCipher and an append-only event log | Accepted | K17, K29 |
| [0007](0007-plugin-process-model.md) | Plugins as separate processes, MCP-like protocol, owner-only | Accepted | K2, K15, K16 |
| [0008](0008-vault-device-key-protection.md) | Vault device key protection in Phase 0 | Accepted | A20, K96 |
| [0009](0009-crypto-and-tls-libraries.md) | Crypto and TLS libraries: recorded exceptions to ADR 0005 | Accepted | A14, K53, K29 |
| [0010](0010-plugin-process-isolation-macos.md) | Plugin process isolation on macOS | Proposed | K2, K15, 2.11, 3.7 |

Open decisions (A4–A26 in the brainstorm) become `Proposed` ADRs when someone starts working on them.
