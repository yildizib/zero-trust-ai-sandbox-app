# Status

Last updated: 2026-12-20

## Active work
Epic: none   Sub-task: none   Issue: #66   Branch: feature/66/init-devflow

## Where we left off
Devflow kit 0.8.0 is installed and the git hooks are active. The project profile is filled in. The old CI workflow was removed because it called a script that no longer exists. There is no code yet, so `.devflow/qa.conf` and `docs/coding-standards.md` are still unfilled.

## Next step
Decide the CI workflow (quick layer plus plan audit on pull requests), then fill `qa.conf` and the coding standards once the first code exists.

## Open problems and blockers
- No CI workflow yet.
- GitHub: `develop` must be the default branch; branch protection for `main` and `develop` is not confirmed.

## Watch out
- The earlier plan and decision records were removed from the tree on purpose; do not restore them.

## Last QA status
Quick layer: not configured
Last full QA: none   Running in background: none

## Recent decisions
- 2026-12-20: no migration of the old plan; only devflow init.
- 2026-12-20: removed `.github/workflows/ci.yml`.
