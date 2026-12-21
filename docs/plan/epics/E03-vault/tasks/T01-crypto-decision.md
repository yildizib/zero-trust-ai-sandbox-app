---
id: T01
epic: E03
title: Choose the cryptography libraries
status: completed
issue: 122
branch: feature/122/crypto-decision
pr: 123
---
## Goal
Proven libraries are chosen on evidence and recorded.

## Acceptance criteria
- E03-C1: Published test vectors pass for the chosen encryption, key derivation, hash and signature functions.
- E03-C2: The chosen libraries pass the license check and build on macOS, Linux and Windows.
- E03-C3 [manual]: You accepted the decision record (pure Rust, or a recorded exception).

## Out of scope
- SSH libraries (why: Phase 2)

## Notes
Design 3.6, 3.17; K53, A14.
