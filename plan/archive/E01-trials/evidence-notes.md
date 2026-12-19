# P0-01 Evidence

Record of what was actually done: one `##` section per merged sub-task, added in the PR that completes it. Keyed by **PR number**. Merge commit hashes are deliberately not stored (squash merges rewrite history and `develop` is protected, so they cannot be backfilled); look them up with `gh pr view <n> --json mergeCommit` or in the report from `scripts/plan-report.sh`. The PR number is known only after the PR is opened, so it is added in the "plan bookkeeping" commit made right after opening the PR (WORKFLOW 1.1).

Only real, scrubbed results: no invented output, no private data or local paths ([SECURITY.md](../../../docs/SECURITY.md)).

Each section heading must start with the sub-task ID, exactly as in TASKS.md (checked by `scripts/plan-check.sh`).

## E01-T01 Rust warm-up and vault/policy core prototype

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
- **Follow-ups:** decided in E01-T07: the spike code is deleted (the lessons above stay here; code recoverable from git history).

## E01-T02 A20: Secure Enclave and biometric Keychain with own certificate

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
- **Deviations from plan:** none. ADR 0008 accepted by the maintainer in the PR review.
- **Follow-ups:** decision on the vault device slot (ADR 0008); a short trial of the profile route after the membership exists (before first distribution, K96).

## E01-T08 A14: crypto and TLS libraries (incl. SQLCipher build)

- **Issue / PR:** #29 / #60  ·  **Date:** 2026-12-18  ·  **Author:** AI-claude-sonnet-5-5
- **Summary:** Throwaway spikes `spikes/crypto-libs/` (five tiny crates, each outside any workspace) built each candidate stack and counted what ends up in the dependency tree: packages, files of C/assembly source, licenses. Machine: Apple Silicon, macOS 27.2.1, toolchain 1.97.1. Only the build side was measured (see limits).
- **Results (cold build, dev profile, `measure.py` over `cargo metadata`):**

