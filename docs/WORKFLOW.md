# WORKFLOW

Development workflow for this repository: issue-driven, git-flow style branching, one git worktree per issue, PR into `develop`, build must pass before merge, full cleanup after merge.

Tools: `git` and the GitHub CLI (`gh`). Authenticate once with `gh auth login`.

## 1. Overview

```
gh issue create  ->  worktree + branch (named by issue id)  ->  work + commits
      ->  PR to develop  ->  build/CI green  ->  merge  ->  close issue  ->  cleanup
```

Rules in one list:

1. No work without an issue. The issue number drives the branch name and worktree name.
2. One work issue = one branch = one worktree = one PR. (Exception: **epic issues** are tracking records; they have no branch or PR, see 1.1.)
3. Every `feature/*` branch (any issue type) opens a PR **into `develop`**. Exception: while a `release/*` branch is active, stabilization fixes branch from it and open their PR into it (5.4). `main` only receives `release/*` and `hotfix/*` (see 5 and 6).
4. A PR is merged only when the build is green. Red build: fix on the same branch.
5. After merge: issue closed, remote branch, local branch and worktree all removed.
6. Never push directly to `develop` or `main`. Never force-push them.

## 1.1 Planning layer (epics and tasks, devflow kit layout)

The plan lives in `plan/` (kit layout, see [plan/README.md](../plan/README.md) and [docs/workflow/planning-and-tracking.md](workflow/planning-and-tracking.md)); GitHub issues mirror it. The project-level plan (goal, scope, milestones, risks, open decisions) is [project-plan.md](project-plan.md); the generated epic table is [plan/ROADMAP.md](../plan/ROADMAP.md). Summary:

- **Epic** = main task, ID `E<nn>` (Phase 0: `E01`-`E15`, Phase 1: `E101`-`E109`, Phase 2: `E201`-`E206`), folder `plan/epics/E02-<slug>/` with `epic.md`, and an **epic issue**. The epic issue only tracks; it has no branch, worktree or PR. The original labels (`P0-02`) stay in the `legacy_id` field and in `ROADMAP.md`.
- **Task** `T<nn>` inside the epic (`E02-T01`) = the unit of work from sections 4.1-4.8: file `plan/epics/E02-<slug>/tasks/T01-<slug>.md`, its own issue, branch, worktree and small PR into `develop`. Epics are never delivered as one big PR. The last task of every epic is **Epic acceptance**.
- **Acceptance criteria** are written in the task file as `E02-C1: ...` (unique per epic). A criterion that tests cannot prove is marked `[manual]`. The proving test carries the ID in its name or a comment (`# proves: E02-C1`).
- Issue and PR titles start with the plan ID: `[E02-T01] Title`; epic issues `[E02] Title`. Branches are `feature/<issue>/<slug>` (named from the issue number, not from the plan ID).
- Only the phase being started is broken down into tasks (rolling wave); later epics are a title and a goal in `epic.md`.
- **Not every PR is a plan task.** Bug fixes, chores, plan edits (issue titled `[PLAN] ...`), release and hotfix work have no plan ID: their PR says `Plan: none` and skips the bookkeeping below. A bug in already merged plan work is a `fix` issue that links the epic; it does not reopen the task.
- IDs are never reused or renumbered. A task discovered later gets the next free `T` number; a dropped task is noted in the epic file.

**Bookkeeping in every task PR** (the PR is not ready to merge without it):

