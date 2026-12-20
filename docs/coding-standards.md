# Coding standards

How code is written in this project. It belongs to the project: `/devflow update` never overwrites it. The assistant fills it from the existing code (`/devflow init`) and asks the user only where the code does not give an answer. Without code yet, it prepares a draft from the language and technology named in the decision records (`docs/architecture/adr/`) or the project profile, and checks it against the code later. Every rule names its source: a file that shows it, a tool configuration, a decision record with the convention it implies, or the user's decision with its date.

Status: agreed (2026-12-20)
<!-- not filled in yet | draft from ADR NNNN (YYYY-MM-DD) | agreed (YYYY-MM-DD) -->

What a formatter or linter already enforces is not repeated here; name the tool and its configuration file instead.
There is no interface code yet: rules for TypeScript and React come from common conventions and are compared with the code after E01-T07.

| Topic | Rule | Source |
|---|---|---|
| Formatter and linter | Rust: `rustfmt` with default settings and `clippy` with warnings as errors. Interface: Prettier and ESLint, from E01-T07 on | `.devflow/qa.conf`; project profile |
| File and folder names | Rust: one crate per module in `crates/<module>`, build helpers in `tools/`, files in `snake_case`, crates in `kebab-case`. Interface: one folder per feature, component files in `PascalCase`, other files in `camelCase` | `crates/`, `tools/workspace-checks/src/`; K124, K129; React convention |
| Types, classes, components | `UpperCamelCase`. A type says what it is; no `Manager`, `Helper` or `Util` | Rust API Guidelines (C-CASE); ADR 0001 |
| Functions, methods, variables | Rust: `snake_case`, getters without `get_`. TypeScript: `camelCase`. Whole words, no abbreviations | `tools/workspace-checks/src/graph.rs`; Rust API Guidelines (C-GETTER) |
| Constants, enums | Rust constants in `UPPER_SNAKE_CASE`, enum variants in `UpperCamelCase`. An enum instead of several `bool` parameters | `tools/workspace-checks/src/rules.rs`; Rust API Guidelines |
| Visibility | Private by default; a crate exports only what its `lib.rs` names with `pub use` | `tools/workspace-checks/src/lib.rs` |
| Database tables, columns, migrations | `snake_case`; a table name starts with its module (`vault_…`). Only the owning module reads or writes it and carries its own numbered migrations | K128 |
| Command names and fields | `snake_case` for Tauri commands and for all JSON fields, as in Rust. TypeScript types are generated and never written by hand | user's decision 2026-12-20; K129 |
| Test files and test names | Unit tests in a `tests` module of the same file, acceptance tests in the `tests/` folder of the crate. The name starts with the criterion ID and then says what is proven: `E01_C4_app_may_connect_every_module`. Each rejected case has an allowed case next to it. A test makes its own data and removes it | `tools/workspace-checks/tests/rules.rs` |
| Folder structure and layers (what may call what) | A module depends only on `types` and `ports`; only `app` connects modules; only `app-tauri` uses Tauri; only `proxy` uses the network; `unsafe` only in `platform-*`. Checked by tests | ADR 0001, ADR 0002 |
| Imports | Groups in the order standard library, other packages, own crate, with a blank line between. No wildcard imports except `use super::*` in unit tests | `tools/workspace-checks/src/graph.rs` |
| Dependencies | Only with a reason in the PR, with the fewest features, version in the workspace `Cargo.toml`, no copy in the repository (the lock file is committed and every build uses `--locked`) | `Cargo.toml`; E01-T01; design 3.17 |
| Error handling | Each module crate has one error `enum` made with `thiserror`; callers match on variants, never on text. `Result<_, String>` only in `tools/`. No `unwrap`, `expect` or `panic!` outside tests. If a security check fails, the answer is no. An error message never contains a secret or user content | user's decision 2026-12-20; `tools/workspace-checks/src/vendored.rs` for tools |
| Logging | The `tracing` package, added when first needed. Logs hold IDs, counts and error kinds, never content, secrets or personal data. The audit log is a separate module, not a log file | user's decision 2026-12-20; design 3.14, 3.17 |
| Secrets in code | A secret has its own type without `Debug`, `Display`, `Clone` or serialization, and is wiped when dropped | design 3.17; E03 |
| Texts in the interface | Every text has a key in the Turkish and the English file; no text in a component | K104; E01-C28 |
| Comments and documentation | English. Each crate starts with `//!` saying what it is for. Public items get a `///` line when the name does not say it all. A comment gives the reason, not what the code does. No commented-out code | `crates/*/src/lib.rs`, `tools/workspace-checks/src/` |

## Known exceptions

Older code that deviates, and whether it is brought in line when touched.

None. The code of E01-T01 and E01-T02 was written before this file and follows it.
