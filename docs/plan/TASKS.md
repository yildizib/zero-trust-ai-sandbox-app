# Epics (main tasks)

One row per epic, **one line per row** (fewer merge conflicts). Sub-task detail lives in `epics/<ID>-<slug>/TASKS.md`. Rules and ID policy: [PLAN.md](PLAN.md) section 4. Consistency is checked by `scripts/plan-check.sh`.

**Status** (merged reality only): `todo` (no sub-task merged) · `in-progress` (at least one merged) · `done` (all merged or dropped, incl. Epic acceptance) · `dropped`. There is no `blocked` status; use the **Blocked by** column.

**Tier** = highest risk tier among the epic's sub-tasks ([QA-STANDARDS](../QA-STANDARDS.md) section 2): `T-Sec`, `T-Core`, `T-Plugin`, `T-UI`, `T-Docs`.

**Folder** = `epics/<ID>-<slug>/`, or `-` while the epic is only a title (no breakdown yet; status must be `todo`).

Phase 0, 1 and 2 rows are listed in **execution order** (one agent, one epic at a time), not in ID order; **Depends on** holds the hard dependencies. Why this order: [PLAN.md](PLAN.md) section 3.

| ID | Title | Phase | Tier | Epic issue | Status | Depends on | Blocked by (A / ADR / ID) | Folder |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| P0-02 | Workspace, module map, dependency check, CI Rust/TS stages | 0 | T-Core | #7 | todo | - | - | epics/P0-02-workspace/ |
| P0-01 | Trials: close the open decisions that gate Phase 0 | 0 | T-Sec | #6 | in-progress | - | - | epics/P0-01-trials/ |
| P0-13 | Thin end-to-end slice with fakes (K130) | 0 | T-Core | #28 | todo | P0-02 | - | epics/P0-13-thin-slice/ |
| P0-03 | Common contracts: ids, event envelope, reserved places, registries and hooks | 0 | T-Sec | #8 | todo | P0-13 | - | epics/P0-03-contracts/ |
| P0-05 | Vault and key protection | 0 | T-Sec | #10 | todo | P0-01, P0-03 | A10 (provisional app id), A14 (crypto), A20 (hardware step only) | - |
| P0-04 | Encrypted storage, append-only event log and audit log | 0 | T-Sec | #9 | todo | P0-03, P0-05 | A14 (crypto) | - |
| P0-14 | Filters, detectors and decoy secrets | 0 | T-Sec | #31 | todo | P0-04, P0-05 | - | - |
| P0-08 | Network proxy and model adapters | 0 | T-Sec | #13 | todo | P0-03, P0-05, P0-14 | A14 (crypto) | - |
| P0-09 | Context builder skeleton, golden corpus, token telemetry, thresholds | 0 | T-Core | #14 | todo | P0-04, P0-08 | A21 | - |
| P0-10 | Session orchestrator, project registry and instruction layers (chat mode on the real core) | 0 | T-Core | #15 | todo | P0-08, P0-09, P0-14 | - | - |
| P0-06 | Policy engine and grants store | 0 | T-Sec | #11 | todo | P0-03 | - | - |
| P0-15 | Plugin host and process isolation | 0 | T-Sec | #32 | todo | P0-01, P0-08 | - | - |
| P0-07 | Tool-call pipeline: nine steps, approval window, outbox | 0 | T-Sec | #12 | todo | P0-04, P0-05, P0-06, P0-10, P0-14, P0-15 | A8 | - |
| P0-11 | UI skeleton, first-run, notifications | 0 | T-UI | #16 | todo | P0-07 | A10 | - |
| P0-12 | Phase 0 acceptance and release v0.1.0 | 0 | T-Docs | #17 | todo | P0-11 | - | - |
| P1-09 | Plugin output contract, handles, output.expand, observation masking, pinned constraints, session close call (split at breakdown: contract first, rest after memory) | 1 | - | - | todo | P0-12 | A7 | - |
| P1-04 | Local git and per-project inner git with session working dirs | 1 | - | - | todo | P1-09 | A13 | - |
| P1-01 | Files plugin | 1 | - | - | todo | P1-04 | - | - |
| P1-02 | Tasks plugin and side panel data | 1 | - | - | todo | P1-09 | - | - |
| P1-08 | Backup, recovery, import and export (backup first: real conversations exist after v0.1.0) | 1 | - | - | todo | P0-12 | - | - |
| P1-05 | Storage and Artifacts | 1 | - | - | todo | P1-09 | - | - |
| P1-03 | Memory (with tiny model) | 1 | - | - | todo | P1-02 | A9 | - |
| P1-06 | Document extractor, classification and bookmarks | 1 | - | - | todo | P1-05 | A11 | - |
| P1-07 | Conversation operations, archive, search and usage statistics | 1 | - | - | todo | P1-03 | - | - |
| P2-01 | git-remote (HTTPS) and github plugins | 2 | - | - | todo | P1-04 | A13 | - |
| P2-03 | SSH infrastructure | 2 | - | - | todo | P1-09 | A14 (SSH) | - |
| P2-04 | Work environments: external environment and env plugin | 2 | - | - | todo | P2-03 | A18 | - |
| P2-02 | search and web plugins | 2 | - | - | todo | P1-09 | A15 | - |
| P2-06 | Symbol-based reading and repo map | 2 | - | - | todo | P1-01 | - | - |
| P2-05 | Managed Linux work environment | 2 | - | - | todo | P2-04 | A5, A16, A17, A18 | - |

<!-- Example row (added after the planning session):
| P0-01 | Workspace, CI and quality gates | 0 | T-Docs | #12 | todo | - | - | epics/P0-01-workspace-ci/ |
-->

Phase 1 and 2 rows are titles only (proposal derived from the brainstorm roadmap); they get epic issues, IDs of sub-tasks and folders when their phase is started (rolling wave, PLAN.md section 4).