1. Open the PR (4.4). The PR number now exists.
2. Make one more commit on the same branch, "plan bookkeeping" (via `scripts/ai-commit.sh` for AI work): in the task file set `status: completed`, `issue`, `branch` and `pr`; set the epic `status` in `epic.md` (`created` to `in_progress` with the first task started, `completed` only through the epic gate); regenerate the table with `scripts/plan-check.sh --write-roadmap`.
3. `scripts/check.sh` runs `scripts/plan-check.sh` (structure, roadmap, links) and `scripts/verify.py audit --strict` (criteria, branch names, evidence rules); either fails the commit.
4. **Verification report (local, needs `gh`):** `scripts/plan-report.sh` compares the plan with GitHub and git history and writes `reports/plan-report.html` (git-ignored). For every completed task it checks that the PR is merged into `develop`, its merge commit is in `origin/develop`, the title starts with the plan ID, the task issue is closed, CI was green, the PR touched the task file, and the `ai-authored` label matches the `AI-Model` trailers. It also finds merged plan PRs that no task records, finished tasks whose worktree, branch or temp dir is still there, and lists the merged `Plan: none` PRs. Run it before the Epic acceptance PR and quote its summary line in the PR; exit code 1 means a FAIL finding must be fixed (`--offline` skips the GitHub checks). It is a check, not a gate, and never writes to GitHub or git.

**Epic gate (kit):** when the last task is merged, the quick layer and contract test must be green, then `scripts/full_qa.sh --freeze E02` runs the full QA on a frozen copy and `python3 scripts/verify.py close E02` asks for the `[manual]` criteria and sets the epic to `completed` (details: [docs/qa/epic-qa-gate.md](qa/epic-qa-gate.md)). Closing the epic issue on GitHub is a normal PR step (`Closes #<epic issue>` in the Epic acceptance PR). Epics closed before the kit existed live in `plan/archive/`.

**Closing:** a task PR says `Closes #<task issue>`. The **Epic acceptance** PR says `Closes #<task issue>, Closes #<epic issue>`. After merge, cleanup (4.8) applies to the task branch; the epic issue has nothing to clean up.

**Getting started with a plan (order matters):**

1. An issue `[PLAN] ...` and a `docs/` or `plan/` PR create or change the plan files: epic folders, task files (issue numbers still empty).
2. After that PR is merged, the agent creates the epic issues and the issues of the tasks that are about to start (7.1). A PR that changes the plan's goals, scope or phases is on merge hold until the maintainer agrees in chat (7.3).
3. A second small PR writes the new issue numbers into the plan files. From here on, tasks follow the normal flow.
4. Later phases repeat 1-3 when their turn comes.

## 2. Branches

| Branch | Purpose | Created from | Merges into |
| --- | --- | --- | --- |
| `main` | Released, stable code. Tagged per release. | n/a | n/a |
| `develop` | Integration branch. Always buildable. | `main` | `main` (via `release/*`) |
| `feature/<id>/<slug>` | All normal work: feature, fix, chore, docs (the issue label tells the type; release-stabilization fixes branch from and into the active `release/*`) | `develop` | `develop` |
| `release/v<X.Y.Z>` | Release stabilization (no new features) | `develop` | `main` (tagged) and `develop` |
| `hotfix/<id>/<slug>` | Urgent fix of a released version | `main` | `main` (tagged) and `develop` |

`<id>` is the GitHub issue number, `<slug>` is a short kebab-case summary. Example: `feature/42/vault-master-key`. The git hooks and the Claude Code guard reject other names (`scripts/hooks/`, `.claude/settings.json`).

Commit messages follow Conventional Commits (`feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`) and reference the issue, e.g. `feat(vault): derive master key (#42)`.

## 3. One-time bootstrap

The repository has no commits yet. The maintainer does this once, by hand (the single exception to the AI-commit rule: `scripts/ai-commit.sh` refuses to commit on `main`/`develop`; run `scripts/check.sh` first):

```bash
git add -A && git commit -m "chore: initial project documents"
git branch -M main
gh repo create zero-trust-ai-sandbox-app --private --source=. --remote=origin --push
git switch -c develop && git push -u origin develop
```

Then in GitHub:

