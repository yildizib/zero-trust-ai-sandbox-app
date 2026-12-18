# Project Plan

> Status: **skeleton, to be completed in the planning session.** Sections marked `TBD` are filled together with the maintainer. Do not invent dates, estimates or scope that are not agreed.

Related: [TASKS.md](TASKS.md) (epic table), [../architecture/](../architecture/README.md), [../WORKFLOW.md](../WORKFLOW.md), [../QA-STANDARDS.md](../QA-STANDARDS.md), brainstorm [roadmap](../brainstorm/zero_trust_ai_sandbox.md) (part 4) and open decisions (part 5).

## 1. Goal and scope

- **Goal:** TBD (one paragraph: what the first usable version is for whom).
- **First target:** macOS desktop; Windows and Linux later (K12). No full mobile client (K9).
- **In scope for the first release:** TBD
- **Out of scope:** TBD

## 2. Phases

From the brainstorm roadmap (K107). Scope per phase is the brainstorm's; this table tracks planning state.

| Phase | Name | Scope (short) | Planning state | Epics |
| --- | --- | --- | --- | --- |
| 0 | Core | Vault, policy engine, proxy, audit log, filters, encrypted storage, two model adapters, thin end-to-end slice | to be broken down first | TBD |
| 1 | Foundation | files, tasks, memory, local git, Storage/Artifacts, extractor, archive, search, stats, backup | epic titles only | TBD |
| 2 | Developer | git-remote, github, search, web, SSH infra, `env` plugin (external, then managed Linux) | epic titles only | TBD |
| 3 | Sub-agents | sub-sessions, quarantine reader | not started | TBD |
| 4 | Connections | ssh (production), mail, social, drive | not started | TBD |
| 5 | Scheduled jobs | triggers, unattended runs, pending-approvals inbox | not started | TBD |
| 6 | Mobile companion | notifications, remote approval | not started | TBD |

Parallel tracks (K107): distribution readiness (signing, notarization, updater, legal review, independent audit) and platform expansion (Windows, Linux).

## 3. Milestones

TBD. Each milestone is a set of epics with an observable outcome (for example "thin slice runs end to end with fake model and fake plugin"). A plan milestone ends with a release: the GitHub milestone carries the release version (`v0.x.0`), and epics are assigned to it.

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
  - There is no `blocked` status. Blockers go into the **Blocked by** column (A-numbers, ADRs, other IDs). An epic whose design depends on an open decision (A-number) is not started until a `Proposed` ADR is accepted.
  - Sub-task: `[ ]` open, `[x]` merged, `[~]` dropped.
  - `plan-check` enforces consistency between row status and sub-task marks; `plan-report` verifies the marks against GitHub and git history (merged PR, merge commit, closed issue, green CI) and writes a local HTML report (WORKFLOW 1.1).
- **Risk tier per sub-task** (QA-STANDARDS section 2). The epic row shows the highest tier among its sub-tasks.
- **Every epic names:** goal, acceptance criteria, dependencies, blocking open decisions (A-numbers) and related ADRs. Its last sub-task is **Epic acceptance** (verify the acceptance criteria, complete EVIDENCE, close the epic).
- **Bookkeeping per sub-task PR** (WORKFLOW 1.1): tick the sub-task in the epic `TASKS.md`, add the `EVIDENCE.md` entry, update the epic row if its status changes.
- **Source of truth:** `epics/<ID>/TASKS.md` for sub-task state, `TASKS.md` for epic state, GitHub issues for the work in flight, `EVIDENCE.md` for what was actually done. `scripts/plan-check.sh` (run by `scripts/check.sh` and CI) fails the commit when they disagree.

## 5. Risks

TBD (initial candidates from the brainstorm: Touch ID / Secure Enclave with own certificate (A20), tiny model selection (A9), pure-Rust git and SSH maturity (A13, A14), managed sandbox technology (A5), legal review (A19)).

## 6. Open decisions that gate planning

See brainstorm part 5 (A4–A26). Decide or schedule trials before the epics that depend on them. TBD: mapping of A-numbers to epics.

## 7. Change log of this plan

| Date | Change |
| --- | --- |
| 2026-12-18 | Skeleton created |
| 2026-12-18 | Planning model hardened: no merge SHA, derived status, ID rules, plan-check |
