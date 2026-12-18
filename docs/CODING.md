# Coding Standards

Conventions for all code in this repository (Rust core and plugins, TypeScript/React UI, scripts). Mechanical rules are enforced by tooling (`scripts/check.sh`, CI); this document covers what tools cannot. Items marked **(proposal)** are starting choices to confirm in the first implementation issues; record changes as ADRs when they affect architecture.

Related: [architecture/principles.md](architecture/principles.md) (invariants), [QA-STANDARDS.md](QA-STANDARDS.md) (tests, gates), [SECURITY.md](SECURITY.md) (private data), [WORKFLOW.md](WORKFLOW.md).

## 1. General

- **Language:** code, identifiers, comments, commit messages and technical docs are in English. User-facing UI text goes through i18n resources (Turkish and English first), never hardcoded in components or core.
- **Simplicity:** the smallest design that works. No speculative abstractions, no feature flags or config for hypothetical needs, no dead code. Three similar lines beat a premature abstraction.
- **Comments:** explain *why*, not *what*. Document invariants, security reasoning and non-obvious constraints. No commented-out code, no `TODO`/`FIXME` without an issue number (`TODO(#123): ...`).
- **No private data** in code, tests, fixtures, comments or logs (see SECURITY.md). Decoy values only.
- **Formatting is not debated:** `rustfmt` and Prettier defaults plus the committed config files. Line width 100 **(proposal)**.
- **Files:** UTF-8, LF line endings, final newline, no trailing whitespace (`.editorconfig` to be added with the first code).
- **One concern per module/file.** Split a file when it holds more than one responsibility, not by line count alone.

## 2. Naming conventions

### 2.1 Rust (follows the Rust API Guidelines)

| Item | Convention | Example |
| --- | --- | --- |
| Crates / packages | `kebab-case`; prefix `zt-` **(proposal)** | `zt-policy`, `zt-vault`, `zt-ports`, `zt-app`, `zt-platform-macos` |
| Modules, files, functions, variables | `snake_case` | `evaluate_policy`, `tool_call.rs` |
| Types, traits, enums, enum variants | `UpperCamelCase` | `PolicyDecision::AskStrong` |
| Constants, statics | `SCREAMING_SNAKE_CASE` | `MAX_TOOL_CALLS_PER_TURN` |
| Lifetimes, generics | short `'a`, `T`; descriptive when it helps (`'ctx`, `Plugin`) | |
| Conversions | `as_` (cheap ref), `to_` (expensive), `into_` (consuming), `from_`, `try_` | `as_str`, `into_bytes` |
| Getters | no `get_` prefix | `name()`, not `get_name()` |
| Booleans | read as a statement | `is_tainted`, `has_grant`, `can_relax` |
| Errors | `<Thing>Error`, one per module/crate | `VaultError`, `PolicyError` |
| Test functions | `<unit>_<condition>_<expected>` | `path_with_dotdot_is_rejected` |
| Cargo features | `kebab-case`, additive only | `fake-keychain` |

Domain vocabulary is fixed by the glossary of the brainstorm: use the same English term everywhere (`policy engine`, `vault`, `outbox`, `tainted session`, `work environment`, `grant`, `target list`, `decoy secret`). Do not introduce synonyms (no "sandbox" for "work environment" in code identifiers, no "token" for "secret" unless it is a model token).

### 2.2 TypeScript / React

| Item | Convention | Example |
| --- | --- | --- |
| Files: components | `PascalCase.tsx` | `ApprovalDialog.tsx` |
| Files: everything else | `kebab-case.ts` | `format-duration.ts` |
| Components, types, interfaces, enums | `PascalCase`; no `I` prefix | `SessionState` |
| Variables, functions, hooks | `camelCase`; hooks start with `use` | `useSessionEvents` |
| Constants | `SCREAMING_SNAKE_CASE` for true constants | `MAX_VISIBLE_CARDS` |
| Booleans | `is`/`has`/`can`/`should` prefix | `isTainted` |
| Event handlers | `handleX` (definition), `onX` (prop) | `onApprove` |
| Test files | `<name>.test.ts(x)` next to the unit | |

### 2.3 Other

- **Scripts:** `kebab-case.sh`, executable, `#!/usr/bin/env bash`, `set -euo pipefail`, shellcheck-clean, a header comment with usage.
- **Docs:** process and policy docs in `UPPERCASE.md` (`WORKFLOW.md`, `PLAN.md`, `TASKS.md`, `EVIDENCE.md`, `README.md`); reference docs in `kebab-case.md` (`principles.md`, `overview.md`); ADRs `NNNN-kebab-title.md`.
- **Git:** branch and commit naming is defined in WORKFLOW (section 2 and 4.3.1).
- **Database:** `snake_case`, singular table names, explicit migrations, no dynamic SQL built from strings.
- **IDs on the wire/disk:** stable, opaque, never derived from secrets or personal data; every record carries a persistent id and timestamp (reserved extension point K108).

## 3. Rust rules

