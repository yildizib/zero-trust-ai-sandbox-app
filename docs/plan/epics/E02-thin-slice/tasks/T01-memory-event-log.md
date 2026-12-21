---
id: T01
epic: E02
title: Write the event log in memory
status: completed
issue: 106
branch: feature/106/memory-event-log
pr: 107
---
## Goal
Everything that happens in a session is an ordered, append-only list.

## Acceptance criteria
- E02-C1: Events of a session get gapless, increasing sequence numbers.
- E02-C2: There is no operation that changes or removes an event.
- E02-C3: A reader that asks for events after number N gets exactly the later ones, in order.

## Out of scope
- Persistence (why: E04)

## Notes
Design 2.10, 2.15.
