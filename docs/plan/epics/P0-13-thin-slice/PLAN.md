# P0-13 Thin end-to-end slice with fakes

- Phase: 0  ·  Highest tier: T-Core (tier is set per sub-task)
- Epic issue: #28 (tracking only, no branch)  ·  Status: todo
- Depends on: P0-02  ·  Blocked by: none
- Related: brainstorm K130, K36, K37, K104, 2.4, 2.12, 2.13, 3.13; ADR 0001, 0002

## Goal

After this epic a user can type a message in a Tauri window, a fake model answers with one tool call, a fake plugin runs it through the fixed nine-step pipeline, a policy decision is recorded as an event, and the chat shows the result as a folded tool card. Everything behind the ports is fake (no secrets, no network, no storage encryption); the point is to find the right shape of the interfaces before P0-03 freezes the common contracts (K130).

## Scope

In scope:
- Provisional common types and the common model message format, sanity-checked against recorded OpenAI-compatible and Anthropic sample streams (K36).
- Fake model, fake plugin, fixed-answer policy, in-memory event log, all behind ports.
- Session loop and the nine-step tool-call pipeline skeleton; every step a separate ring, order fixed.
- Tauri shell with a minimal command list, event channel with sequence numbers and reconnect, generated TypeScript types.
- Minimal chat UI with tool cards; Turkish and English text resources from the first screen (K104).
- End-to-end test suite for the slice and a written list of interface lessons for P0-03.

Out of scope:
- Real vault, policy engine, storage, proxy, filters (their own epics).
- Real model adapters and any network access (P0-08).
- UI beyond the slice (P0-11).

## Design notes

- The slice is throwaway behavior on top of lasting structure: packages, port names, the pipeline shape and the UI channel are meant to survive; fakes are replaced epic by epic.
- Packages for session and toolcall are created here (modules of one orchestrator package, K130); the dependency check of P0-02 applies from the first commit.
- The fakes live in test-support code that release builds must not link (QA 3.7).
- No interface is frozen here. Lessons are written down in EVIDENCE and used by P0-03.

## Acceptance criteria

- [ ] A scripted scenario runs through the UI: message, fake tool call allowed, fake tool call denied, both visible as events and as cards.
- [ ] The pipeline steps run in the fixed order; a test fails if a step is skipped or reordered.
- [ ] Recorded sample streams of both provider families map into the common message format without loss of the fields the core needs.
- [ ] Reconnecting the UI with the last sequence number replays missing events exactly once.
- [ ] UI text comes from resource files in Turkish and English; no hardcoded strings.
- [ ] Dependency check and CI gates stay green.
- [ ] A list of interface lessons for P0-03 is in EVIDENCE.md.

## Security and quality

- Invariants 2 and 7 (every action through policy, fixed pipeline) are exercised with fakes; 6 (UI has no vault or filesystem access) through the Tauri command list. Risks: the slice grows into the product (scope kept to one tool call and two decisions); fakes linked into a release (feature flag and build check).
- Required tests per QA-STANDARDS: stated per sub-task.

## Sub-task breakdown

See [TASKS.md](TASKS.md). Changes to the breakdown are made there; the last sub-task is always **Epic acceptance**.
