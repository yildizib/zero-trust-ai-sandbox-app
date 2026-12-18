# Project Plan

> Status: **Phase 0 planned (epic level, first epic broken down); Phases 1 and 2 are titles only.** Items marked (proposal) await the maintainer's confirmation in review. Do not invent dates, estimates or scope that are not agreed.

Related: [TASKS.md](TASKS.md) (epic table), [../architecture/](../architecture/README.md), [../WORKFLOW.md](../WORKFLOW.md), [../QA-STANDARDS.md](../QA-STANDARDS.md), brainstorm [roadmap](../brainstorm/zero_trust_ai_sandbox.md) (part 4) and open decisions (part 5).

## 1. Goal and scope

- **Goal:** the first usable version is the end of Phase 0 (release `v0.1.0`): a macOS desktop app in which a chat session with a model adapter (fake or real) runs every tool call through the nine-step pipeline (schema validation, scope, policy, credential injection by the vault, execution through the single proxy, output filtering, audit) with a fake plugin, stored in the encrypted event log, with the UI on top in Turkish and English. It proves the security architecture end to end; real plugins start in Phase 1.
- **First target:** macOS desktop; Windows and Linux later (K12). No full mobile client (K9).
- **In scope for the first release (`v0.1.0`):** the Phase 0 list of the brainstorm (part 4): vault, policy engine, proxy, audit log, filters and detectors, encrypted event log, two model adapters (OpenAI-compatible and Anthropic, Ollama for local), instruction layers, the thin end-to-end slice, module map with ports and dependency check, registries and lifecycle hooks, context builder skeleton with token telemetry and thresholds, UI skeleton (TR/EN), first-run setup, notifications.
- **Out of scope for `v0.1.0`:** real plugins (Phase 1 onward), sub-agents, connections (mail, social, drive, production SSH), scheduled jobs, mobile companion, OAuth or subscription model paths (A25 stays off; API key path only), Windows and Linux releases, distribution readiness (signing, notarization, updater, legal review).

## 2. Phases

From the brainstorm roadmap (K107). Scope per phase is the brainstorm's; this table tracks planning state.

| Phase | Name | Scope (short) | Planning state | Epics |
| --- | --- | --- | --- | --- |
| 0 | Core | Vault, policy engine, proxy, audit log, filters, encrypted storage, two model adapters, thin end-to-end slice | epics defined, P0-01 broken down | P0-01 to P0-13 |
| 1 | Foundation | files, tasks, memory, local git, Storage/Artifacts, extractor, archive, search, stats, backup | epic titles only | P1-01 to P1-09 (titles) |
| 2 | Developer | git-remote, github, search, web, SSH infra, `env` plugin (external, then managed Linux) | epic titles only | P2-01 to P2-06 (titles) |
| 3 | Sub-agents | sub-sessions, quarantine reader | not started | - |
| 4 | Connections | ssh (production), mail, social, drive | not started | - |
| 5 | Scheduled jobs | triggers, unattended runs, pending-approvals inbox | not started | - |
| 6 | Mobile companion | notifications, remote approval | not started | - |

Parallel tracks (K107): distribution readiness (signing, notarization, updater, legal review, independent audit) and platform expansion (Windows, Linux).

## 3. Milestones

Each milestone is a set of epics with an observable outcome. Only the last one ends with a release (the GitHub milestone `v0.1.0` carries its epics); the earlier ones are checkpoints (proposal).

| Milestone | Epics | Observable outcome |
| --- | --- | --- |
| M1 Skeleton | P0-02 | Workspace builds and is tested in CI (Rust and TS stages); the dependency-direction check fails on a forbidden import |
| M2 Thin slice | P0-13, P0-03 | User message, model call, one tool call, policy decision, event record and display in the UI work end to end with a fake model and a fake plugin; the interfaces are then frozen on it |
| M3 Secure core | P0-04, P0-01, P0-05, P0-06, P0-08, P0-07 | Encrypted event log, vault, policy engine, proxy with adapters, and the full nine-step pipeline replace the fakes; each passes its tier tests |
| M4 Real session | P0-09, P0-10 | A session with a real model adapter runs on the real core; token and cache telemetry is recorded |
| **v0.1.0** | P0-11, P0-12 | Full UI skeleton with first-run and approval screen; adversarial suite baseline green; release per WORKFLOW section 5 |

