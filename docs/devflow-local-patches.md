# Local patches of the devflow kit

This project changes some kit files on purpose. The user allowed it (2026-12-20, issue 92) as an exception to "do not edit `.devflow/`". Nothing outside this repository is changed: not the global settings, not the skill under `~/.claude`, not the kit repository.

All patches are against **kit version 0.8.0** (`.devflow/version`). `.devflow/manifest.tsv` still holds the hashes of the original kit files, so `/devflow update` sees these files as changed by the project and writes a `<file>.new` for each. Merge the new kit content by hand, keep the patches below, and re-run `cargo nextest run -p workspace-checks --test guard` (tests E01-C34 to E01-C39).

| File | What changed | Why |
|---|---|---|
| `.devflow/scripts/grants.py` | Four new permissions in `GRANTS`: `push` (`Bash(git push:*)`), `pr-close` (`Bash(gh pr close:*)`), `pr-edit` (`Bash(gh pr edit:*)`, `Bash(gh pr comment:*)`), `issue-edit` (`Bash(gh issue edit:*)`, `Bash(gh issue comment:*)`); the doc string says so. | The agent may push a feature branch and fix its own PR or issue without a question. The user runs `grant` and `revoke`; the agent never does. |
| `.devflow/scripts/hooks/claude-guard.py` | (1) `PROTECTED` has `gh-pages`. (2) `check_push` lets one push pass without a question when the `push` grant is given and the push is one branch matching the branch rule to `origin`, with no force, delete, tag, other remote or second ref; everything else is blocked or asked as before. (3) New proofs for `gh pr close`, `gh pr edit`, `gh pr comment`, `gh issue edit` and `gh issue comment`: the number must be one that this session opened, only the covered options are used (title, body, comment; never the base; no `--delete-branch`), and a closed PR must be open, unmerged and into develop. (4) The PostToolUse hook records the numbers of `gh pr create` and `gh issue create` in `<git common dir>/devflow-opened.json`, per Claude Code session. (5) `cleanup_granted()` is built on a new `granted()` helper. | The proofs need to know what this session opened. The guard still only adds questions, it never approves. A PR that changes `.github/`, `.claude/`, `.devflow/` or `AGENTS.md` is still not merged by the agent (`OWN_RULES`, unchanged). |
| `.devflow/scripts/hooks/pre-commit`, `prepare-commit-msg`, `pre-push` | `gh-pages` is protected like `main` and `develop`. | No permission opens a direct commit or push to `main`, `develop` or `gh-pages`. |
| `.devflow/scripts/hooks/pre-commit`, `privacy-scan.py` | (Earlier patch, issue 73.) `PRIVACY_SKIP_PATHS`: folders the privacy scan skips. | Was needed for `vendor/`. `vendor/` is gone (issue 88) and `qa.conf` sets the variable empty, but the patch stays until the kit offers the setting itself (task T-113). |
| `AGENTS.md` | One line under "Notes" pointing to this file. | A kit file: only a pointer is added here. |
| `.claude/settings.json` | Not edited by hand. The ask list is managed by `grants.py grant` and `revoke`, so it differs from the kit original after the user grants a step. | The agent never edits permission settings. |

## How the new permissions work

- A grant removes its ask rules from `.claude/settings.json`. Without the grant, Claude Code asks (and, for `git push`, the guard asks as well).
- With the grant the guard still asks when the proof is missing. "This session opened it" means: the PostToolUse hook saw the URL of the PR or issue in the output of `gh pr create` or `gh issue create` of the same Claude Code session. Another session, an older PR or an issue of the plan is not covered and is asked.
- Proofs: `pr-close` needs an open, unmerged PR into develop; `pr-edit` and `issue-edit` cover title, body and comments only.
- Never opened by any grant: direct commit or push to `main`, `develop`, `gh-pages`; force push; tags and releases; merging a PR that changes the agent's own rules.

## Tests

`tools/workspace-checks/tests/guard.rs` runs the guard and the git hooks in a throw-away repository (a copy of the kit scripts, its own settings, a fake `gh`): E01-C34 (push), E01-C35 (pr-close), E01-C36 (pr-edit), E01-C37 (issue-edit), E01-C38 (protected branches, hooks, closed rules), E01-C39 (`grants.py`).
