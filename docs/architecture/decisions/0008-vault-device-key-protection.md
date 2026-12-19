# 0008. Vault device key protection in Phase 0

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: A20, K7, K12, K28, K96, 2.24, 2.25, 3.6
- Issue / PR: #19 / #59

## Context

The vault master key is wrapped three ways: password (Argon2id), recovery key and a device slot bound to the hardware for fast unlock and Touch ID (brainstorm 3.6). A20 asked whether Secure Enclave and biometric Keychain items work with the project's own certificate. The trial (EVIDENCE P0-01.2) measured:

- Secure Enclave keys and Touch ID-bound signing work, but only as non-persistent keys that die with the process.
- A persistent Secure Enclave key and any data protection keychain item need the `keychain-access-groups` entitlement. With ad-hoc and with the own self-signed certificate the call fails (-34018) and a binary signed with that entitlement is killed by the system: the entitlement needs a provisioning profile, i.e. an Apple developer membership.
- The legacy file keychain works with the own certificate but, as observed, does not keep another process of the same user out.

Not tested: the Developer ID plus profile route, and a `LocalAuthentication` Touch ID gate in front of a software key.

Invariant 1 and the vault design require that the master key is never stored in the clear and that the user knows when hardware protection is missing (brainstorm 2.25: do not fall silently to weak protection).

## Decision

Proposed, for the maintainer to confirm or change:

1. **For the personal period (v0.1.0):** the device slot is not hardware-bound. The master key is wrapped by the password slot and the recovery slot only; the device slot is a software slot whose key sits in the legacy keychain under the app's own certificate and is documented as weaker. First-run and the vault screen say so openly. Touch ID is offered only as a convenience gate (`LocalAuthentication`, to be tried when the vault is built) and is never described as hardware protection.
2. **Before the first distribution to other people** (K96): get the Apple developer membership, re-run this trial with a provisioning profile, and, if it works, add a persistent Secure Enclave device slot behind the same `KeyProtector` interface. No change to the vault format is needed because slots are independent.
3. The `KeyProtector` interface (brainstorm 2.10) stays the only place where this differs; a fake test-only backend is kept (QA 3.7).

## Alternatives considered

- **Get the membership now.** Would allow hardware protection from the start but costs money and time before any code exists and before the design is proven; K96 allows the own certificate for the personal period.
- **Ephemeral Secure Enclave key per launch.** Works, but a key that dies with the process cannot unwrap a master key stored across launches; it protects nothing at rest.
- **No device slot at all.** Simplest; but unlock would need the password every time, which hurts the long-task design (K28).

## Consequences

- P0-05 builds password and recovery slots first; the device slot is added as a software slot and marked in the UI.
- At rest the protection against a stolen laptop rests on the password and on FileVault (K123), not on hardware. This is a weaker guarantee than brainstorm 3.6 describes and must not be advertised as hardware-bound until step 2 is done.
- Same-user malware can read the software slot (already named as an honest limit in brainstorm 3.6).
- Invariant touched: 1 (secrets never reach the model) is unchanged; the vault's protection at rest is weaker in Phase 0. Tested by: vault tests with the fake backend and a test that the master key is never written unwrapped.
