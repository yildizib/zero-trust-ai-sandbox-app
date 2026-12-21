# 0005: Pure Rust cryptography libraries for the vault

- Status: proposed (accepted when the user approves it, E03-C3)
- Date: 2026-12-21
- Related issue: #122

## Context
The vault needs authenticated encryption for records, a password-based key derivation, key derivation from the master key, a keyed hash for the fingerprints of secrets, a plain hash and signatures. Rule K53 prefers pure Rust libraries and allows a C dependency only as a recorded exception when no Rust option is enough. Open point A14 asked whether the cryptography libraries could be pure Rust or would need an exception. Source: design 3.6 and 3.17; K53, K100, K132, A14.

## Options
1. RustCrypto crates (pure Rust, one build chain, published vectors in their own tests): `chacha20poly1305`, `argon2`, `hkdf`, `hmac`, `sha2`, `ed25519-dalek`.
2. `ring`: fast and widely used, but it carries C and assembly, so it would need a recorded exception, and it has no Argon2id.
3. libsodium bindings: one proven library with every function, but C code and a system or bundled build step on three platforms.

## Decision
Option 1, with no exception. The functions and the vectors that prove them (`crates/vault/tests/vectors.rs`, criterion E03-C1):

| Need | Choice | Vector |
|---|---|---|
| Records (design: authenticated, bound to id, kind and project) | XChaCha20-Poly1305 (24-byte random nonce, so no counter is kept) | draft-irtf-cfrg-xchacha-03, A.3.1, plus a changed record and a changed context are refused |
| Password to key | Argon2id | RFC 9106, 5.3 |
| Master key to key slots and project keys | HKDF-SHA-256 | RFC 5869, A.1 |
| Fingerprints for exact masking (K132) | HMAC-SHA-256 | RFC 4231, 4.2 |
| Hash | SHA-256 | FIPS 180-2, B.1 |
| Signatures | Ed25519 | RFC 8032, 7.1, TEST 1 |

The vectors were copied from the RFC and draft texts, not written from memory. Only the needed features are on: no default features for `chacha20poly1305`, `argon2`, `sha2` and `ed25519-dalek`, and the `asm` feature of `sha2` is off. The RustCrypto crates use CPU intrinsics from the Rust standard library, not C or assembly files.

Checks (E03-C2): a test in `tools/workspace-checks` shows that the whole dependency tree of `vault` contains no `cc`, `cmake`, `bindgen` or `*-sys` package and that every package in it has a license from the allowed list. The release build on macOS and Linux and the type check for Windows run at the epic gate (`scripts/full-build.sh build`).

## Consequences
- Rule A14 is answered: no C exception for cryptography. SQLite and SQLCipher (K29) stay the only recorded exceptions, decided in E04.
- Two random-number sources are not chosen here: the key and nonce generator comes with the vault file (E03-T02).
- Sources are not copied into the repository (issue 88); `Cargo.lock` pins the versions and `cargo audit` checks them.
- SSH libraries are out of scope until Phase 2. Ed25519 here is for the signing keys of the vault itself.
- The libraries are young major versions (`hkdf` 0.13, `sha2` 0.11, `argon2` 0.6, `chacha20poly1305` 0.11, `ed25519-dalek` 3.0). Look at this decision again if a RustSec advisory names one of them or a library stops being maintained.
