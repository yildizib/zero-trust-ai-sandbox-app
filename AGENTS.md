# AGENTS.md

Guidance for AI coding agents. Keep this file short; the details live in the linked documents. Read the ones relevant to your task before acting.

## Project

Zero Trust AI Sandbox App: a vendor-neutral, security-first desktop AI application (Tauri 2, Rust core, TypeScript + React UI). The model is untrusted; the core decides, executes through plugins, filters and audits. **Status: design phase, no source code yet.**

## Where things are

| Need | Read |
| --- | --- |
| Architecture, invariants, decisions (ADRs) | [docs/architecture/](docs/architecture/README.md), start with [principles.md](docs/architecture/principles.md) |
| Project plan, epics, tasks, evidence | [docs/plan/](docs/plan/PLAN.md) |
| Issue, branch, worktree, PR, release, cleanup process | [docs/WORKFLOW.md](docs/WORKFLOW.md) |
| Naming, style, language-specific coding rules | [docs/CODING.md](docs/CODING.md) |
| Tests, lint, CI gates, Definition of Done | [docs/QA-STANDARDS.md](docs/QA-STANDARDS.md) |
| Vulnerability handling, **private-data rules** | [docs/SECURITY.md](docs/SECURITY.md) |
| Original brainstorm (Turkish, frozen) and wireframes | [docs/brainstorm/](docs/brainstorm/) |

"Karar" (decision) items in the brainstorm are agreed; "öneri" (proposal) items and open decisions (A-numbers) are not. If a decision must change, write an ADR; do not edit the brainstorm.

## Hard rules

1. **Respect the invariants** in [principles.md](docs/architecture/principles.md) (model never sees secrets, every action through the policy engine, single proxy egress, commands only in work environments, fail closed). Never weaken one without an ADR and maintainer approval.
2. **No private data, ever:** no passwords/keys/tokens, personal information or local machine paths in any file, commit, issue or PR. Rules and controls: [SECURITY.md](docs/SECURITY.md#private-data-must-never-be-in-the-repository).
3. **Every change starts from a GitHub issue** and follows [WORKFLOW.md](docs/WORKFLOW.md): one work issue = one branch = one worktree = one PR into `develop` (epic issues are tracking only).
4. **Commit only with `scripts/ai-commit.sh`**, passing your own model id: `scripts/ai-commit.sh -m "feat(scope): summary (#<issue>)" --model <your-model-id>`. It runs `scripts/check.sh` (format, lint incl. unused imports, build, tests, plan-check, privacy scan) first and records you as `AI-<model>` author. Never use plain `git commit`, `--no-verify`, `Co-Authored-By`, or set author variables yourself. Details: WORKFLOW 4.3.1 and 4.3.2.
5. **Never weaken, skip or delete a test or lint to get green**, and never claim tests pass without running them ([QA-STANDARDS.md](docs/QA-STANDARDS.md) section 7).
6. **Task artifacts are disposable:** scratch files only in `.task-tmp/` or `${TMPDIR:-/tmp}/zt-task-<id>/`; Docker resources labeled `zt.task=<id>`. After merge and issue close run `scripts/cleanup-task.sh <id>` (dry run first). No global prunes. WORKFLOW 4.3.3 and 4.8.
7. **You run assigned tasks end to end:** create issues, worktree, commit (`ai-commit.sh`), push, open the PR, wait for checks, **merge when every required check is green and nothing is on the merge-hold list**, close issues, clean up, report. Max 3 fix rounds on red checks, then stop. **Merge hold** (ask the user in chat first): changes to your own guardrails (AGENTS.md, WORKFLOW, SECURITY, QA-STANDARDS, scripts, `.github/`), T-Sec code, principles/ADRs, plan scope, security defaults. **Explicit instruction every time:** releases, tags, `main`, hotfixes, repo settings, deleting things you did not create for the task, force-push, `--admin`. Never start unassigned work. Full rules: WORKFLOW 7. Never merge red builds, never use admin overrides, never force-push `develop`/`main`.
8. **Plan bookkeeping is part of every sub-task PR:** after opening the PR, add a "plan bookkeeping" commit: tick the sub-task in `docs/plan/epics/<ID>-<slug>/TASKS.md`, add the `EVIDENCE.md` section (PR number as key, real scrubbed results, no merge SHA), update the epic row if its status changes. Titles start with the plan ID (`[P0-03.2]`); PRs that are not plan sub-tasks (bug fixes, chores, plan edits) say `Plan: none` and skip this. IDs are never reused. `scripts/plan-check.sh` must pass. Rules: [docs/plan/PLAN.md](docs/plan/PLAN.md) section 4, WORKFLOW 1.1.
9. **Security findings stay private:** never describe an unfixed vulnerability in public issues, PRs, commits or changelogs; stop and tell the maintainer.

## Single-agent rule (mandatory)

Work is always done by **one agent at a time**. Do not spawn or use sub-agents, parallel agents, forks, workflows, background agents or multi-agent orchestration of any kind, and do not start extra sessions for pieces of a task. Do the work yourself, sequentially, in the task's worktree. If a task seems to call for parallelism, say so and let the user decide; never start it on your own. This applies even where a tool or skill offers it.

## Conventions

- Code, identifiers, comments, commit messages and new technical docs: English. Design brainstorm: Turkish. README is bilingual; keep both halves in sync.
- Don't invent features beyond the docs. If something is ambiguous or blocked by an open decision, ask the user.
- Act within the authority and limits of rule 7 and WORKFLOW 7; when in doubt, stop and ask.
