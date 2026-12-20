---
title: Project plan from the design document and wireframes
status: planned        # open | planned | dropped
epics: E01, E02, E03, E04, E05, E06, E07, E08, E09, E10, E11, E12
---
## Question
How do we cut the design (`zero_trust_ai_sandbox.md`, v36) and the wireframes (`wireframes/`) into epics that one person and one agent can finish and prove one at a time?

## What we know
- The design fixes the phase order (K107): 0 core, 1 basics, 2 developer, 3 sub-agents, 4 connections, 5 scheduled jobs, 6 mobile. Distribution and platform expansion are separate tracks.
- K130: a thin end-to-end slice comes first; interfaces are frozen on top of it, not before.
- K108: fields that later phases need are reserved in the data structures in Phase 0.
- Kit limits: an epic has 5-10 sub-tasks and takes at most 1-2 weeks; each criterion needs a test that carries its ID.
- No plugin with outside effects is safe before Phase 0 is complete. Phase 0 ends with a multi-vendor chat without real tools.
- Not read in detail for this sketch: design sections 3.9-3.12 (git, SSH, work environments, web and mail). They concern Phase 2 and later.

## Ideas
- Option A, build module by module (vault, then policy, then proxy ...): each part is complete, but nothing runs end to end for a long time and interfaces are guessed.
- Option B, thin slice first, then harden each module behind its interface: follows K130 and shows interface mistakes early. The slice is not safe for real data. **Chosen.**
- Plan depth: criteria for all of Phase 0 now, or only for the next two epics. **Chosen: all of Phase 0.** The slice may change interfaces, so E02-T07 includes a review of the later criteria.
- Order after the slice: design order (policy first), or what secure chat needs first. **Chosen: secure chat first**, so the app can be used with the user's own API keys after E08, before any tool exists.

## Open questions
Decided by the user on 2026-12-20:
- [x] Plan depth: all Phase 0 epics in full detail.
- [x] A20, hardware key protection: start without the Apple developer membership, with password and recovery slots. The app states the weaker protection openly; the Touch ID / Secure Enclave slot is added later.
- [x] A10, app name: provisional name `zero-trust-ai-sandbox` for the package identifier and data folder. A later change affects the data folder.
- [x] Target outside the allow list: ask, as in design 3.3; `deny` only for the invariants in 3.1. The project settings wireframe shows `deny` and is outdated on this point.
- [x] First use: secure chat.
- [x] CI: a pull request fails only when it completes a sub-task with an untested criterion, or when the quick layer fails. Full builds for macOS, Linux and Windows run once per epic, on the developer's Mac if possible.
- [x] Locks: the idle time can be set from 5 to 60 minutes (default 15), the vault time with a running session from 2 to 24 hours (default 2). Extends K28.
- [x] Work continues while the user is away: no idle sleep on mains power while a session runs; an approval request waits while the screen is locked instead of expiring after 10 minutes (differs from design 3.1).
- [x] Backup stays in Phase 1, also the simple encrypted copy; from M1 until then conversations have no second copy.
- [x] E-mail and phone can be masked per project by rules (E05-T10, part of M1).
- [x] Local model (E12) right after M1: masks names and addresses and later serves memory. The external Ollama app during development, then an embedded runner (llama.cpp or a Rust equivalent), with models from Hugging Face chosen by machine size. This may change K18 (pure Rust) and changes the "no model-based detector for now" of design 3.4.
- [x] A new project asks whether remote providers are allowed; there is no silent default.
- [x] ChatGPT sign-in (A25) is part of E06 and M1. It needs a short-lived callback listener on 127.0.0.1, an exception to "no listening port" in the design. The user also wanted Claude sign-in; Anthropic does not permit it without approval, so Claude stays with the API key until there is one.
- [x] At the hard limit the conversation is summarised automatically by default.
- [x] Plain text files can be attached in M1 (E08-T09); images and PDF wait for Phase 1.
- [x] R2 to a listed target runs by default without a question, after 30 seconds in the outbox in which the user can cancel it.
- [x] Spending limits are part of M1 (E06-T08): 2 USD per conversation and 20 USD per month by default, adjustable.
- [x] A21: T0 and T1 in Phase 0, T2 and T3 in Phase 1, as in the table in design 2.14 (proposed, no objection).

Answered by measurements inside Phase 0: A14 (E03-T01, cryptography part), A23 (E07-T06, values reviewed in E11-T09), A24 (E07-T04). Not needed for Phase 0: A4-A9, A11-A13, A15-A19, A22, A26.

## Sketch
### Phase 0: core
The epic and task files in `docs/plan/epics/` are the source; this is the overview.

**Part A, to milestone M1 (secure chat):**
- **E01 Foundation:** An empty but enforced skeleton: module borders, quality checks and the desktop shell exist before any feature does.
- **E02 Thin slice:** One user message travels through every layer and back: model, tool call, policy decision, event log, window. The interfaces are frozen on top of it.
- **E03 Vault:** Secrets live in an encrypted file and can be used but never read by the rest of the app.
- **E04 Encrypted storage and audit log:** Conversations survive a restart, encrypted per project, and every security event leaves a trace.
- **E05 Filters and detectors:** Nothing sensitive reaches a model, a log or the disk unnoticed.
- **E06 Proxy and model providers:** Real providers can be used: the key stays in the vault and every connection is checked.
- **E07 Context builder:** What the model sees is built the same way every time, can be shown to the user, and fits the model.
- **E08 Chat application:** Milestone M1: the app is used every day for secure chat with the user's own API keys, without tools.

**Between M1 and the tools:**
- **E12 Local model:** A small model on the user's own computer masks names and addresses and does small chores. It can add protection but never remove it.

**Part B, ready for tools:**
- **E09 Policy and approval:** Every tool call gets a predictable, explained decision, and only the user can approve.
- **E10 Orchestrator:** Tool calls run reliably: no step can be skipped, limits hold and a crash causes no repeated action. The core is ready for plugins.
- **E11 Control screens and Phase 0 acceptance:** The user can see and control everything the core does, and Phase 0 is proven as a whole.

Order: E01 to E08, E12, then E09 to E11. From E02 on the app runs, with local Ollama and test data only. Real API keys are used from the end of E06, real conversations from M1 (end of E08). Until then, and until E09 and E10 are done, no tool exists in a release build. There is no backup before Phase 1.

Wireframe parts that are not in Phase 0: the setup steps "backup folder" and "restore from backup" (backup is Phase 1), categories, tags, bookmarks, files, memory, search, statistics and review screens. They are left out of the Phase 0 UI, not shown as disabled.

### Phase 1: basics (epics only)
Plugin host and process isolation; files plugin with work copies and internal git; tasks and memory; storage, artifacts and document extractor; catalog, bookmarks and conversation operations; search, archive and statistics; token savings T2 and T3; backup and recovery; import and export.

### Later (phases only)
- Phase 2: git remote and GitHub, search and web, SSH, external then managed work environments, code intelligence (T4).
- Phase 3: sub-agents and quarantine reader. Phase 4: mail, social, drive. Phase 5: scheduled jobs. Phase 6: mobile companion.
- Independent tracks: distribution preparation, platform expansion.

## Outcome
Planned on 2026-12-20 as E01 to E12 (Phase 0). Phase 1 is planned when Phase 0 closes (E11-T09).