- Set `develop` as the **default branch** (Settings > Branches). This makes PRs target it by default and makes `Closes #id` keyword auto-close work on merge.
- Protect `develop` and `main`: require pull request, require the build status check, block force-push and deletion, no direct pushes.
- Enable "Automatically delete head branches" (backup for the cleanup step).
- Enable **private vulnerability reporting** and Dependabot/secret scanning alerts (Settings > Code security). `docs/SECURITY.md` relies on private reporting (GitHub detects a security policy in the root, `.github/` or `docs/`).
- Add a CI workflow (`.github/workflows/ci.yml`) that runs on `pull_request` to `develop` and `main`. It is the "build" referred to below; creating it is the first chore issue. **Until it exists** branch protection requires a PR only (no status check can be required yet), every PR states the real `scripts/check.sh` result, and the maintainer merges. Rule 4 is then satisfied by that local check; once CI exists, protection adds the required checks and this exception ends.
- Private vulnerability reporting is available on public repositories (private repositories need GitHub Advanced Security). While the repository is private, reports go to the maintainer directly; enable the feature when the repository becomes public.

Labels to create: `epic`, `feature`, `fix`, `chore`, `docs`, `release`, `hotfix`, `blocker`, `ai-authored`, `security`, `phase-0` ... `phase-6`, `blocked`.

## 4. Step by step

Replace `42` and the slug with your own. All commands are run from the main checkout unless stated.

### 4.1 Open the issue

```bash
gh issue create --title "[P0-03.2] Vault: derive master key" --body-file <file> --label feature,phase-0
```

Use the issue templates in `.github/ISSUE_TEMPLATE/` (epic, sub-task, bug). The title starts with the plan ID. Issue body should have: context (link the design doc K/A number), scope, acceptance criteria, and security notes if an invariant in `docs/architecture/principles.md` is touched. Note the number `gh` prints (here `42`).

### 4.2 Create branch and worktree

```bash
git fetch origin
git worktree add -b feature/42/vault-master-key .worktrees/42-vault-master-key origin/develop
cd .worktrees/42-vault-master-key
```

- Worktrees live in `.worktrees/` (git-ignored). Directory name: `<id>-<slug>`.
- Always branch from the fresh `origin/develop`.
- Do all work inside the worktree. Do not switch branches in the main checkout.
- Optionally link the branch to the issue: `gh issue develop 42 --name feature/42/vault-master-key` (run before creating the branch manually, or skip this and rely on the PR body).

### 4.3 Work and commit

Small, focused commits. Run build and tests locally before pushing.

**Commits made by an AI agent always go through `scripts/ai-commit.sh`** (see 4.3.1). Commits you make yourself use plain `git commit`. Push early:

```bash
git push -u origin feature/42/vault-master-key
```

Keep the branch current with `develop` by rebasing (`git fetch origin && git rebase origin/develop`), then `git push --force-with-lease` (allowed on your own feature branch only).

#### 4.3.1 AI commits (`scripts/ai-commit.sh`)

Goal: AI work is easy to trace, while all commits still count on the maintainer's GitHub account and the maintainer's git setup is never changed.

| Field | Value |
| --- | --- |
| Author name | `AI-<model>`, e.g. `AI-claude-sonnet-5-5` |
| Author email | The maintainer's own `git config user.email` (so GitHub attributes it to the account) |
| Committer | The maintainer's normal identity |
| Trailers | `AI-Model`, `AI-Thinking`, `AI-Agent` |
| Thinking values | `none`, `low`, `medium`, `high`, `xhigh`, `max`, `unknown` (kept in the trailer, not in the name) |

How it works:

1. The agent stages files (`git add <files>`), then runs:
   ```bash
   scripts/ai-commit.sh -m "feat(vault): derive master key (#42)" --model <model-id>
   ```
   Detected automatically: thinking level (from `AI_THINKING`, else `CLAUDE_EFFORT` which Claude Code sets, else `unknown`) and agent (`AI_AGENT`, else `claude-code`). The model id cannot be seen from a shell, so the agent passes `--model` with its own id, or the maintainer exports `AI_MODEL` once for the session. Explicit flags (`--thinking`, `--agent`) override detection. Extra `git commit` args go after `--`.
