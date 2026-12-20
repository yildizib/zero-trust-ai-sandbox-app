# 0004: Start without the Apple developer membership

- Status: accepted
- Date: 2026-12-20
- Related issue: #82

## Context
Touch ID and Secure Enclave would protect the vault key best on macOS. Keychain entries bound to them most likely need an identity issued by Apple, which comes with the paid membership. This has not been tested (A20 in the design).

## Options
1. Join before the vault is written: hardware protection from the start, but a cost before there is a usable app.
2. Start with a password and a recovery key, and add the hardware later: no cost now, but weaker protection at first.

## Decision
Option 2 (user's decision). The vault file has slots for its key: password and recovery key now, a hardware slot later (E03). The key protector sits behind an interface (E03-T08), so the later slot does not change the vault. The app says openly that hardware protection is not active (E08-C28).

## Consequences
- Until then the strength of the password decides how well a stolen data folder is protected.
- Releases to others are not signed or notarized yet; that belongs to the distribution track.
- Look at it again before the app is given to anyone else, or when the user joins the Apple program.
