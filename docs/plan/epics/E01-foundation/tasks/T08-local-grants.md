---
id: T08
epic: E01
title: Add local devflow grants
status: completed
issue: 92
branch: feature/92/local-devflow-grants
pr: 93
---
## Goal
The agent may push a feature branch and edit or close what it opened itself without a question, while `main`, `develop` and `gh-pages` stay closed to direct commits and pushes under every grant.

## Acceptance criteria
- E01-C34: With the `push` grant, `git push` of exactly one unprotected branch to `origin` passes without a question; force push, delete, tags, another remote and more than one ref stay blocked or asked.
- E01-C35: With the `pr-close` grant, `gh pr close` passes only for an open, unmerged PR into `develop` that this session opened; otherwise the guard asks.
- E01-C36: With the `pr-edit` grant, `gh pr edit` (title, body) and `gh pr comment` pass only for a PR that this session opened and never change the base; otherwise the guard asks.
- E01-C37: With the `issue-edit` grant, `gh issue edit` (title, body) and `gh issue comment` pass only for an issue that this session opened; otherwise the guard asks.
- E01-C38: A commit or push to `main`, `develop` or `gh-pages` is blocked by the guard and by the git hooks whatever is granted; tags, releases and the merge of a PR that changes the agent's own rules stay as before.
- E01-C39: `grants.py` lists the four new permissions with their descriptions and still refuses `grant` and `revoke` without a terminal.

## Out of scope
- Global settings, `~/.claude`, the installed skill and the kit repository (why: local to this project).
- A new rule in `.claude/settings.json` (why: the ask list belongs to `grants.py`; the user runs `grant` and `revoke`).
- Merging a PR that changes `.github/`, `.claude/`, `.devflow/` or `AGENTS.md` (why: the user's decision).

## Notes
Not part of the first plan: added on 2026-12-20 at the user's request. The patches and the reasons are in `docs/devflow-local-patches.md`. The behaviour without a grant is Claude Code's own ask rule in `.claude/settings.json`; the guard tests cover what the guard decides (the push question and the proofs).