2. The script sets the AI author identity through environment variables **for that single `git commit` process only**, adds the trailers, commits, and exits. No git config is read-modified or written, so the very next commit (yours, or a plain `git commit`) is made as you. Nothing to switch back.
3. The script refuses to run on `main`/`develop`, on a detached HEAD, with nothing staged, without a model id, or with an invalid thinking level.

Tracing AI work:

```bash
git log --author='^AI-'                        # all AI commits
git log --grep='^AI-Model: claude-sonnet'      # by model
git log --format='%h %an | %s'                 # model visible per commit (thinking is in the trailer)
```

Rules:

- Agents never call plain `git commit` (no `-a`, no `--amend` of AI commits by hand, no `GIT_AUTHOR_*` set manually). Always the script. Amending or rebasing your own branch keeps the original author; do not rewrite authors.
- Pull requests opened by an AI get the `ai-authored` label (create it with the other labels in section 3).
- **Squash merge keeps only the PR opener as author**, so the AI author would be lost in `develop`. When merging, put the trailers into the squash message:
  ```bash
  gh pr merge <pr-number> --squash --delete-branch \
    --subject "feat(vault): derive master key (#42)" \
    --body $'AI-Model: <model-id>\nAI-Thinking: <level>\nAI-Agent: claude-code'
  ```
  Use the values from the PR's commits (`git log origin/develop..HEAD --format=%B | grep '^AI-'`). If several models contributed, list one `AI-Model` line per model.
- Never hardcode your email, or any private value, in the script, docs or issues (see the private-data rules in [SECURITY.md](SECURITY.md)).

#### 4.3.2 Pre-commit quality gate (`scripts/check.sh`)

Nothing is committed unless this passes. It runs from the repository root and executes every stage whose toolchain exists in the repo (stages for a missing `Cargo.toml` / `package.json` are skipped with a note):

| Stage | Rust | TypeScript |
| --- | --- | --- |
| Format | `cargo fmt --all -- --check` | `npm run format:check` |
| Lint, incl. **unused imports, unused variables, dead code** | `cargo clippy --workspace --all-targets -- -D warnings` (warnings are errors) | `npm run lint` (ESLint with `no-unused-vars` / unused-imports rules as errors) |
| Type check | (part of build) | `npm run typecheck` |
| **Builds cleanly, no warnings** | `cargo build --workspace --all-targets` | `npm run build` |
| **Tests** | `cargo test --workspace` | `npm test` |
| Plan consistency (`scripts/plan-check.sh`) | plan/ IDs, status, roadmap, links, kit audit | same |
| Privacy scan of the staged diff | local paths, consumer-provider emails, private keys | same |

Rules:

- AI commits: `scripts/ai-commit.sh` runs `check.sh` itself and aborts the commit on failure. Fix, re-stage, retry.
- Human commits: enable the optional hook once per clone with `git config core.hooksPath scripts/hooks`, or run `scripts/check.sh` by hand.
- Never use `--no-verify`, never disable or loosen a lint/test to pass, never leave `#[allow(unused)]` / `eslint-disable` without a written reason next to it.
- The same checks run in CI (see `docs/QA-STANDARDS.md` section 4); local success does not replace CI.
- When the first Rust/TS code lands, the package scripts (`format:check`, `lint`, `typecheck`, `build`, `test`) are part of that first issue.

#### 4.3.3 Task scratch and Docker conventions

So that cleanup (4.8) can remove everything a task created, every task follows these rules:

- Temporary files live in `.task-tmp/` inside the task worktree (git-ignored) or in `${TMPDIR:-/tmp}/zt-task-<id>/`. Nowhere else.
- Every Docker container, image, volume and network created for the task carries the label `zt.task=<id>` (`--label zt.task=<id>`; in compose files use `labels:` and `name: zt-<id>`). Images are tagged `zt-<id>-<name>`.
- Never reuse or modify resources that do not carry the task's label. Shared base images pulled from a registry are not task resources and are not removed.

### 4.4 Open the PR into develop

```bash
gh pr create --base develop --title "feat(vault): derive master key (#42)" \
  --body "Closes #42
Plan: P0-03.2

## What
...
## How tested
...
## Security impact
..."
```

