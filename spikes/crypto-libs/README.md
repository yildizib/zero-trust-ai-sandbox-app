# crypto-libs spike (P0-01.8, A14)

Throwaway trial, **not part of the product**; each crate has its own empty `[workspace]`; removed or archived in P0-01.7. Findings: `docs/plan/epics/P0-01-trials/EVIDENCE.md`.

`rustcrypto`, `tls-ring`, `tls-awslc`, `tls-rustcrypto`, `sqlcipher`, `sqlcipher-tc` only build candidate stacks (the `sqlcipher*` ones also run a roundtrip on a temp file with synthetic data). `measure.py` counts packages and C/asm source files per crate:

```bash
python3 measure.py rustcrypto tls-ring tls-awslc tls-rustcrypto sqlcipher sqlcipher-tc
```

The `tls-*` crates also run a loopback handshake. They read a synthetic, short-lived DER certificate and key from the directory in `ZT_TLS_DIR` (create them yourself with `openssl`; none is stored in the repository):

```bash
ZT_TLS_DIR=<dir> cargo run
```
