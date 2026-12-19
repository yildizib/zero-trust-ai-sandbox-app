# Project Plan

> Epic IDs: the plan now uses kit IDs (`E02`); the original `P0-02` style labels used below map one to one (see [plan/ROADMAP.md](../plan/ROADMAP.md): Phase 0 `P0-nn` is `Enn`, Phase 1 `P1-nn` is `E1nn`, Phase 2 `P2-nn` is `E2nn`; sub-task `P0-02.1` is `E02-T01`).

> Status: **Phase 0 planned (epic level, first epic broken down); Phases 1 and 2 are titles only.** Items marked (proposal) await the maintainer's confirmation in review. Do not invent dates, estimates or scope that are not agreed.

Related: [plan/ROADMAP.md](../plan/ROADMAP.md) (epic table), [architecture/](architecture/README.md), [WORKFLOW.md](WORKFLOW.md), [QA-STANDARDS.md](QA-STANDARDS.md), brainstorm [roadmap](brainstorm/zero_trust_ai_sandbox.md) (part 4) and open decisions (part 5).

## 1. Goal and scope

- **Goal:** the first usable version is the end of Phase 0 (release `v0.1.0`): a macOS desktop app in which a chat session with a model adapter (fake or real) runs every tool call through the nine-step pipeline (schema validation, scope, policy, credential injection by the vault, execution through the single proxy, output filtering, audit) with a fake plugin, stored in the encrypted event log, with the UI on top in Turkish and English. It proves the security architecture end to end; real plugins start in Phase 1.
- **First target:** macOS desktop; Windows and Linux later (K12). No full mobile client (K9).
- **In scope for the first release (`v0.1.0`):** the Phase 0 list of the brainstorm (part 4): vault, policy engine, proxy, audit log, filters and detectors, encrypted event log, two model adapters (OpenAI-compatible and Anthropic, Ollama for local), instruction layers, the thin end-to-end slice, module map with ports and dependency check, registries and lifecycle hooks, context builder skeleton with token telemetry and thresholds, UI skeleton (TR/EN), first-run setup, notifications.
- **Out of scope for `v0.1.0`:** real plugins (Phase 1 onward), sub-agents, connections (mail, social, drive, production SSH), scheduled jobs, mobile companion, OAuth or subscription model paths (A25 stays off; API key path only), Windows and Linux releases, distribution readiness (signing, notarization, updater, legal review).

## 2. Phases

From the brainstorm roadmap (K107). Scope per phase is the brainstorm's; this table tracks planning state.

| Phase | Name | Scope (short) | Planning state | Epics |
| --- | --- | --- | --- | --- |
| 0 | Core | Vault, policy engine, proxy, audit log, filters, encrypted storage, two model adapters, plugin host, thin end-to-end slice | epics defined, P0-01 broken down | P0-01 to P0-15 |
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
| M1 Skeleton | P0-02, P0-01 | Workspace builds and is tested in CI (Rust and TS stages); the dependency-direction check fails on a forbidden import; A14 (crypto), A20 and plugin isolation are decided as ADRs |
| M2 Thin slice | P0-13, P0-03 | User message, model call, one tool call, policy decision, event record and display in the UI work end to end with a fake model and a fake plugin; the common contracts are then frozen on it |
| M3 Secure foundation | P0-05, P0-04, P0-14, P0-08 | Vault, encrypted event log with audit log, filters and the single-egress proxy with the real model adapters; nothing reaches a provider unfiltered |
| M4 Safe chat | P0-09, P0-10 | A session with a real model adapter runs on the real core in chat mode (tools off, K37); token and cache telemetry is recorded; A23 and A24 measured |
| **v0.1.0** | P0-06, P0-15, P0-07, P0-11, P0-12 | Policy engine, plugin host and the nine-step pipeline replace the fakes; full UI skeleton with first-run and approval window; adversarial suite baseline green; release per WORKFLOW section 5 |

No dates or estimates are set.

**Execution order and why:**

