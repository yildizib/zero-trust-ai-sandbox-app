#!/usr/bin/env bash
# cleanup-task.sh <issue-id> [--yes] [--skip-gh-check]
# After a task's PR is merged: remove EVERYTHING that was created for that task.
#   - git worktree .worktrees/<id>-*  (and the task scratch dir inside it)
#   - local branch and remote branch of the task
#   - scratch dir  ${TMPDIR:-/tmp}/zt-task-<id>/
#   - Docker containers, images, volumes, networks labeled  zt.task=<id>
# Dry run by default: prints the plan. Add --yes to execute.
# Never runs a global prune (no `docker system prune`); only items labeled for this task.
set -euo pipefail
die() { echo "cleanup-task: $*" >&2; exit 1; }

id="${1:-}"; shift || true
[[ "$id" =~ ^[0-9]+$ ]] || die "usage: cleanup-task.sh <issue-id> [--yes] [--skip-gh-check]"
yes=0; skipgh=0
for a in "$@"; do case "$a" in --yes) yes=1;; --skip-gh-check) skipgh=1;; *) die "unknown arg $a";; esac; done

root="$(git rev-parse --show-toplevel)"
# always operate from the main checkout, never from inside the worktree being removed
main_root="$(cd "$(git rev-parse --git-common-dir)/.." && pwd)"
cd "$main_root"

wt="$(git worktree list --porcelain | awk -v id="$id" '$1=="worktree" && $2 ~ ("/.worktrees/" id "-") {print $2}' | head -n1)"
branch=""
[ -n "$wt" ] && branch="$(git -C "$wt" symbolic-ref --quiet --short HEAD || true)"
tmpdir="${TMPDIR:-/tmp}/zt-task-$id"

# Safety: task must be merged and issue closed (unless explicitly skipped)
if [ $skipgh -eq 0 ]; then
  command -v gh >/dev/null || die "gh not found (use --skip-gh-check only if you verified merge yourself)"
  if [ -n "$branch" ]; then
    merged="$(gh pr list --state merged --head "$branch" --json number -q 'length')"
    [ "${merged:-0}" -ge 1 ] || die "no merged PR found for branch '$branch'; refusing to clean up"
  fi
  state="$(gh issue view "$id" --json state -q .state)"
  [ "$state" = "CLOSED" ] || die "issue #$id is $state; close it first"
fi

doit() { if [ $yes -eq 1 ]; then echo "+ $*"; "$@" || echo "  (ignored failure)"; else echo "[plan] $*"; fi; }

echo "Task #$id cleanup ($([ $yes -eq 1 ] && echo EXECUTE || echo DRY-RUN))"
[ -n "$wt" ]     && doit git worktree remove --force "$wt"      || echo "(no worktree found)"
[ -n "$branch" ] && doit git branch -D "$branch"
if [ -n "$branch" ] && git ls-remote --exit-code --heads origin "$branch" >/dev/null 2>&1; then
  doit git push origin --delete "$branch"
fi
[ -d "$tmpdir" ] && doit rm -rf -- "$tmpdir"
doit git worktree prune
git fetch --prune origin >/dev/null 2>&1 || true

if command -v docker >/dev/null && docker info >/dev/null 2>&1; then
  for kind in "container:ps -aq" "image:images -q" ; do
    name="${kind%%:*}"; cmd="${kind#*:}"
    ids="$(docker $cmd --filter "label=zt.task=$id" || true)"
    if [ -n "$ids" ]; then
      [ "$name" = container ] && doit docker rm -f $ids || doit docker rmi -f $ids
    fi
  done
  vols="$(docker volume ls -q --filter "label=zt.task=$id" || true)";   [ -n "$vols" ] && doit docker volume rm -f $vols
  nets="$(docker network ls -q --filter "label=zt.task=$id" || true)";   [ -n "$nets" ] && doit docker network rm $nets
else
  echo "(docker not available: skipped)"
fi

echo; [ $yes -eq 1 ] && echo "Done. Verify: git worktree list; git branch -a | grep -- '-$id-'" || echo "Dry run only. Re-run with --yes to execute."