No dates or estimates are set.

**Execution order and why:**

1. **P0-02** first: until it exists CI does not build or test any code.
2. **P0-13** before **P0-03**: K130 requires the thin slice first and interfaces frozen on top of it. The slice uses fakes only, so it needs no real secret and no network, and nothing in it is shipped before the real core replaces the fakes.
3. **P0-04**: the base for everything that persists.
4. **P0-01** remaining trials (A20 and the cryptography half of A14), then **P0-05**: these decisions gate the vault, not the work before it.
5. **P0-06**, then **P0-08** (takes credentials from the vault through `AuthInjector`), then **P0-07** (combines vault, policy and proxy into the nine steps).
6. **P0-09** (golden corpus first; A23 and A24 are measured against a real adapter), **P0-10**, **P0-11**, **P0-12**.

The brainstorm lists all trials as "before starting". Those that do not gate Phase 0 (A9, A11, A13, SSH half of A14) run instead as the first sub-task of the epic that needs them, so their results are current when used.

## 4. Planning rules

- **Rolling-wave planning:** only the phase being started is broken down into sub-tasks. Later phases stay at epic-title level (row in TASKS.md with folder `-`) until their turn.
- **Two levels:**
  - **Epic** (main task): a coherent piece of the plan. Planning ID `P<phase>-<nn>` (for example `P0-03`), a row in [TASKS.md](TASKS.md), a GitHub **epic issue** (a tracking record: it has no branch or PR), and a folder `epics/<ID>-<slug>/` with `PLAN.md`, `TASKS.md`, `EVIDENCE.md` (from `_templates/`).
  - **Sub-task** (`<ID>.<n>`, for example `P0-03.2`): the unit of work. Each has its own GitHub issue, branch, worktree and small PR into `develop` (WORKFLOW). Epics are never delivered as one big PR.
- **IDs:**
  - The planning ID is independent from GitHub numbers; issue numbers are recorded next to it. Branches are named from the issue number (`feature/<issue>-<slug>`).
  - IDs are **never reused or renumbered**. A sub-task discovered later gets the next free number; a split creates new numbers; a cancelled one stays in the list as dropped (`[~]`) with a reason.
  - The folder slug never changes after creation, even if the title does.
  - Issue and PR titles start with the plan ID: `[P0-03.2] Title`.
- **Status model** (docs record merged reality only; in-flight state lives in GitHub):
  - Epic row: `todo` (no sub-task merged), `in-progress` (at least one merged), `done` (all sub-tasks merged or dropped, including the final **Epic acceptance** sub-task), `dropped`.
  - There is no `blocked` status. Blockers go into the **Blocked by** column (A-numbers, ADRs, other IDs). An epic whose design depends on an open decision (A-number) is not started until a `Proposed` ADR is accepted. Exception: the trial that answers the question may be the epic's first sub-task; nothing else in that epic starts before the ADR is accepted.
  - Sub-task: `[ ]` open, `[x]` merged, `[~]` dropped.
  - `plan-check` enforces consistency between row status and sub-task marks; `plan-report` verifies the marks against GitHub and git history (merged PR, merge commit, closed issue, green CI) and writes a local HTML report (WORKFLOW 1.1).