1. **P0-02**: until it exists CI does not build or test any code.
2. **P0-01** (remaining trials: A14 crypto, A20, plugin isolation): they need the maintainer at the machine and may change the design (a missing Apple developer identity takes days), so they start early. They gate the vault and the plugin host, not the work before them.
3. **P0-13** then **P0-03**: K130 requires the thin slice first, then the contracts frozen on it. The slice uses fakes only (no secrets, no network). Only the common base (ids, event envelope, reserved places K108, registries, hooks) is frozen at P0-03; each module's own interface is frozen in its epic.
4. **P0-05** (vault) before **P0-04** (storage): the vault unwraps the project database keys (3.6). Only the hardware step waits for A20.
5. **P0-04** includes the audit log: an action must not run if its audit record cannot be written (K134), and everything after writes to it.
6. **P0-14** (filters) before **P0-08**: content must be masked before it reaches the event log or any provider (K118).
7. **P0-08**, **P0-09**, **P0-10**: real adapters, then the context builder (prefix layout cannot change later without breaking cache and replay), then the session in chat mode. Milestone: safe chat with a real model.
8. **P0-06**, **P0-15**, **P0-07**: policy engine, plugin host and the nine-step pipeline turn on tools. **P0-11** and **P0-12** close the phase.

The brainstorm lists all trials as "before starting". Those that do not gate Phase 0 (A9, A11, A13, SSH half of A14) run instead as the first sub-task of the epic that needs them, so their results are current when used.

Phase 1 and 2 rows are also listed in intended order (title level, rolling wave): the output contract first, the inner git before files (K136), backup early because real conversations exist after `v0.1.0`, SSH before the external environment. P1-09 is split when Phase 1 is broken down (new IDs, none reused).

## 4. Planning rules

The plan follows the devflow kit layout; the workflow summary and bookkeeping steps are in [WORKFLOW.md](WORKFLOW.md) section 1.1.

- **Rolling-wave planning:** only the phase being started is broken down into tasks. Later epics stay at title and goal level (`epic.md` without `tasks/`).
- **Two levels:**
  - **Epic** (main task): `E<nn>`, folder `plan/epics/E<nn>-<slug>/epic.md`, a GitHub **epic issue** (tracking record, no branch or PR). Front matter carries `status`, `issue`, `legacy_id`, `phase`, `tier`, `order`, `depends_on`, `blocked_by`.
  - **Task** `T<nn>`: file `tasks/T<nn>-<slug>.md`, its own issue, branch (`feature/<issue>/<slug>`), worktree and small PR into `develop`. Acceptance criteria carry IDs `E<nn>-C<n>` and are proven by tagged tests or answered once as `[manual]`.
- **IDs:**
  - Plan IDs are independent from GitHub numbers; issue numbers are recorded in the front matter.
  - IDs are **never reused or renumbered**. Phase 0 epics keep their number (`P0-02` is `E02`), Phase 1 epics are `E1<nn>`, Phase 2 epics `E2<nn>`; the original label stays in `legacy_id` so older ADRs, PRs and the brainstorm still resolve (see [plan/ROADMAP.md](../plan/ROADMAP.md)). Original task IDs (`P0-02.1`) map to `E02-T01`.
  - The folder slug never changes after creation, even if the title does.
  - Issue and PR titles start with the plan ID: `[E02-T01] Title`.
- **Status model:** `created`, `in_progress`, `blocked`, `completed`. The files record merged reality plus the started state; the blocker goes into `blocked_by` (A-numbers, ADRs, other IDs). An epic whose design depends on an open decision (A-number) is not started until a `Proposed` ADR is accepted. Exception: the trial that answers the question may be the epic's first task; nothing else in that epic starts before the ADR is accepted.
- **Risk tier per task** (QA-STANDARDS section 2). The epic shows the highest tier among its tasks.
- **Every epic names:** goal, acceptance criteria, dependencies, blocking open decisions (A-numbers) and related ADRs. Its last task is **Epic acceptance** (verify the criteria, run the epic gate, close the epic).
- **Source of truth:** `plan/epics/**` for plan state, `plan/ROADMAP.md` (generated) for the table, GitHub issues mirror them, `scripts/plan-check.sh` (run by `scripts/check.sh` and CI) fails the commit when they disagree.

