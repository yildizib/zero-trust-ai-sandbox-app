# 0002. Untrusted model, mandatory policy engine, fail closed

- Status: Accepted
- Date: 2026-12-18
- Brainstorm reference: K3, K22, K23

## Context

Models can be manipulated by content they read (prompt injection). The system must limit the damage a manipulated model can do without constantly interrupting the user.

## Decision

The model is untrusted and only declares intents. Every action passes the policy engine (default deny) with five outcomes: allow, route via outbox, ask, ask with strong approval, deny. Rules are rule-based and automatic, written in our own simple declarative matcher (no off-the-shelf authorization language). Project rules may relax R2 to automatic but never R3. All error paths deny.

## Alternatives considered

- Asking the user for every action: unusable and trains users to click through.
- Using an existing authorization language: more surface and less fit for tainted-session logic.

## Consequences

- Strong, auditable boundary; the policy engine is a T-Sec component with the highest test bar (property, adversarial, fuzz).
- We own and maintain the rule language and matcher.
- Allow-lists on free text are the security boundary, deny-lists are not.
