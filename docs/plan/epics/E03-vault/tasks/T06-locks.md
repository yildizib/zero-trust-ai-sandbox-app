---
id: T06
epic: E03
title: Add screen lock, vault lock and keep-awake
status: completed
issue: '132'
branch: feature/'132'/locks
pr: 133
---
## Goal
An unattended computer closes itself without stopping long work at once.

## Acceptance criteria
- E03-C20: The screen lock is active after the idle time and when the computer goes to sleep.
- E03-C21: Without a running session the vault locks together with the screen.
- E03-C22: With a running session the vault locks when the set time after the screen lock is over, and the session pauses; time spent asleep counts.
- E03-C23: While only the screen is locked, starting a new session or changing a setting needs authentication.
- E03-C24: After the vault lock no key material is left in the vault's memory structures.
- E03-C32: The idle time is 15 minutes by default and can be set from 5 to 60 minutes; other values are refused and it cannot be switched off.
- E03-C33: The vault time is 2 hours by default and can be set from 2 to 24 hours; other values are refused.
- E03-C34: With the screen locked, the vault locks at once when no session is running any more or all of them only wait for the user.
- E03-C35: While a session is running on mains power, the app keeps the computer from sleeping when idle; it stops doing so when the session ends, pauses or only waits for the user, and on battery.
- E03-C36 [manual]: With the screen locked on mains power, a long answer is complete when you come back.

## Out of scope
- Touch ID (why: no membership yet)

## Notes
Closing the lid still puts a laptop to sleep. The display may turn off. Decided 2026-12-20; extends K28, which has a fixed 15 minutes and 2 hours.
Design 3.6; K28. Time is an input so that tests do not wait.
