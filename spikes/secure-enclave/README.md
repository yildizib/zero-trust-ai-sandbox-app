# secure-enclave spike (P0-01.2, A20)

Throwaway trial, **not part of the product**; outside any Cargo workspace; removed or archived in P0-01.7. Findings: `docs/plan/epics/P0-01-trials/EVIDENCE.md`.

It tries which Keychain and Secure Enclave operations work under which code signature. Synthetic values only.

```bash
cargo build
target/debug/spike-secure-enclave <se-plain|se-persist|se-bio-gen|se-bio|kc-plain|kc-presence|kc-bio>
```

`se-bio` and `kc-bio` / `kc-presence` ask for Touch ID or the login password: run them yourself.
