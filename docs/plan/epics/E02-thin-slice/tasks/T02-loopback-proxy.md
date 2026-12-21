---
id: T02
epic: E02
title: Write the proxy with one allowed target
status: completed
issue: 108
branch: feature/108/loopback-proxy
pr: 109
---
## Goal
The only way out of the core leads to the configured local Ollama address.

## Acceptance criteria
- E02-C4: A request to the configured local address and port succeeds.
- E02-C5: A request to any other address or port is refused before a connection is opened.
- E02-C6: When the proxy is not running, a model call fails; there is no direct path.

## Out of scope
- TLS, DNS and credentials (why: E06)

## Notes
Design 3.7; K47.
