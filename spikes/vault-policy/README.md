# vault-policy spike (P0-01.1)

Throwaway prototype, **not part of the product**. It lives outside any Cargo workspace and is removed or archived in the epic acceptance sub-task (P0-01.7). Findings are recorded in `docs/plan/epics/P0-01-trials/EVIDENCE.md`.

What it tries:

- `vault`: secrets can be used (HMAC-SHA256 sign and verify, output redaction) but never read back. No `get`, no `Clone`, redacted `Debug`, zeroed on drop, validated ids.
- `policy`: a pure decision function. A grant per tool is a ceiling; the risk class and session taint set a floor; the result is the stricter of the two. No grant, or any parse failure, is `Deny`.

Run (from this directory):

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Only synthetic values are used. Dependencies: `hmac`, `sha2`, `subtle`, `zeroize` (pure Rust).
