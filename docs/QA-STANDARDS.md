# QA Standards

Quality and test standards for this repository. Security is the product, so the bar is higher for the trusted core than for the rest. Numeric thresholds marked **(proposal)** are starting values to be confirmed or adjusted after the Phase 0 measurements; everything else is binding.

Related: [CODING.md](CODING.md) (naming, style, language rules), [WORKFLOW.md](WORKFLOW.md) (PR and release process), [architecture/](architecture/README.md) (principles, ADRs), [SECURITY.md](SECURITY.md) (private data, vulnerability reports), [AGENTS.md](../AGENTS.md), [design doc](brainstorm/zero_trust_ai_sandbox.md) sections 3.17 and 3.18 (app hygiene, test strategy).

## 1. Principles

1. **Invariants first.** The invariants in [architecture/principles.md](architecture/principles.md) are tested, not just documented. A change that weakens one fails review even if all tests pass.
2. **Fail closed.** Every error path in policy, proxy, vault and filters must deny. Tests assert the denial, not only the happy path.
3. **Deterministic by default.** No test depends on network, wall clock, real vendors or real credentials. Time, randomness and IO sit behind ports and are faked.
4. **Test the boundary, not the mock.** Security tests go through the real policy engine and the real nine-step tool-call pipeline, with fake plugins and fake models around them.
5. **A bug fix starts with a failing test** that reproduces it.
6. **No secrets, no real data** in tests, fixtures, snapshots or logs. Use decoys (`DECOY_SECRET_xxx`, `example.invalid`).

## 2. Risk tiers

| Tier | Code | Required |
| --- | --- | --- |
| T-Sec | policy engine, vault, proxy, filters (secret masking, decoy secrets), audit log, push guard, path safety, approval channel, backup/crypto | Unit + property tests + negative tests + fuzzing where parsing is involved; coverage gate 90% lines **(proposal)**; merge hold (WORKFLOW 7.3): the maintainer reviews the diff and approves in chat before merge; an AI's own review never counts; changelog `Security` entry |
| T-Core | orchestrator, context builder, model adapters, event log, storage, memory, tasks | Unit + integration tests; coverage 80% **(proposal)** |
| T-Plugin | plugins (files, git, github, env, ssh, mail...) | Contract tests against the plugin protocol, scope tests (cannot exceed granted authority), error-path tests; coverage 80% **(proposal)** |
| T-UI | React UI | Component tests, a11y checks, no vault/filesystem access (lint rule); coverage 70% **(proposal)** |
| T-Docs | docs, CI, scripts, tooling | Review; scripts get a smoke test |

When unsure about the tier of a change, use the higher one.

## 3. Test types

### 3.1 Unit tests
- Rust: `cargo test`, co-located `#[cfg(test)]` modules; small, one behavior per test, named `<unit>_<condition>_<expected>`.
- TypeScript: Vitest + Testing Library.

### 3.2 Property-based tests (T-Sec)
`proptest` for: policy rule matching (no input matches "allow" that a stricter rule denies), path normalization (no escape from the project dir, case-insensitivity and `.git` look-alikes on all platforms), secret masking (masked output never contains the secret or its fingerprint), serialization round-trips.

### 3.3 Negative and adversarial tests (T-Sec, T-Plugin)
A maintained corpus under `tests/adversarial/`:
- prompt-injection payloads in mail, web, file content and command output (the session becomes "tainted" and gated; no action follows from the text alone);
- exfiltration attempts (secrets in URLs, DNS-style encoding, oversized output, control characters);
- decoy secret read/send, which must stop the session;
- cross-project access attempts (files, memory, keys);
- direct writes to the real repo or `.git`, command execution outside a work environment, proxy bypass attempts.
Each design scenario (design doc section 1.4, scenarios 1-11) maps to at least one automated test; the mapping is kept in `tests/adversarial/README.md`.

### 3.4 Fuzzing (T-Sec)
`cargo-fuzz` targets for every parser that handles untrusted input: model output / tool call parsing, policy rule language, filters, plugin protocol messages, document extractor, import formats. Run in CI for a short budget per PR and longer on a schedule **(proposal: 60s per target per PR)**. Crashes become regression tests.

### 3.5 Integration and end-to-end
- The **thin slice** (Phase 0): UI intent -> core -> policy -> fake plugin -> filter -> audit -> model, with a fake model adapter. This test suite is the contract that stabilizes interfaces.
- Plugin integration tests run the real plugin process against a fake backend (fake SSH server, fake GitHub API, fake mail API).
- UI E2E (Playwright or Tauri driver) for the critical flows: first-run setup, vault unlock, approval prompt, denied action, secret entry in the native window, backup/restore.

### 3.6 Golden / snapshot tests
Context builder output is deterministic and snapshot-tested (stable cache prefix, staged reductions, tainted-content labeling). Snapshots are reviewed like code; an unexplained snapshot diff blocks the PR.

### 3.7 Platform tests
Core and tests build and pass on macOS, Windows and Linux from day one. Platform-specific behavior (path rules, keychain, process restriction) is behind interfaces; fake "unsafe, test-only" backends are used where real ones do not exist yet and are never shippable (a release build fails if one is linked).

### 3.8 Performance and token budgets
- Benchmarks (`criterion`) for filters, policy evaluation and the context builder; a regression above 20% **(proposal)** needs justification.
- Token and cost measurement (design doc T0) is part of QA: context size per scenario is recorded and compared between releases.

### 3.9 Backup/restore and crash safety
Backup, restore, recovery-key flows and event-log integrity (hash chains) have round-trip tests and corruption tests (truncated, tampered, reordered chunks must be detected).

