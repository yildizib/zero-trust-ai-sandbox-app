---
id: T06
epic: E12
title: Embed the model runner
status: created
issue:
branch:
pr:
---
## Goal
The app has its own local model and does not need Ollama.

## Acceptance criteria
- E12-C25: The contract tests of T02 pass for the embedded runner.
- E12-C26: The runner is a process of its own; a connection attempt from it and reading a file other than the model file both fail.
- E12-C27: When the runner crashes the app keeps running, reports the failure and starts it again.
- E12-C28: The model is unloaded after a set idle time and its memory is free again.
- E12-C29: The full QA builds the runner for macOS, Linux and Windows.
- E12-C30 [manual]: You accepted the decision record: llama.cpp or a Rust equivalent, chosen by measuring speed, memory, build effort and results on the test set of T01.
- E12-C41: A release build uses the embedded runner for this service and works on a computer without Ollama.

## Out of scope
- Using the GPU on Linux and Windows (why: macOS first)

## Notes
The external Ollama app serves this service only during development, until this task is done. As a chat provider Ollama stays (E06). llama.cpp would replace K18 (pure Rust, Candle) and needs a recorded exception under K53.
