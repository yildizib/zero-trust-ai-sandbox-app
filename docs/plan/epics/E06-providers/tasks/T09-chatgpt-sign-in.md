---
id: T09
epic: E06
title: Sign in with ChatGPT
status: created
issue:
branch:
pr:
---
## Goal
The user connects the ChatGPT plan without an API key.

## Acceptance criteria
- E06-C30: The sign-in opens in the system browser; a callback with a wrong or used state is refused.
- E06-C31: The callback listener accepts connections only on 127.0.0.1, only while a sign-in is running, and closes after the first valid callback or 5 minutes.
- E06-C32: An ID token with a wrong signature, issuer, audience, nonce or expiry is refused.
- E06-C33: The tokens are stored only in the vault, are added to requests by the proxy, and appear in no event, log or webview message.
- E06-C34: An expired access token is renewed without the user; the new tokens replace the old ones together or not at all.
- E06-C35: When the user did not allow plan usage, no model request is sent with this connection and the app says why.
- E06-C36: Disconnecting removes the tokens from the vault.

## Out of scope
- Claude sign-in (why: Anthropic does not allow it, see the epic)
- Several ChatGPT accounts at once (why: one is enough for M1)

## Notes
Official flow for open-source and locally hosted apps: https://developers.openai.com/siwc (checked 2026-12-20); a paid or remotely hosted app needs OpenAI's approval. Check the terms again when starting. The flow needs a loopback callback, so the design rule 'no listening port' gets this one exception.
