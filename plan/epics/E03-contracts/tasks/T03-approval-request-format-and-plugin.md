---
id: T03
epic: E03
title: Approval request format and plugin kinds
status: created
issue:
branch:
pr: 
legacy_id: P0-03.3
legacy_issue: 53
tier: T-Sec
depends_on: E03-T01
---

## Goal

Channel-independent signed approval request (parameters and digest, single-use number, expiry), the defer result, the job identity in a secret's usage binding, the plugin kind that runs a tool inside a work environment, and context-stage registry fields with the request-hash event.

## Acceptance criteria
- E03-C6: request carries digest, number and expiry; a changed parameter invalidates it (test)
- E03-C7: defer result and job identity exist in the types
- E03-C8: stage record and request-hash event are declared

## Out of scope

See the epic scope.

## Tests required

Tamper test on the digest; replay test on the single-use number; expiry test.

## Notes

Context: K25, K108 remaining rows, 3.1 (approval request), 2.14 (stage record).

Security notes: Approval must bind to arguments: any change means a new request.

Tier: T-Sec. Migrated from P0-03.3 (old issue #53, closed unmigrated).
