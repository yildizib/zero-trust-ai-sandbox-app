## What

<!-- Short summary. Title format: `type(scope): summary (#issue)` -->

Closes #<task issue>
Plan: E<nn>-T<nn>   <!-- or: Plan: none (bug fix, chore, plan edit, release, hotfix) -->

## How tested

<!-- Real results: scripts/check.sh, test counts, CI run. No invented output. -->

## Security impact

<!-- Invariants touched (docs/architecture/principles.md). What can a malicious model, plugin or document do with this change? -->

## Checklist

- [ ] Issue linked (`Closes #...`), title starts with the plan ID `[E02-T01]` where applicable; branch is `feature/<issue>/<slug>`
- [ ] `scripts/check.sh` passes locally (format, lint incl. unused imports, build, tests, plan-check, privacy scan) and CI is green
- [ ] Tests added or updated (failure paths; regression test for bug fixes)
- [ ] Invariants in `docs/architecture/principles.md` still hold; architectural change has an ADR
- [ ] Docs updated; `CHANGELOG.md` `Unreleased` entry added
- [ ] Plan task PR only: plan bookkeeping commit made after opening this PR: task file status, issue, branch and pr set, epic status updated if needed, `scripts/plan-check.sh --write-roadmap` run
- [ ] Epic acceptance PR only: also `Closes #<epic issue>`
- [ ] No private data (paths, emails, secrets, hostnames) in the diff, description or logs (docs/SECURITY.md)
- [ ] Commits made with `scripts/ai-commit.sh` for AI work; PR labeled `ai-authored` if AI-authored
