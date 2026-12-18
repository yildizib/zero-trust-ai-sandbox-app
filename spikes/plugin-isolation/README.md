# plugin-isolation spike (P0-01.9)

Throwaway trial, **not part of the product**; outside any Cargo workspace; removed or archived in P0-01.7. Findings: `docs/plan/epics/P0-01-trials/EVIDENCE.md`.

`spike-plugin-isolation` is a probe: it tries to connect to a loopback port, read and write files, run a program and read stdin, and prints ALLOWED or DENIED per probe. It is run under different isolation setups (none, `sandbox-exec` profile, self-applied `sandbox_init`, code-signed with the App Sandbox entitlement). Synthetic data only.

```bash
cargo build
target/debug/spike-plugin-isolation net 127.0.0.1:<port> read <file> write <file> exec /bin/echo
sandbox-exec -f helper.sb target/debug/spike-plugin-isolation read <file>
```

For the signed variant the helper needs an embedded `Info.plist` with a bundle identifier (`cargo rustc -- -C link-arg=-sectcreate -C link-arg=__TEXT -C link-arg=__info_plist -C link-arg=<plist>`) and `codesign --entitlements` with `com.apple.security.app-sandbox`. Warning: running it creates an app container under the user's `Library/Containers` that cannot be removed without extra rights.