## 4. Local gate and CI gates (required status checks)

**Local, before every commit:** `scripts/check.sh` (format, lint with unused imports/variables as errors, clean build, tests, plan-check, privacy scan), enforced by `scripts/ai-commit.sh` for AI commits (WORKFLOW 4.3.2). **After merge:** task artifacts are removed with `scripts/cleanup-task.sh` (WORKFLOW 4.8).

Every PR into `develop` / `main` must pass:

| Gate | Command / tool |
| --- | --- |
| Format | `cargo fmt --check`, `prettier --check` |
| Lint | `cargo clippy --all-targets -- -D warnings`, ESLint (incl. rule: UI must not import fs/vault APIs) |
| Types | `tsc --noEmit` |
| Unit + integration | `cargo test --workspace`, `vitest run` on macOS, Linux, Windows |
| Coverage | per-tier thresholds from section 2 |
| Adversarial suite | `tests/adversarial` |
| Fuzz smoke | short budget per target |
| Dependency audit | `cargo audit`, `cargo deny check` (licenses, bans, sources), `npm audit --omit=dev` |
| Secret scan | gitleaks (or equivalent) on the diff and full history on a schedule |
| Plan consistency | `scripts/plan-check.sh` |
| Plan vs reality (local, not a gate) | `scripts/plan-report.sh` before every Epic acceptance PR (WORKFLOW 1.1) |
| Privacy scan | fails on local paths (`/Users/`, `/home/`), emails, hostnames in tracked files |
| Build | release-profile build of the app |
| Unsafe code | `cargo geiger` report or `#![forbid(unsafe_code)]` on crates that do not need it; any new `unsafe` needs a written justification in the PR |

A red gate blocks merge. Flaky tests are fixed or quarantined within one business day with an issue; they are never "re-run until green".

## 5. Definition of Done

A change is done when:

- [ ] Issue acceptance criteria are met and demonstrable
- [ ] Tests exist for new behavior and for failure paths; bug fixes include a regression test
- [ ] `scripts/check.sh` passes locally and all CI gates are green
- [ ] Plan bookkeeping done (WORKFLOW 1.1): sub-task ticked in the epic's `TASKS.md`, `EVIDENCE.md` section added with real results, `plan-check` passes
- [ ] Task cleanup done after merge (worktree, branches, temp dirs, Docker resources)
- [ ] Tier requirements from section 2 met
- [ ] No new `TODO`/`FIXME` without an issue number
- [ ] Errors do not leak secrets or private data; logs reviewed
- [ ] Docs updated (README, architecture ADRs, changelog `Unreleased`)
- [ ] Invariants in `docs/architecture/principles.md` still hold; architectural change has an ADR; any change to a security default is called out in the PR

## 6. Code review standards

Routine PRs are merged by the agent once all gates are green (WORKFLOW 7.2); PRs on the merge-hold list (WORKFLOW 7.3) need the maintainer's review of the diff, and an AI's own review never replaces it. Reviewer checks, in order: invariants and trust boundaries, failure behavior (fail closed), tests that would fail if the code were wrong, simplicity (smallest design that works), naming and docs. For T-Sec changes the review explicitly answers: *What can a malicious model, plugin or document do with this change?* The answer is written in the PR.

## 7. AI-authored changes

AI commits (see WORKFLOW 4.3.1) get the same bar plus:

- The agent runs the relevant tests locally and reports the real result; it never claims tests pass without running them.
- AI-written tests must be able to fail: for T-Sec changes, show at least one test that fails against a deliberately weakened version of the code (mutation check).
- No test weakening to make a build pass: deleting, skipping or loosening an assertion needs an explicit justification in the PR and a human approval.
- No invented APIs, crates or CLI flags: dependencies are checked against the registry and `cargo deny` before use.
- Changes beyond the issue scope are split into separate issues/PRs.

## 8. Security testing beyond CI

- **Threat-model review** per phase: re-check the adversary table (D1-D5) against what shipped.
- **Dependency policy:** pure-Rust first; C dependencies only as recorded exceptions (K53); vendored sources verified.
- **Manual pre-release test pass** (release checklist in WORKFLOW 5.5): clean-machine first run, vault lock/unlock, denied vs approved action, backup and restore, signed and notarized build behavior.
- **Independent security audit** before any commercial distribution (design doc, distribution track).
- **Vulnerability reports:** handled per [SECURITY.md](SECURITY.md) (private reporting, scope, severity, safe harbor).

## 9. Bug and defect handling

| Severity | Examples | Rule |
| --- | --- | --- |
| S0 | An invariant is broken (secret reaches the model, policy bypass, command runs on host, proxy bypass) | Stop the line; hotfix flow (normal fix flow if nothing is released yet); regression + adversarial test; post-mortem note in the changelog `Security` section |
| S1 | Data loss/corruption, backup unreadable, vault unusable | Fix in the current cycle; release blocker |
| S2 | Wrong behavior with a workaround | Scheduled by priority |
| S3 | Cosmetic, docs | Backlog |

Every bug has an issue with severity label, reproduction steps (scrubbed of private data) and the regression test reference.

## 10. Test data and environments

- Fixtures live under `tests/fixtures/`, are synthetic, and are reviewed for private data like any other file.
- Network-facing tests use local fake servers; no test talks to a real vendor, GitHub, mail or SSH host.
- Real-vendor "smoke" checks, if ever added, are manual, opt-in, run with disposable credentials, and never in CI.
