---
id: T10
epic: E06
title: Write the adapter for ChatGPT plan usage
status: created
issue:
branch:
pr:
---
## Goal
Questions are answered from the ChatGPT plan through the Responses API.

## Acceptance criteria
- E06-C37: The provider contract tests pass with recorded Responses streams.
- E06-C38: Every request asks the provider not to store it, and contains no provider-side tool and no field this flow does not support.
- E06-C39: Usage is shown as plan usage and not as an API cost.
- E06-C40: At the plan limit the session pauses and shows the limit; the app never switches to a paid API key on its own.
- E06-C41 [manual]: A real question is answered with your own ChatGPT plan.

## Out of scope
- The Codex app-server as a bridge (why: the direct way is simpler and keeps tools in our core)

## Notes
Design A25 limits subscription access to chat; tools are decided again in E10. The data class treats this connection as a remote provider.