PR checklist (this is the template in `.github/PULL_REQUEST_TEMPLATE.md`):

- [ ] Issue linked (`Closes #42`)
- [ ] Build and tests green
- [ ] Invariants in `docs/architecture/principles.md` still hold; architectural change has an ADR; security-sensitive change has tests
- [ ] Docs updated if behavior or a K/A decision changed
- [ ] `CHANGELOG.md` `Unreleased` entry added
- [ ] Plan bookkeeping commit made after opening the PR (1.1): task file completed (status, issue, branch, pr), epic status and `plan/ROADMAP.md` updated if needed; `scripts/plan-check.sh` passes
- [ ] Epic acceptance PR only: also closes the epic issue

### 4.5 Wait for the build

```bash
gh pr checks <pr-number> --watch
```

- Green: continue to 4.6.
- Red: fix on the same branch, push, wait again. Do not merge red.

### 4.6 Merge into develop

```bash
gh pr merge <pr-number> --squash --delete-branch
```

- Squash keeps `develop` history one commit per issue. Squash message must keep the `(#42)` reference and, for AI-authored PRs, the AI trailers (4.3.1).
- `--delete-branch` removes the **remote** branch (and tries the local one; it may fail while the worktree still uses it, handled in 4.8).
- **Who may merge:** the agent, when all merge conditions in 7.2 hold and nothing is on the merge-hold list (7.3); otherwise the maintainer. Required reviews are not configured in branch protection (the agent and the maintainer are the same GitHub account, so self-approval is impossible); required status checks are. Never bypass protection with admin override.

### 4.7 Close the issue

If `develop` is the default branch, `Closes #42` closes it automatically on merge. Otherwise, or to be sure, always verify and close explicitly:

```bash
gh issue view 42 --json state -q .state
gh issue close 42 --comment "Merged to develop in PR #<pr-number>."
```

### 4.8 Clean up (local, remote, temp files, Docker)

Cleanup is mandatory after every merged task. It removes **everything created for that task**: worktree, local and remote branch, scratch directories, and the task's Docker containers, images, volumes and networks.

Run from the main checkout or from inside the worktree (the script operates from the main checkout):

```bash
scripts/cleanup-task.sh 42            # dry run: prints the plan, changes nothing
scripts/cleanup-task.sh 42 --yes      # executes
```

What `scripts/cleanup-task.sh <id>` does:

1. **Verifies** (via `gh`) that a PR for the task's branch is merged and issue `#<id>` is closed. If not, it refuses. (`--skip-gh-check` exists only for the case where you verified the merge yourself.)
2. Removes the worktree `.worktrees/<id>-*` including `.task-tmp/` inside it.
3. Deletes the local branch (`-D`, because squash merges are not detected as merged) and the remote branch if it still exists.
4. Removes `${TMPDIR:-/tmp}/zt-task-<id>/`.
5. Removes Docker containers, images, volumes and networks labeled `zt.task=<id>`. **Only labeled items**, never `docker system prune` or other global prunes. Skipped when Docker is not available.
6. Runs `git worktree prune` and `git fetch --prune origin`.

Then verify nothing is left:

```bash
git worktree list
git branch -a | grep -- "-42-"             # expect no output
docker ps -a --filter label=zt.task=42     # expect empty
```

If the worktree has uncommitted changes the script still removes it (the work was merged); read the dry-run plan first and rescue anything you still need. Manual equivalent, if the script cannot be used: `git worktree remove --force <path>`, `git branch -D <branch>`, `git push origin --delete <branch>`, `git fetch --prune origin`, `git worktree prune`, plus removing the scratch dir and labeled Docker resources.

## 5. Release process

Follows the standard git-flow model: a `release/*` branch is cut from `develop`, stabilized, then merged into **both** `main` (with a tag) and `develop`. `main` only ever receives merges from `release/*` and `hotfix/*`.

### 5.1 Versioning

