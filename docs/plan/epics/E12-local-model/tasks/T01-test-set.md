---
id: T01
epic: E12
title: Build the labelled test set
status: created
issue:
branch:
pr:
---
## Goal
Every model and prompt is judged on the same texts, not on impressions.

## Acceptance criteria
- E12-C1: The set has Turkish and English texts with the exact values to find, and texts without any, including common words that are also names.
- E12-C2: Tuning texts and held-out texts are separate; a test fails when a text is in both.
- E12-C3: The report lists hits, misses, false alarms and time per model and prompt.
- E12-C4 [manual]: You agree with the minimum hit rate and the maximum share of false alarms, set after the first measurement.

## Out of scope
- Real conversations as test data (why: private)

## Notes
Invented data only. A first trial with `gemma4:e2b` (10 texts, 2026-12-20): 4 of 13 values with a simple prompt, 13 of 13 with examples written after seeing the first result, so that number is not a forecast.
