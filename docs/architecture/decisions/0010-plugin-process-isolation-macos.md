# 0010. Plugin process isolation on macOS

- Status: Proposed
- Date: 2026-12-19
- Brainstorm reference: 2.11, 3.7, K2, K15
- Issue / PR: #33 / #61

## Context

ADR 0007 says plugins that touch the outside world run as separate processes with narrow authority; the brainstorm requires no network and a restricted file view at OS level. The trial (EVIDENCE P0-01.9) measured four mechanisms on macOS without an Apple developer membership:

- `sandbox-exec` with an SBPL profile: works, including an allow-list profile; the command-line tool and the `sandbox_init` interface are deprecated by Apple but functional on the tested release.
- Helper applying `sandbox_init` to itself: works, same deprecation.
- Signed helper with the App Sandbox entitlement and an embedded `Info.plist`: works with ad-hoc and with the own certificate; supported, non-deprecated path; needs an exception entitlement for the plugin's data directory; leaves an app container in the user's library that cannot be removed without extra rights.
- Dedicated helper user: not tested (needs administrator rights).

Children of a sandboxed process stay sandboxed and a sandboxed process cannot loosen its profile.

## Decision

Proposed, for the maintainer to confirm or change:

1. **Primary mechanism:** each plugin helper is a separate signed binary with the App Sandbox entitlement, no network entitlements, and a file exception for its own data directory only. The core starts it and talks to it over stdin/stdout pipes (ADR 0007).
2. **Fallback, used when the entitlement route fails on a release or is unavailable:** the core starts the helper through an allow-list SBPL profile (`sandbox-exec`). It is a **weaker, deprecated** mechanism and is allowed only with a visible note in the audit log and the settings screen; if neither mechanism can be established, the plugin does not start (fail closed).
3. **No plugin gets a network entitlement or a profile that allows sockets.** Anything needing the internet goes through the core proxy (invariant 3); this is checked by a test that a helper cannot connect to a local listener.
4. Per platform: this ADR covers macOS only. Linux and Windows get their own trial and ADR before they are supported.
5. The dedicated-user route stays an option for a later hardening step; not required for v0.1.0.

## Alternatives considered

- **Profile route only:** works today and is simple, but relies on interfaces Apple has deprecated; kept as fallback.
- **Dedicated helper user with a firewall rule:** strongest isolation, but needs administrator rights at install and per-user network rules; too heavy for the personal period.
- **No OS isolation (rely on the policy engine):** violates the brainstorm requirement and invariant 3; not acceptable.

## Consequences

- P0-15 implements the launcher with a fake plugin helper and tests: network denied, canary outside the data directory unreadable, pipe works, children stay sandboxed.
- Each helper binary must carry an embedded `Info.plist` and be signed; the build must sign helpers in CI and locally (A20 certificate is enough for the personal period).
- Weaker fallback effect on invariants 3 and 4: with the profile route the isolation is only as long-lived as Apple keeps the interface; a release that removes it makes the fallback unavailable and plugins refuse to start instead of running unconfined.
- Side effect to document: per-identifier containers remain after uninstall; a cleanup step needs extra rights.
- Not tested and therefore not claimed: kernel-level escape resistance, dedicated user route, Linux and Windows.
