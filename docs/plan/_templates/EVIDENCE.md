# <ID> Evidence

Record of what was actually done: one `##` section per merged sub-task, added in the PR that completes it. Keyed by **PR number**. Merge commit hashes are deliberately not stored (squash merges rewrite history and `develop` is protected, so they cannot be backfilled); look them up with `gh pr view <n> --json mergeCommit` or in the report from `scripts/plan-report.sh`. The PR number is known only after the PR is opened, so it is added in the "plan bookkeeping" commit made right after opening the PR (WORKFLOW 1.1).

Only real, scrubbed results: no invented output, no private data or local paths ([SECURITY.md](../../../SECURITY.md)).

Each section heading must start with the sub-task ID, exactly as in TASKS.md (checked by `scripts/plan-check.sh`).

## <ID>.1 <title>

- **Issue / PR:** #<n> / #<n>  ·  **Date:** YYYY-MM-DD  ·  **Author:** AI-<model> | human
- **Summary:** what was done, in a few lines.
- **Changes:** main modules/files, interfaces added or changed.
- **Verification:** commands run and real results (`scripts/check.sh` result, test counts, CI run link), adversarial/property/fuzz tests added.
- **Security notes:** invariants touched and how they are tested; anything deliberately deferred.
- **Deviations from plan:** none | what changed and why (link ADR if architectural).
- **Follow-ups:** issues opened for leftovers.