- [Semantic Versioning 2.0.0](https://semver.org): `MAJOR.MINOR.PATCH`.
  - While the app is pre-1.0 (`0.y.z`): `MINOR` bumps may break things, `PATCH` is fixes only.
  - `1.0.0` is cut when the security guarantees in README and docs/architecture/principles.md hold for the shipped phases and the pre-distribution items in the design doc (signing, notarization, legal review, independent audit before commercial sale) are done.
- Pre-releases use SemVer suffixes: `0.3.0-rc.1`, `0.3.0-beta.1`. Tags: `v0.3.0-rc.1`.
- Tag format: annotated, always `v` + version: `v0.3.0`.
- One version number everywhere. It is bumped only on the release branch, in all of: `Cargo.toml` (workspace), `src-tauri/tauri.conf.json`, `package.json`, `CHANGELOG.md`.

### 5.2 Changelog

- `CHANGELOG.md` follows [Keep a Changelog](https://keepachangelog.com): sections `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`.
- Entries are written per PR into an `## [Unreleased]` section while developing (part of the PR checklist). On release, `Unreleased` becomes `## [X.Y.Z] - YYYY-MM-DD` and a fresh empty `Unreleased` is added.
- Anything touching a security invariant or a policy default goes under `Security`.

### 5.3 When to cut a release

- A planned milestone (for example the end of a roadmap phase) is complete, or enough finished work has accumulated on `develop`.
- `develop` is green and nothing half-done is merged in a way that blocks shipping. Incomplete epics may sit on `develop` only if their code is not wired into the product or is behind a flag; otherwise the release waits.
- Release cadence is not fixed. Each release has its own issue.

### 5.4 Steps

1. **Issue.** `gh issue create --title "Release v0.3.0" --label release` with the checklist from 5.5.
2. **Branch + worktree** from fresh `develop`:
   ```bash
   git fetch origin
   git worktree add -b release/v0.3.0 .worktrees/<release-issue>-release-v0.3.0 origin/develop
   cd .worktrees/<release-issue>-release-v0.3.0
   git push -u origin release/v0.3.0
   ```
   From now on, `develop` is open for the next cycle. Only release work happens on `release/*`.
3. **Stabilize.** Allowed on the release branch: version bump, changelog, docs, bug fixes found in testing, translation/packaging fixes. **Not allowed:** new features. Each bug fix has its own issue and a small `feature/<id>/<slug>` branch with a PR **into `release/v0.3.0`**; build must be green as usual.
4. **Version bump and changelog** as a commit on the release branch: `chore(release): v0.3.0`.
5. **Release candidate** (optional but recommended for anything user-facing): tag `v0.3.0-rc.1` on the release branch, build artifacts, test. Repeat with `rc.2` after fixes.
6. **PR to `main`:**
   ```bash
   gh pr create --base main --head release/v0.3.0 --title "Release v0.3.0" --body-file <notes>
   ```
   Required: build green, full test suite green, release checklist done. Merge with a **merge commit** (`gh pr merge <n> --merge`), not squash or rebase, so the release branch history and the tag stay meaningful. Do **not** use `--delete-branch` yet.
7. **Tag** the merge commit on `main` (annotated, signed if signing is configured):
   ```bash
   git fetch origin && git switch --detach origin/main
   git tag -a v0.3.0 -m "Release v0.3.0"     # or -s for a signed tag
   git push origin v0.3.0
   ```
8. **Back-merge to `develop`.** Second PR from the same release branch so every stabilization fix returns to `develop`:
   ```bash
   gh pr create --base develop --head release/v0.3.0 --title "Merge release v0.3.0 back into develop"
   gh pr merge <n> --merge --delete-branch
   ```
   If `develop` moved and conflicts appear, resolve them on the release branch (merge `origin/develop` into it), never by rewriting `develop`. If `develop` already bumped versions for the next cycle, keep the higher/next-cycle values.
9. **GitHub Release** from the tag with notes from `CHANGELOG.md`:
   ```bash
   gh release create v0.3.0 --title "v0.3.0" --notes-file <changelog-section> --verify-tag [artifacts...]
   ```
   Use `--prerelease` for `rc`/`beta` tags. Attach the signed, notarized macOS build and its checksums (`SHA256SUMS`). Never attach unsigned builds as a release artifact.
10. **Close and clean up:** close the release issue and its milestone, remove the worktree and local/remote branches as in 4.8 (`scripts/cleanup-task.sh <release-issue>`; worktrees are always named `<issue>-<slug>`, so the script finds them).

### 5.5 Release checklist (copy into the release issue)

- [ ] `develop` build and tests green; release branch cut from latest `develop`
- [ ] No open `blocker` issues for this milestone
- [ ] Version bumped in `Cargo.toml`, `tauri.conf.json`, `package.json`
- [ ] `CHANGELOG.md` finalized (`Security` section reviewed)
- [ ] Dependency audit clean or exceptions recorded (`cargo audit`, `cargo deny`, `npm audit`); vendored sources up to date
- [ ] Security review of changes to vault, policy engine, proxy, filters, audit log
- [ ] macOS build signed (Developer ID), hardened runtime on, notarized and stapled; Keychain/vault smoke test on the signed build
- [ ] Update channel / auto-update manifest signed and tested (when the updater exists)
- [ ] Manual smoke test on a clean machine: first-run setup, vault unlock, a policy-denied action, a policy-approved action, backup and restore
- [ ] Docs updated; architectural decisions recorded as an ADR (docs/architecture/decisions)
- [ ] PR to `main` merged, tag pushed, back-merge to `develop` merged
- [ ] GitHub Release published with artifacts and checksums
- [ ] Worktree and branches cleaned up, issue and milestone closed

### 5.6 Rules

- Never commit directly to `main` or `develop`; never force-push them or release branches after the first push.
- Never re-tag. A published tag is immutable. A bad release gets a new patch version (`v0.3.1`), the broken release is marked in the changelog and, if needed, flagged as pre-release/withdrawn on GitHub.
- Only one active `release/*` branch at a time.
- Build artifacts are produced by CI from the tag, not from a developer machine, once CI release jobs exist. Until then the signing machine and steps are recorded in the release issue.

## 6. Hotfix process

For urgent defects in a released version. Standard git-flow: branch from `main`, merge into both `main` and `develop`.

1. Issue with labels `fix` and `hotfix`, describing the affected released version. If no release exists yet there is nothing to hotfix: use the normal `fix` flow. **Vulnerabilities under embargo** (SECURITY.md) are developed in a GitHub private security advisory fork, not in a public branch or PR; the public hotfix PR/tag is created only when the fix is released.
2. Branch and worktree from `main`:
   ```bash
   git fetch origin
   git worktree add -b hotfix/43/short-slug .worktrees/43-short-slug origin/main
   ```
3. Fix with a regression test, bump the **PATCH** version (`0.3.0` to `0.3.1`) in all version files, add a `Fixed`/`Security` changelog entry.
4. PR into `main`, build green, merge with a merge commit (no `--delete-branch` yet).
5. Tag `v0.3.1` on `main`, push the tag, create the GitHub Release (as 5.4 steps 7 and 9).
6. Second PR from the same hotfix branch into `develop` (back-merge). If a `release/*` branch is active, the hotfix is merged into that release branch instead of `develop`, and reaches `develop` with the release.
7. Close the issue and clean up as in 4.8.

## 7. Agent authority and limits

The agent (single agent, see AGENTS.md) runs the whole task flow on its own for work the maintainer has assigned.

### 7.1 Authorized (no further question)

For an assigned task (an explicit plan ID or issue, or "take the next task" when the maintainer says so; the agent never starts unassigned work):

1. **Create issues** for planned work: epic issues and sub-task issues of the phase being started, with plan-ID titles, labels and the `.github` templates (issue text scrubbed of private data).
2. **Worktree, work, commits** through `scripts/ai-commit.sh`, plan bookkeeping commit.
3. **Push** the task branch and **open the PR** into `develop` (or into the active `release/*` for stabilization fixes).
4. **Wait for the checks** (`gh pr checks <n> --watch`). Red: fix on the same branch, at most **3 fix rounds**, then stop and report.
5. **Merge** (`gh pr merge <n> --squash --delete-branch` with AI trailers, 4.3.1) when the merge conditions below are all true.
6. **Close the issue(s)** (the `Closes` keywords, verified; the epic issue in the Epic acceptance PR) and **clean up** (`scripts/cleanup-task.sh <id> --yes`, only after merge and issue closed are verified).
7. **Report** to the maintainer at the end: PR link, what changed, check results, anything deferred.

### 7.2 Merge conditions (all must hold)

- Real CI exists and **every required check has passed**: none failed, pending or missing (before CI exists (section 3) the maintainer merges, not the agent).
- PR is not a draft, is mergeable and up to date with its base, has no unresolved review comments.
- `scripts/check.sh` and `scripts/plan-check.sh` passed on the final commit; plan bookkeeping is done (or `Plan: none`).
- Nothing on the **merge hold list** below.
- The diff contains no private data and nothing outside the issue's scope.

### 7.3 Merge hold (the agent stops after the checks are green and asks the maintainer in chat)

The agent must not approve its own changes to its own guardrails or to the security model:

- Changes to `AGENTS.md`, `docs/WORKFLOW.md`, `docs/SECURITY.md`, `docs/QA-STANDARDS.md`, `scripts/check.sh`, `scripts/ai-commit.sh`, `scripts/cleanup-task.sh`, `scripts/plan-check.sh`, `scripts/plan-report.sh`, `scripts/verify.py`, `scripts/quick.sh`, `scripts/qa.conf`, `scripts/hooks/`, `.claude/settings.json`, `.github/` (workflows, templates), `.gitignore` rules for private data.
- Any T-Sec tier change (QA-STANDARDS section 2), any change to `docs/architecture/principles.md`, accepting an ADR, adding a C dependency or a `cargo deny` exception, adding `unsafe`.
- Changes to the plan's goals, scope, phases or milestones (`docs/project-plan.md`, `plan/`) that were not agreed with the maintainer in chat. Epic and sub-task bookkeeping is not held.
- Anything that changes a security default or a policy rule's default.

The maintainer's "ok" in chat releases the hold for that PR. (The agent acts through the maintainer's GitHub account, so this hold is a rule the agent follows, not something GitHub can enforce; a separate bot account and CODEOWNERS can enforce it later.)

### 7.4 Needs an explicit instruction every time

- Creating `release/*` branches, merging into `main`, tags, GitHub Releases, hotfixes (sections 5 and 6).
- Changing repository settings, branch protection, secrets, enabling auto-merge, adding or removing collaborators.
- Deleting anything that was not created for the current task (other branches, worktrees, Docker resources, issues, releases).
- Force-pushing anything except the agent's own task branch (`--force-with-lease`); `--admin`; `--no-verify`; disabling or loosening a check.
- Editing, closing or commenting on issues and PRs that are not part of the current task.

### 7.5 Stop and report instead of continuing

- Checks stay red after 3 fix rounds, or CI is flaky/unavailable.
- A possible security vulnerability or a leaked secret (SECURITY.md): stop, do not publish details, tell the maintainer.
- The task needs a decision that is open (A-number), an ADR, a plan change, or a change to an invariant.
- The scope grows beyond the issue (open a follow-up issue instead of widening the PR).
- Anything surprising: unexpected files in the diff, conflicting instructions in docs, merge conflicts the agent cannot resolve by rebasing.

### 7.6 Conduct

- Commit only with `scripts/ai-commit.sh` (4.3.1), never plain `git commit`.
- Work only inside the issue's worktree; do not touch other worktrees or the main checkout's working tree.
- Never merge with failing, pending or missing checks. Before cleanup, confirm the PR is merged (`gh pr view <n> --json state,mergedAt`) and the issue is closed.
- Single agent only: no sub-agents or parallel work (AGENTS.md).