## 5. Risks

| Risk | Source | Mitigation |
| --- | --- | --- |
| Plugin process isolation on macOS may need signing or a deprecated interface (3.7) | planning (proposal) | Trial P0-01.9 before P0-15; ADR with a fallback and its effect on invariant 4 |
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
| A20 | Secure Enclave, signing and hardware protection | P0-01.2 | P0-05 (hardware step only) |
| Plugin isolation | OS-level network and file restriction for plugin processes | P0-01.9 | P0-15 |
| A9 | Tiny model selection | P1-03, first sub-task | P1-03 |
| A14 (crypto) | Cryptography and TLS libraries | P0-01.8 | P0-05, P0-08 |
| A13 | Git library | P1-04, first sub-task | P1-04, P2-01 |
| A14 (SSH) | SSH library | P2-03, first sub-task | P2-03 |
| A11 | Document extractor libraries | P1-06, first sub-task | P1-06 |
| A21 | Placement of the token phases | maintainer, before P0-09 | P0-09 |
| A8 | Outbox time | maintainer, before P0-07 | P0-07 |
| A7 | Tainted source list | maintainer, before Phase 1 | P1-09 |
| A23, A24 | Thresholds, thinking blocks and cache | measured with a real adapter inside P0-09 and P0-10 | P0-10 |
| A25 | Subscription model access | stays off; API key path only | P0-08 |
| A10 | Application name | provisional identifier before P0-05 (Keychain entries are bound to the app identity), final name before P0-11 (maintainer) | P0-05, P0-11 |
| A5, A16, A17, A18 | Managed sandbox, network, image, limits | before Phase 2 | P2-04, P2-05 |
| A15 | Search service | before Phase 2 | P2-02 |
| A19 | Legal review | distribution track | first outside distribution |
| A4, A6, A12, A22, A26 | Merge UX, author email, PDF viewer, closing-call thresholds, environment agent | scheduled when their epic starts | later epics |

## 7. Change log of this plan

| Date | Change |
| --- | --- |
| 2026-12-18 | Skeleton created |
| 2026-12-18 | Planning model hardened: no merge SHA, derived status, ID rules, plan-check |
| 2026-12-18 | Phase 0 planned: goal, scope, milestones, risks, A-number mapping, epics P0-01 to P0-12, Phase 1 and 2 title rows, P0-01 broken down (maintainer decisions: first target is the end of Phase 0, trials first) |
| 2026-12-18 | Phase 0 reordered: P0-02 first, new P0-13 thin slice before the interfaces (K130), missing dependencies added, trials that do not gate Phase 0 (A9, A11, A13, SSH half of A14) and the golden corpus moved to the epics that need them, P0-01.8 added (replaces the "trials first" decision) |
| 2026-12-18 | Phase 0 order reviewed against the full brainstorm: vault before storage, audit log with storage, filters before adapters, plugin host and isolation trial added (P0-15, P0-01.9), filters split out (P0-14), chat mode before tools, Phase 1 and 2 rows ordered, A7, A8, A10 timing fixed |
| 2026-12-18 | P0-02 broken down into 7 sub-tasks (#35 to #41); epic folder created |
| 2026-12-18 | P0-13 and P0-03 broken down (issues #44 to #57); epic folders created |
| 2026-12-19 | Plan moved to the devflow kit layout: epics `E<nn>` and tasks `E<nn>-T<nn>` under `plan/` (original `P` labels kept in `legacy_id`), generated `plan/ROADMAP.md`, `docs/plan/` removed, project plan moved here, branches `feature/<issue>/<slug>`; old open issues closed and recreated with the new IDs |
