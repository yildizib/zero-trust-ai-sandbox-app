# P0-01 Evidence

Record of what was actually done: one `##` section per merged sub-task, added in the PR that completes it. Keyed by **PR number**. Merge commit hashes are deliberately not stored (squash merges rewrite history and `develop` is protected, so they cannot be backfilled); look them up with `gh pr view <n> --json mergeCommit` or in the report from `scripts/plan-report.sh`. The PR number is known only after the PR is opened, so it is added in the "plan bookkeeping" commit made right after opening the PR (WORKFLOW 1.1).

Only real, scrubbed results: no invented output, no private data or local paths ([SECURITY.md](../../../SECURITY.md)).

Each section heading must start with the sub-task ID, exactly as in TASKS.md (checked by `scripts/plan-check.sh`).

## P0-01.1 Rust warm-up and vault/policy core prototype

- **Issue / PR:** #18 / #26  ·  **Date:** 2026-12-18  ·  **Author:** AI-claude-sonnet-5-5
- **Summary:** Throwaway prototype `spikes/vault-policy/` (outside any workspace): a vault that uses secrets without revealing them and a fail-closed policy decision function. Purpose: warm up on the target Rust stack and learn the API shape before P0-03 to P0-06.
- **Changes:** `vault` (validated `SecretId`, zeroed `Secret`, `sign`, `verify` in constant time, exact-match `redact`; no `get`, no `Clone`, redacted `Debug`); `policy` (`RiskClass` R0 to R3, `Decision` ordered by strictness, `ToolName`, per-tool grant as ceiling, `risk_floor`, `evaluate`, `evaluate_raw`); `tests/flow.rs` mini pipeline.
- **Verification:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (pedantic enabled) and `cargo test` clean on toolchain 1.97.1: 22 tests passed (20 unit, 2 integration; incl. RFC 4231 HMAC vector and exhaustive grant x risk x taint invariants). Hand-run mutation check with 17 deliberate bugs: 15 killed at once; 2 survived (unknown id falling back to another secret in a non-empty vault, and the `R3` parse mapping), tests added, both killed now; 1 equivalent mutation survived as expected. `scripts/check.sh` at the repository root passed but does not cover the spike (no root `Cargo.toml`); CI does not either.
- **Security notes:** invariants 1, 2 and 10 exercised in miniature. Known limit written as a test: exact-match redaction does not catch encoded forms (hex shown), so the real output filter must handle encodings and fingerprints. Synthetic values only.
- **Lessons for the build:**
  - The vault can sign, verify and redact, but the proxy must inject credential headers, which the prototype does not cover. The design already answers this: the vault provides the `AuthInjector` interface to the proxy (brainstorm section 2.10); P0-05 and P0-08 implement it. (Corrected on 2026-12-18: first recorded as an open question.)
  - Grant-as-ceiling plus risk-floor combined with `max` over a derived `Ord` is small, total and easy to test exhaustively; keep it. Open question for P0-06: whether a tainted session should also raise R1 (local write) above Allow (the prototype does not).
  - Mutation checks found two real test gaps that line coverage would not show; worth repeating on T-Sec code (QA-STANDARDS) and a candidate for CI later.
  - Dependency tree of the four crates: 23 packages; build-time proc-macro crates (`syn`, `quote`, `proc-macro2`) and `libc` (bindings, via `cpufeatures`); no C source of its own.
  - `cargo-audit` and `cargo-deny` are not installed locally; P0-02 must provide them for CI (ADR 0005).
  - Workspace-style lints in the spike (`forbid(unsafe_code)`, deny unused, clippy `all` + `pedantic`) worked without friction; `unwrap`/`expect`/`panic` denied outside tests only needed `cfg_attr(not(test), ...)`.
- **Deviations from plan:** none.
- **Follow-ups:** keep-or-delete decision for the spike code is taken in P0-01.7 (recommendation: delete after the ideas are in P0-03 to P0-06; nothing here is production code).

## P0-01.2 A20: Secure Enclave and biometric Keychain with own certificate

- **Issue / PR:** #19 / #59  ·  **Date:** 2026-12-18  ·  **Author:** AI-claude-sonnet-5-5
- **Summary:** Throwaway spike `spikes/secure-enclave/` (outside any workspace, Rust with `security-framework` 3.7) tried which Keychain and Secure Enclave operations work under which code signature. Machine: Apple Silicon, macOS 27.2.1, Touch ID enrolled. Signatures compared: linker-signed ad-hoc, ad-hoc, and a self-signed code-signing certificate created by the maintainer in Keychain Access (not trusted by the system, used by name). Result: **works with limits.** Hardware-backed keys work only as non-persistent keys; a persistent Secure Enclave key needs an entitlement that the own certificate cannot give.
- **Results (all with synthetic values):**

| Case | Ad-hoc | Self-signed | Notes |
| --- | --- | --- | --- |
| Secure Enclave key, create and sign (not persistent) | OK | OK | key lives only as long as the process |
| Secure Enclave key bound to Touch ID, create | OK | OK | |
| Same key, sign | not run | OK | Touch ID prompt appeared and was confirmed by the maintainer |
| Secure Enclave key, persistent (data protection keychain) | error -34018 | error -34018 | missing entitlement |
| Data protection keychain generic password (plain or with access control) | entitlement error | entitlement error | |
| Binary signed with `keychain-access-groups` entitlement | killed (exit 137) | killed (exit 137) | restricted entitlement needs a provisioning profile |
| Hardened runtime on top | same as above | same as above | |
| Legacy file keychain generic password, write and read | OK | OK | |
| Same item read by a rebuilt binary re-signed with the same identity | - | OK, no prompt | |
| Same item read by a differently signed (ad-hoc) copy | - | OK, no prompt observed | legacy keychain gave no isolation from another process of the same user |

- **Verification:** `cargo fmt`, `cargo clippy --all-targets -- -D warnings` clean on toolchain 1.97.1; one direct dependency (`security-framework`), 7 packages in the tree, no `unsafe` in the spike's own code. `scripts/check.sh` at the repository root does not cover the spike (no root `Cargo.toml`).
- **Security notes:** invariant 1 (model never sees secrets) is not affected by the trial. Honest limits of the result: (1) the Developer ID plus provisioning-profile route that would allow a persistent Secure Enclave key was **not tested**, no Apple developer membership exists; (2) a `LocalAuthentication` Touch ID gate in front of a software-held key was **not tested**; (3) the "no isolation" finding for the legacy keychain was seen once on one machine without a visible prompt, and a hidden prompt cannot be excluded.
- **Deviations from plan:** none. ADR 0008 is drafted as `Proposed`; maintainer decides.
- **Follow-ups:** decision on the vault device slot (ADR 0008); a short trial of the profile route after the membership exists (before first distribution, K96).