- **Risk tier per sub-task** (QA-STANDARDS section 2). The epic row shows the highest tier among its sub-tasks.
- **Every epic names:** goal, acceptance criteria, dependencies, blocking open decisions (A-numbers) and related ADRs. Its last sub-task is **Epic acceptance** (verify the acceptance criteria, complete EVIDENCE, close the epic).
- **Bookkeeping per sub-task PR** (WORKFLOW 1.1): tick the sub-task in the epic `TASKS.md`, add the `EVIDENCE.md` entry, update the epic row if its status changes.
- **Source of truth:** `epics/<ID>/TASKS.md` for sub-task state, `TASKS.md` for epic state, GitHub issues for the work in flight, `EVIDENCE.md` for what was actually done. `scripts/plan-check.sh` (run by `scripts/check.sh` and CI) fails the commit when they disagree.

## 5. Risks

| Risk | Source | Mitigation |
| --- | --- | --- |
| Secure Enclave and biometrics may not work with the project's own certificate (A20) | brainstorm | Trial P0-01.2 before P0-05; the key protector stays behind an interface; fall back to a weaker key protection with an ADR and a clear UI statement |
| Tiny model quality, speed or license (A9) | brainstorm | Trial as the first sub-task of P1-03; Phase 0 does not depend on it |
| Pure-Rust git and SSH maturity (A13, A14) | brainstorm | Trials as the first sub-task of P1-04 (git) and P2-03 (SSH); recorded exception under ADR 0005 if needed |
| Managed sandbox technology and network handling (A5, A16) | brainstorm | Decided before Phase 2 epics P2-04 and P2-05 start |
| Legal review before distribution (A19) | brainstorm | Distribution track, before the first outside user |
| Phase 0 is large for a single agent working sequentially (proposal) | planning | Small PRs, thin slice early, milestones as checkpoints, scope kept to the brainstorm list |
| Security-critical code written by an AI (proposal) | planning | T-Sec rules in QA-STANDARDS, merge hold on T-Sec code, adversarial tests, maintainer review of every T-Sec diff |

## 6. Open decisions that gate planning

See brainstorm part 5 (A4–A26). Decide or schedule trials before the epics that depend on them.

| A-number | Topic | Decided or tried in | Needed by |
| --- | --- | --- | --- |
| A20 | Secure Enclave, signing and hardware protection | P0-01.2 | P0-05 |
| A9 | Tiny model selection | P1-03, first sub-task | P1-03 |
| A14 (crypto) | Cryptography and TLS libraries | P0-01.8 | P0-05, P0-08 |
| A13 | Git library | P1-04, first sub-task | P1-04, P2-01 |
| A14 (SSH) | SSH library | P2-03, first sub-task | P2-03 |
| A11 | Document extractor libraries | P1-06, first sub-task | P1-06 |
| A21 | Placement of the token phases | maintainer, before P0-09 | P0-09 |
| A23, A24 | Thresholds, thinking blocks and cache | measured inside P0-09 and P0-10 | P0-10 |
| A25 | Subscription model access | stays off; API key path only | P0-08 |
| A10 | Application name | before P0-11 (maintainer) | P0-11 |
| A5, A16, A17, A18 | Managed sandbox, network, image, limits | before Phase 2 | P2-04, P2-05 |
| A15 | Search service | before Phase 2 | P2-02 |
| A19 | Legal review | distribution track | first outside distribution |
| A4, A6, A7, A8, A12, A22, A26 | Merge UX, author email, tainted source list, outbox time, PDF viewer, closing-call thresholds, environment agent | scheduled when their epic starts | later epics |

## 7. Change log of this plan

| Date | Change |
| --- | --- |
| 2026-12-18 | Skeleton created |
| 2026-12-18 | Planning model hardened: no merge SHA, derived status, ID rules, plan-check |
| 2026-12-18 | Phase 0 planned: goal, scope, milestones, risks, A-number mapping, epics P0-01 to P0-12, Phase 1 and 2 title rows, P0-01 broken down (maintainer decisions: first target is the end of Phase 0, trials first) |
| 2026-12-18 | Phase 0 reordered: P0-02 first, new P0-13 thin slice before the interfaces (K130), missing dependencies added, trials that do not gate Phase 0 (A9, A11, A13, SSH half of A14) and the golden corpus moved to the epics that need them, P0-01.8 added (replaces the "trials first" decision) |
