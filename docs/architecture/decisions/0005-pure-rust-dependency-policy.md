# 0005. Pure-Rust-first dependency policy

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K53, K29

## Context

Memory safety and auditability of dependencies matter in a security product; C code enlarges the audit surface.

## Decision

Pure-Rust libraries are preferred. A C dependency is allowed only if a trial shows no Rust option suffices, and then as a recorded exception. SQLCipher is a conscious, decided exception (maturity, ready SQL and full-text search, audited encryption). Dependency sources are vendored into the repository. No external CLI tools are used by plugins.

## Alternatives considered

- Allowing C dependencies freely: larger attack surface, harder cross-platform builds.

## Consequences

- Fewer memory-safety risks; some libraries (git, SSH) need maturity trials before use (open items A13, A14).
- CI enforces `cargo deny` and `cargo audit`; exceptions are recorded as ADRs.
