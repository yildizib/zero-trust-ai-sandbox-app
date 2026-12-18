# 0009. Crypto and TLS libraries: recorded exceptions to ADR 0005

- Status: Proposed
- Date: 2026-12-18
- Brainstorm reference: A14, K53, K29
- Issue / PR: #29 / #PR

## Context

ADR 0005 prefers pure Rust and allows C only as a recorded exception; A14 asked which crypto libraries to use for the vault and the proxy and whether the ones with C or assembly become exceptions. The build trial (EVIDENCE P0-01.8) measured:

- The vault primitives (AEAD, Argon2id, HMAC, SHA-2, Ed25519) exist as pure Rust (RustCrypto family, `dalek`): 0 C/asm files.
- TLS with `rustls`: the `ring` provider carries about 145 C/asm files; `aws-lc-rs` about 1700; the pure-Rust provider `rustls-rustcrypto` exists but is a **pre-release** (0.1.0-pre.0).
- SQLCipher builds with its own libtomcrypt or with vendored OpenSSL (about 1500 more C files, build 10 times longer). Both roundtrips behave correctly.

Not measured: audit status, advisories, performance, a real handshake per provider, Windows/Linux builds.

## Decision

Proposed, for the maintainer to confirm or change:

1. **Vault and signing primitives:** pure-Rust RustCrypto and `dalek` crates. No exception.
2. **TLS (proxy):** `rustls` with the `ring` provider, as a **recorded exception** to ADR 0005 (one C/asm crate, small, widely used). Revisit when `rustls-rustcrypto` reaches a stable release; the provider stays behind the proxy package only (K117), so a switch touches one place.
3. **SQLCipher:** the built-in libtomcrypt build (`bundled-sqlcipher`), already the accepted K29 exception, **without adding OpenSSL**. If a review of that provider finds it unacceptable, fall back to vendored OpenSSL as a second recorded exception.
4. `aws-lc-rs` is not chosen: largest C surface and a heavier toolchain with no need shown.
5. Each exception is listed in `deny.toml` / the dependency allowlist (P0-02.5) with this ADR number, and vendored (ADR 0005).

## Alternatives considered

- **Everything pure Rust incl. TLS (`rustls-rustcrypto`):** best match to ADR 0005 but a pre-release provider in the one component that talks to the internet; not acceptable for a stable base yet.
- **`aws-lc-rs`:** FIPS-oriented and fast, but about ten times the C code of `ring` and a harder cross-platform build.
- **SQLCipher with vendored OpenSSL:** most commonly used combination, but adds a very large C dependency and a long build; kept as the fallback.

## Consequences

- C/asm in the tree is limited to `ring`, SQLCipher with libtomcrypt, and build helpers; CI (`cargo deny`, `cargo audit`) tracks them.
- A stricter step later is possible without a format change: provider swap in the proxy package; SQLCipher backend swap does not change the database format.
- Invariants touched: 1 and 3 indirectly (protection of keys and of the single egress). Tested by: vault known-answer tests, a TLS handshake test against a local server in P0-08, an encrypted-database roundtrip test in P0-04.
- Before acceptance the maintainer should have the audit/advisory status of the chosen crates checked; this trial did not do it.
