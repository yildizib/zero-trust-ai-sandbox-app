# 0009. Crypto and TLS libraries: recorded exceptions to ADR 0005

- Status: Accepted
- Date: 2026-12-18 (revised 2026-12-19)
- Brainstorm reference: A14, K53, K29
- Issue / PR: #29 / #60

## Context

ADR 0005 prefers pure Rust and allows C only as a recorded exception; A14 asked which crypto libraries to use for the vault and the proxy and whether the ones with C or assembly become exceptions. The trial (EVIDENCE P0-01.8) found:

- The vault primitives (AEAD, Argon2id, HMAC, SHA-2, Ed25519) exist as pure Rust (RustCrypto family, `dalek`): 0 C/asm files; no advisories.
- TLS with `rustls`: all three providers completed real TLS 1.3 and 1.2 handshakes and rejected a wrong server name. `ring` carries about 145 C/asm files but its `default_provider` is **deprecated** in rustls 0.23.49 (no post-quantum algorithms); `aws-lc-rs` is the maintained default with about 1700 C files; `rustls-rustcrypto` is pure Rust but a **pre-release** (0.1.0-pre.0) with an unmaintained transitive crate (`paste`, RUSTSEC-2024-0436, a warning, no vulnerability).
- SQLCipher: on macOS `bundled-sqlcipher` uses **Apple CommonCrypto**, not libtomcrypt (a first draft of this ADR said otherwise; corrected). On Linux and Windows it links OpenSSL (system, or vendored with +1474 C files and a 10 times longer build). Whether libtomcrypt can be selected on native targets was not tried.

Not measured: independent audit status, performance, Windows/Linux builds (P0-02.6 CI).

## Decision

Proposed, for the maintainer to confirm or change:

1. **Vault and signing primitives:** pure-Rust RustCrypto and `dalek` crates. No exception.
2. **TLS (proxy):** `rustls` with the **`aws-lc-rs`** provider, as a **recorded exception** to ADR 0005 (the maintained default; post-quantum key exchange available). Revisit when `rustls-rustcrypto` is stable. The provider stays inside the proxy package only (K117), so a switch touches one place. `ring` is not chosen because its default provider is deprecated.
3. **SQLCipher:** `bundled-sqlcipher` as the K29 exception. Crypto backend per platform: CommonCrypto on macOS (system library, no extra C of ours); on Linux and Windows decide in P0-02.6 between system OpenSSL and vendored OpenSSL (a second recorded exception, vendored per ADR 0005), after the CI build shows what works.
4. Each exception is listed in `deny.toml` / the dependency allowlist (P0-02.5) with this ADR number, and vendored (ADR 0005).

## Alternatives considered

- **Everything pure Rust incl. TLS (`rustls-rustcrypto`):** best match to ADR 0005 but a pre-release provider in the one component that talks to the internet; not acceptable for a stable base yet.
- **`rustls` + `ring`:** smaller C surface (about 10 times less than aws-lc), but the provider is deprecated and lacks post-quantum support.
- **SQLCipher with vendored OpenSSL everywhere:** most uniform, but a very large C dependency and long builds; kept as the Linux/Windows candidate.

## Consequences

- C/asm in the tree is `aws-lc-sys`, SQLCipher, and on Linux/Windows an OpenSSL; CI (`cargo deny`, `cargo audit`) tracks them. `cargo audit` is clean for all trial stacks today.
- Provider swap in the proxy package and backend swap under SQLCipher do not change the database format.
- A C toolchain (and for aws-lc possibly CMake/NASM on Windows) becomes a build requirement; P0-02.6 must prove it on all three platforms.
- Invariants touched: 1 and 3 indirectly (protection of keys and of the single egress). Tested by: vault known-answer tests, a TLS handshake test against a local server in P0-08, an encrypted-database roundtrip test in P0-04.
- Before acceptance the maintainer should have an independent view on the audit status of the chosen crates; this trial did not do it.
