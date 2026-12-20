---
id: T08
epic: E06
title: Record usage and cost, and limit spending
status: created
issue:
branch:
pr:
---
## Goal
The user knows what each conversation costs.

## Acceptance criteria
- E06-C26: Input, output, cache and thinking tokens of every call are stored in its event.
- E06-C27: Session and project totals equal the sum of the calls.
- E06-C28: The cost follows the price table; local models cost zero; an unknown model shows no cost instead of zero.
- E06-C42: Before a request that would pass the limit of 2 USD per conversation or 20 USD per calendar month, the session pauses and asks; nothing is sent until the user agrees.
- E06-C43: Both limits can be changed; local models and ChatGPT plan usage do not count.
- E06-C44: For a model without a known price the user is told that the limits cannot protect, before the first request.

## Out of scope
- Statistics screen (why: Phase 1)

## Notes
The cost before a request is an estimate from its size and the output limit. The app sees only its own requests; the provider's own limit stays the hard one. Amounts decided 2026-12-20.
Design 2.17, 2.20; K46.