| Stack | Packages | C/asm source files | Build time | Notes |
| --- | --- | --- | --- | --- |
| Vault primitives: RustCrypto `chacha20poly1305` 0.11, `aes-gcm` 0.11, `argon2` 0.6, `ed25519-dalek` 3, `hmac` 0.13, `sha2` 0.11 | 48 | **0** | 3.8 s | all pure Rust. One transitive crate is licensed `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (a choice, so Apache/MIT applies) |
| TLS: `rustls` 0.23 with `ring` 0.17.14 | 65 | 147 (`ring` 145, `cc` 2) | 7.6 s | ISC/MIT-style licenses |
| TLS: `rustls` 0.23 with `aws-lc-rs` 1.20 | 34 | **1824** (`aws-lc-sys` 1677 + ring leftovers in the metadata) | 13.0 s | needs C toolchain; `cargo tree` shows `aws-lc-sys`, no `ring` |
| TLS: `rustls` 0.23 with `rustls-rustcrypto` 0.1.0-pre.0 | 96 | 0 in the built tree (`cargo tree` shows no `ring`; `cargo metadata` over-counts) | 10.4 s | provider is a **pre-release**, not a stable version |
| SQLCipher via `rusqlite` 0.44 `bundled-sqlcipher` | 24 | 413 (SQLCipher source) | 3.8 s | **on macOS the crypto is Apple CommonCrypto** (`SQLCIPHER_CRYPTO_CC`, links Security.framework), not libtomcrypt; Linux and Windows link a system OpenSSL (`libsqlite3-sys` build script) |
| SQLCipher via `bundled-sqlcipher-vendored-openssl` | 27 | 1474 (OpenSSL) + 413 | 38.4 s | OpenSSL 3.6 built from vendored source |

  Note: `cargo metadata` lists every package in the lock file, including ones not built on this target, so the C/asm counts for the TLS rows are upper bounds; `cargo tree` was used to confirm which crypto backend is really built.
- **SQLCipher roundtrip (both builds, synthetic data):** `cipher_version` 4.21.0 community; plaintext marker not visible in the file; file does not start with the SQLite header; a wrong key cannot read; the right key can. Temp file removed.
- **Correction (2026-12-19, found while checking libtomcrypt):** the first version of this section called the `bundled-sqlcipher` build "built-in libtomcrypt". That was wrong. `libtomcrypt` ships in `sqlcipher-src` only for targets without a system crypto library (e.g. wasm). The macOS binary imports `CCCryptorCreate`/`CCKeyDerivationPBKDF` (checked with `nm`) and links Security.framework.
- **Added after review (2026-12-19):**
  - **Advisories:** `cargo audit` 0.23.0 with 1662 advisories, run on all six lock files: no vulnerabilities in any. One warning, `paste` 1.0.15 (RUSTSEC-2024-0436, no longer maintained), only in the `rustls-rustcrypto` tree.
  - **Real TLS handshake on loopback** (self-signed P-256 certificate, 2-day life, made with the system `openssl`, synthetic): `ring`, `aws-lc-rs` and `rustls-rustcrypto` providers each completed TLS 1.3 and TLS 1.2 with echo, and each rejected a wrong server name. Suites chosen: ring and aws-lc `AES_256_GCM_SHA384`; rustls-rustcrypto `AES_128_GCM_SHA256`. **Finding:** `rustls::crypto::ring::default_provider` is marked deprecated in rustls 0.23.49 ("no support for post-quantum algorithms"); the maintained default is `aws-lc-rs`.
  - **Audit status of the libraries:** not verified by me. SQLCipher/`sqlcipher-src` README states fuzzing and cross-checks against the OpenSSL provider, which is the maintainers' claim, not an independent audit.
  - **Still not measured:** runtime performance, Windows/Linux builds (CI, E02-T06), SQLCipher on Linux/Windows without OpenSSL (not tried whether `sqlcipher-src`'s libtomcrypt can be selected on native targets).
- **Verification:** all crates build; the SQLCipher program runs as above. `scripts/check.sh` at the repository root does not cover spikes (no root `Cargo.toml`). No `unsafe` in the spikes' own code.
- **Security notes:** invariant 1 unaffected. **Not measured:** independent audit status of each library, runtime performance, Windows and Linux builds. See the added section above for what was checked later.
- **Deviations from plan:** none.
- **Follow-ups:** ADR 0009 accepted by the maintainer in the PR review (revised 2026-12-19 after the corrections above); the SSH half of A14 stays in P2-03. Re-check on Windows/Linux in E02-T06 (CI).

## E01-T09 Plugin process isolation on macOS

- **Issue / PR:** #33 / #61  ·  **Date:** 2026-12-19  ·  **Author:** AI-claude-sonnet-5-5
- **Summary:** Throwaway spike `spikes/plugin-isolation/` (std-only Rust probe, outside any workspace). The probe tries: loopback TCP connect, read of a canary file outside the allowed directory, read and write inside it, write outside it, running another program, and reading stdin. It was run under four isolation setups on Apple Silicon, macOS 27.2.1, with ad-hoc signing and with the self-signed certificate from E01-T02. Result: **works.** A helper with no network, a restricted file view and a working stdin/stdout pipe is achievable without an Apple developer membership. The best mechanism is the App Sandbox entitlement on a signed helper; the sandbox profile route is a working fallback.
- **Results** (net = loopback connect; canary = read outside allowed dir; write-out = write outside allowed dir):

| Setup | net | canary | read allowed | write allowed | write-out | exec other program |
| --- | --- | --- | --- | --- | --- | --- |
| A. no isolation (baseline) | allowed | allowed | allowed | allowed | allowed | allowed |
| B. `sandbox-exec` with a deny-list profile (`allow default`, then deny) | denied | denied | allowed | allowed | denied | denied |
| C. `sandbox-exec` with an allow-list profile (`deny default`) | denied | denied | allowed | allowed | denied | denied (exec limited to the helper) |
| D. helper applies `sandbox_init` to itself with a deny-list profile | denied | denied | allowed | allowed | denied | denied; reading unrelated paths such as `/etc/hosts` stayed allowed (deny-list) |
| E. signed (self-signed **and** ad-hoc) + `com.apple.security.app-sandbox` + embedded `Info.plist` | denied | denied | denied until an exception entitlement is added | denied until added | denied | not tested |
| E2. E plus `com.apple.security.temporary-exception.files.absolute-path.read-write` for the data dir | denied | denied | allowed | allowed | denied | not tested |

  Further observations:
  - An allow-list profile needs broad system allowances (`/usr/lib`, `/System`, `mach*`, `sysctl*`, `ipc*`) before a Rust binary starts; without them it aborted (exit 134). The final profile still denied the network and everything outside the data dir.
  - A child process started by a sandboxed shell stayed sandboxed (`nc` to the loopback listener was blocked, while the same command outside the sandbox connected). A sandboxed process could not apply a more permissive profile (`sandbox_apply: Operation not permitted`).
  - stdin/stdout pipes work under B to E2 (JSON-RPC style transport is not affected).
  - Launch cost for 100 starts: 0.20 s plain, 0.83 s through `sandbox-exec`, 0.46 s signed with the App Sandbox entitlement.
  - A signed binary with the `app-sandbox` entitlement but **no** embedded `Info.plist` crashed at start (SIGTRAP, exit 133); with an embedded bundle identifier it ran.
  - Running E created an app container for the bundle identifier under the user's `Library/Containers`; removing it as the same user failed (`Operation not permitted`, protected). The spike left it behind; it is empty and can be removed with extra rights.
  - Not a trap: the sandbox state is enforced by the kernel for the process; the parent need not be sandboxed.
- **Not tested:** the dedicated helper user route (creating a user and a per-user firewall rule needs administrator rights, not tried); Linux and Windows isolation (out of scope for this task, needs its own trial before those platforms); whether the real plugin set needs more allowances than a probe (for example DNS is deliberately absent); resistance against a plugin that tries to attack the sandbox itself (kernel-level escapes); behaviour under a notarized, Developer ID signed build.
- **Verification:** `cargo fmt`, `cargo clippy --all-targets -- -D warnings` clean on toolchain 1.97.1; std only, one `extern` declaration for `sandbox_init`, which is marked deprecated in the SDK header (`sandbox.h` says the header is deprecated). `scripts/check.sh` at the repository root does not cover spikes.
- **Security notes:** invariant 4 (commands only in work environments) and invariant 3 (single egress) are the ones concerned: a plugin that can open sockets would bypass the proxy. Under B to E2 it cannot, measured on loopback only; an external address was deliberately not contacted. All values synthetic.
- **Deviations from plan:** none. ADR 0010 accepted by the maintainer in the PR review.
- **Follow-ups:** decision in ADR 0010; P0-15 builds the helper launcher on the chosen mechanism; a trial on Linux and Windows before those platforms are supported.

## E01-T07 Epic acceptance

- **Issue / PR:** #24 / #62  ·  **Date:** 2026-12-19  ·  **Author:** AI-claude-sonnet-5-5
- **Summary:** All four trials are recorded and the throwaway code is removed. Maintainer decision (in chat): delete the spikes; nothing is archived.
- **Decisions recorded:**

| Trial | Sub-task | Result | Record |
| --- | --- | --- | --- |
| Rust warm-up, vault and policy prototype | E01-T01 (PR #26) | lessons for P0-03 to P0-06 | EVIDENCE only, no ADR (no architecture change) |
| A20 Secure Enclave and biometric Keychain | E01-T02 (PR #59) | works with limits | ADR 0008, Accepted |
| A14 crypto, TLS, SQLCipher build | E01-T08 (PR #60) | choices with recorded exceptions | ADR 0009, Accepted |
| Plugin process isolation on macOS | E01-T09 (PR #61) | works | ADR 0010, Accepted |

  Dropped sub-tasks (reasons on their lines in TASKS.md): .3 to .6 (moved to P1-03, P1-04, P1-06, P0-09 and P2-03).
- **Spikes removed:** `spikes/vault-policy`, `spikes/secure-enclave`, `spikes/crypto-libs`, `spikes/plugin-isolation`. They stay recoverable from git history: each was added by the merge commit of its PR (#26, #59, #60, #61); `git show <merge commit>:spikes/<name>/` prints the files.
- **Verification:** `scripts/plan-report.sh`: `OK: 0 FAIL, 0 WARN, 30 epic(s), 30 sub-task(s)` (run before this change; re-run after merge). `scripts/plan-check.sh` ok. No `spikes/` reference remains outside EVIDENCE and the P0-02 notes.
- **Open items carried to later epics** (not P0-01 gaps): Apple developer membership and a re-run of the A20 trial with a provisioning profile before first distribution (ADR 0008); Linux/Windows build and OpenSSL backend decision in E02-T06 (ADR 0009); plugin launcher with the isolation tests in P0-15 and Linux/Windows isolation trials before those platforms (ADR 0010); `ZT Spike Dev` certificate on the maintainer's keychain and the empty app container left by the signed run can be removed by the maintainer.
- **Deviations from plan:** none.
