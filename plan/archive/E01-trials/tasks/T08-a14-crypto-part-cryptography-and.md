---
id: T08
epic: E01
title: A14 (crypto part): cryptography and TLS libraries
status: completed
issue:
branch:
pr: 60
legacy_id: P0-01.8
legacy_issue: 29
tier: T-Sec
depends_on: 
---

## Goal

Compare cryptography and TLS library candidates for the vault and the proxy: C or assembly content, audits, maintenance, license, platform support.

## Acceptance criteria
- E01-C5: Findings and recommendation in EVIDENCE.md
- E01-C6: ADR drafted, incl. whether a recorded exception to ADR 0005 is needed

## Out of scope

See the epic scope.

## Notes

Context: Open decision A14, cryptography half; ADR 0005. The vault (P0-05) and the proxy (P0-08) need it in Phase 0. The SSH half stays with P2-03.

Security notes: No custom cryptography; synthetic data only.

Tier: T-Sec. Migrated from P0-01.8 (old issue #29, closed unmigrated).
