---
id: T02
epic: E01
title: A20: Secure Enclave and biometric Keychain with own certificate
status: completed
issue:
branch:
pr: 59
legacy_id: P0-01.2
legacy_issue: 19
tier: T-Sec
depends_on: 
---

## Goal

Verify on macOS whether Secure Enclave and biometric-bound Keychain items work with the project's own signing certificate.

## Acceptance criteria
- E01-C3: Result (works / works with limits / fails) with the exact conditions in EVIDENCE.md
- E01-C4: ADR drafted for the vault key protection design

## Out of scope

See the epic scope.

## Notes

Context: Open decision A20.

Security notes: Trial code is throwaway and lives outside the workspace; no real secrets, personal data or local paths. Result is recorded in EVIDENCE.md and, if it decides something, in an ADR.

Tier: T-Sec. Migrated from P0-01.2 (old issue #19, closed unmigrated).
