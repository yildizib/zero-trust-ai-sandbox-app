# 0003. Single network egress through the core proxy

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K47, K54

## Context

Exfiltration and bypass of policy are easiest through uncontrolled network access by plugins or helper processes.

## Decision

The core proxy is the only network egress for the core and all helper processes, including vendor and local Ollama calls. It cannot be disabled and stays closed on failure. Content inspection happens in the core (not the proxy), because SSH terminates in our own plugin and plaintext passes through the core; the push guard compares outgoing ref updates with the approved call.

## Alternatives considered

- Per-plugin network access: harder to audit, easier to bypass.

## Consequences

- One place to enforce allow-lists, attach credentials and log.
- Everything network-related must be built on the proxy, including SSH streams.
- Tested with bypass-attempt cases in the adversarial suite.
