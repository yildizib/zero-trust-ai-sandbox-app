---
id: T05
epic: E05
title: Detect values by field name and keyword
status: created
issue:
branch:
pr:
---
## Goal
Passwords in configuration files and sentences are masked.

## Acceptance criteria
- E05-C15: The value of `password=`, `secret:`, `token` and `api_key` is masked in .env, YAML and JSON; the field name stays.
- E05-C16: The password inside a connection address is masked.
- E05-C17: The value after a keyword such as 'şifre', 'parola', 'password' or 'pin' is masked in Turkish and English fixtures.

## Out of scope
- Other languages (why: the first version has two)

## Notes
K131.
