---
id: T02
epic: E06
title: Limit and record requests
status: created
issue:
branch:
pr:
---
## Goal
No connection runs without bounds or without a trace.

## Acceptance criteria
- E06-C6: Size, rate and time limits stop a request with a clear error.
- E06-C7: Every request leaves an audit record with caller, domain, method, path, size and result, without content.
- E06-C8: Outgoing content passes the filter before it is sent.

## Out of scope
- User interface for limits (why: E11)

## Notes
Design 3.7.
