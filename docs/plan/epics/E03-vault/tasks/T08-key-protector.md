---
id: T08
epic: E03
title: Add the key protector interface
status: completed
issue: 136
branch: feature/136/key-protector
pr: 137
---
## Goal
Hardware protection can be added later without touching the vault.

## Acceptance criteria
- E03-C29: The vault works with password and recovery slots when no hardware protector exists.
- E03-C30: The app reports the missing hardware protection; it never claims it.
- E03-C31: A test protector can be added and removed as a third slot without changing the other slots.

## Out of scope
- The macOS implementation (why: needs the Apple developer membership)

## Notes
Design 2.24, 3.6; A20.
Why without the Apple membership at first (user's decision, 2026-12-20): Touch ID and Secure Enclave most likely need an identity issued by Apple, which comes with the paid membership; this is not tested yet. Joining early would cost money before there is a usable app. Until the hardware slot exists, the strength of the password decides how well a stolen data folder is protected. Look at it again before the app is given to anyone else, or when the user joins the Apple program.
