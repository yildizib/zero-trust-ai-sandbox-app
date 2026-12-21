---
id: T07
epic: E02
title: Review and freeze the interfaces
status: completed
issue: 118
branch: feature/118/freeze-interfaces
pr: 119
---
## Goal
The interfaces that held in the slice become the contract for the next epics.

## Acceptance criteria
- E02-C22: One end-to-end test runs message, model (recorded), tool call, decision, event log and event stream.
- E02-C23: Contract tests exist for the event log, proxy, provider, policy and tool ports and pass for both the fake and the real side.
- E02-C24 [manual]: You accepted the decision record that lists the frozen interfaces and the changes the slice caused.

## Out of scope
- Freezing ports the slice does not use (why: nothing has proven them)

## Notes
K130. Review the criteria of E03 and later here and correct them where the slice showed they are wrong.
