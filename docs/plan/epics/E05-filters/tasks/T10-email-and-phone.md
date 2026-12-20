---
id: T10
epic: E05
title: Mask e-mail and phone per project
status: created
issue:
branch:
pr:
---
## Goal
A project can keep e-mail addresses and phone numbers away from the provider.

## Acceptance criteria
- E05-C32: E-mail and phone masking can be switched on separately per project; both are off by default.
- E05-C33: When switched on, the values in the fixture list (Turkish and international phone formats) are masked in all four crossing points.
- E05-C34: Dates, amounts and IP addresses in the fixture list are not masked as phone numbers.
- E05-C35: A change of the setting is an event and applies to new messages only.

## Out of scope
- Names and addresses (why: rules cannot find them; E12)

## Notes
Decided 2026-12-20; extends K70. Rules only, no model.