- **Edition and toolchain:** latest stable, pinned with `rust-toolchain.toml`; `rust-version` set in `Cargo.toml` **(proposal)**.
- **Workspace lints** (in the workspace `Cargo.toml`): `unsafe_code = "forbid"` for every crate that does not need it; `unused_imports`, `unused_variables`, `dead_code` as errors in CI; clippy `all` + `pedantic` selectively **(proposal)** with `-D warnings`.
- **No `unwrap()` / `expect()` / `panic!` / indexing that can panic in non-test code** of T-Sec and core crates. Return errors. `expect` is allowed only for provable invariants with a message stating the invariant. `clippy::unwrap_used` and `clippy::expect_used` are denied there.
- **Errors:** library crates use `thiserror` enums with context, no stringly-typed errors; binaries/`app` may use `anyhow` at the top level only **(proposal)**. Errors never include secret values or private paths; implement `Display` deliberately.
- **Fail closed:** `match` on decisions and results is exhaustive, no `_ =>` that allows. A missing rule, unparsable input or internal error maps to deny.
- **Secrets:** wrap in a dedicated type (`Secret<T>`) that implements `Zeroize` + `ZeroizeOnDrop`, has a redacted `Debug`/`Display`, no `Clone` unless needed, no `Serialize`. Secrets are not put in `String`, env vars, command-line args, logs, error messages or panic payloads. Compare with constant-time equality.
- **Boundaries as types:** untrusted input becomes a validated type at the edge (parse, don't validate): `ProjectPath`, `HostName`, `ToolName`. Core code accepts only validated types. Labels like `Tainted<T>` / `Data<T>` for external content so it cannot be mistaken for instructions.
- **Paths:** never concatenate user/model strings into paths; resolve and canonicalize through the path-safety module, check containment, handle case-insensitive filesystems, Windows reserved names and `.git` look-alikes. No `std::fs` calls outside the files/storage modules.
- **Side effects behind ports:** time, randomness, filesystem, network, process spawning and platform APIs are accessed through traits in `ports` so they can be faked in tests. No direct `SystemTime::now()` or `rand::thread_rng()` in decision logic.
- **Concurrency:** prefer message passing; shared state behind a clear owner. Reads may run in parallel, writes are ordered as the model issued them (K20). No blocking calls in async code; document cancellation behavior.
- **Logging:** structured (`tracing`), levels used consistently; never log secrets, prompts, tool output or file contents at any level; audit log entries carry no content. Redaction is tested.
- **Dependencies:** new crate = justification in the PR (maintenance, license, unsafe/C code, transitive size). Pure Rust first; a C dependency needs a recorded ADR (0005). `cargo deny` and `cargo audit` must pass. Pin via `Cargo.lock`; vendored sources per policy.
- **Public API:** minimal `pub`; `pub(crate)` by default; `#[must_use]` on results that must be handled; doc comments on every public item with an example where useful; `#[non_exhaustive]` on public enums that may grow.
- **Modules:** a core package never imports another concrete module, only `ports` traits; wiring happens in `app` only.

## 4. TypeScript / React rules

- **Strict TypeScript:** `strict: true`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` **(proposal)**. No `any` (use `unknown` and narrow), no non-null `!` without a comment, no `@ts-ignore` (use `@ts-expect-error` with a reason).
- **Lint:** ESLint with `no-unused-vars`, unused-imports as errors, `react-hooks` rules, `eslint-plugin-security`-style rules **(proposal)**; a custom rule/restricted-imports config forbids filesystem, vault and Tauri-secret APIs from UI code.
- **UI is untrusted-content-aware:** model output is rendered as text/markdown through a sanitizer, never `dangerouslySetInnerHTML` with raw model or tool output; links from model output are not auto-opened; no inline scripts/eval; strict CSP.
- **No secrets in the UI:** the UI never holds or logs a secret; secret entry uses the native window (K42). State management does not persist sensitive data to `localStorage`/`sessionStorage`.
- **Components:** function components, hooks, small and focused; props typed explicitly; no business or policy logic in components (the core decides, the UI displays); side effects in hooks; accessibility: real `<button>`/`<label>`, keyboard reachable, ARIA only when needed.
- **Data flow:** the UI talks to the core only through the typed command/event interface (generated or shared types, one source of truth for message shapes). Validate incoming events at the boundary (zod or equivalent **(proposal)**).
- **i18n:** all visible strings through the i18n layer; no string concatenation for sentences.

## 5. Security-sensitive coding checklist

For any change in T-Sec areas (policy, vault, proxy, filters, audit log, path safety, approvals, backup/crypto):

- [ ] Fails closed on every error path (tested)
- [ ] No secret reaches logs, errors, UI, model input, backups, or plugin processes
- [ ] Untrusted input is parsed into validated types before use
- [ ] No new network path outside the proxy; no command execution outside work environments
- [ ] Crypto uses audited libraries only, no custom primitives, no hardcoded keys or nonces, constant-time comparisons
- [ ] New `unsafe` (if unavoidable) has a `// SAFETY:` comment and a recorded justification
- [ ] Property/adversarial/fuzz tests added per QA-STANDARDS section 2

## 6. Review and style disputes

- Tooling output is the tie-breaker for formatting; do not argue style in reviews.
- Reviewers apply this document and the invariants; a deviation needs a short written reason in the PR or an ADR when architectural.
- Changes to this document go through a normal `docs/` PR; conventions marked **(proposal)** are confirmed or changed in the first Rust and TypeScript issues and then lose the marker.
