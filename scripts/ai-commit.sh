#!/usr/bin/env bash
# ai-commit.sh - create ONE commit authored by the AI, committed by the human.
#
# Author   : "AI-<model>" e.g. "AI-claude-sonnet-5-5" (email = your git user.email,
#            so GitHub attributes the commit to your account)
# Committer: your normal git identity (unchanged)
# Trailers : AI-Model, AI-Thinking, AI-Agent
#
# The AI identity is applied to this single git process through environment
# variables only. No git config is read-modified or written, so everything
# you do afterwards is committed as you, as usual.
#
# Usage:
#   scripts/ai-commit.sh -m "feat(vault): derive master key (#42)" [--model <id>] [-- <extra git commit args>]
#
# Auto-detection (explicit flags always win):
#   model    : --model, else $AI_MODEL, else $ANTHROPIC_MODEL. The shell cannot see
#              which model the agent runs, so the agent passes --model (it knows its
#              own id) unless AI_MODEL is exported for the session. Missing = error.
#   thinking : --thinking, else $AI_THINKING, else $CLAUDE_EFFORT (set by Claude Code),
#              else "unknown".
#   agent    : --agent, else $AI_AGENT, else "claude-code".
set -euo pipefail

die() { echo "ai-commit: $*" >&2; exit 1; }

msg="" model="${AI_MODEL:-${ANTHROPIC_MODEL:-}}" thinking="${AI_THINKING:-${CLAUDE_EFFORT:-unknown}}" agent="${AI_AGENT:-claude-code}"
while [ $# -gt 0 ]; do
  case "$1" in
    -m|--message) msg="${2:-}"; shift 2 ;;
    --model)      model="${2:-}"; shift 2 ;;
    --thinking)   thinking="${2:-}"; shift 2 ;;
    --agent)      agent="${2:-}"; shift 2 ;;
    --)           shift; break ;;
    *)            die "unknown argument: $1" ;;
  esac
done

[ -n "$msg" ]      || die "missing -m <message>"
[ -n "$model" ]    || die "model not detected: pass --model <your-model-id> (or export AI_MODEL)"
case "$thinking" in
  none|low|medium|high|xhigh|max|unknown) ;;
  *) die "thinking must be one of: none low medium high xhigh max unknown (got: $thinking)" ;;
esac
# Keep identity fields to a safe charset (no newlines, no trailer injection).
for v in "$model" "$thinking" "$agent"; do
  [[ "$v" =~ ^[A-Za-z0-9._:-]+$ ]] || die "invalid value '$v' (allowed: letters, digits . _ : -)"
done

git rev-parse --git-dir >/dev/null 2>&1 || die "not inside a git repository"
branch="$(git symbolic-ref --quiet --short HEAD || true)"
case "$branch" in
  main|develop) die "refusing to commit directly on '$branch' (see docs/WORKFLOW.md)" ;;
  "")           die "detached HEAD: switch to a work branch first" ;;
esac
git diff --cached --quiet && die "nothing staged (git add the files first)"

# Quality gate: format, lint (unused imports), build, tests, privacy scan. No commit if it fails.
"$(git rev-parse --show-toplevel)/scripts/check.sh" || die "checks failed; fix them and stage again"
export AI_COMMIT_CHECKED=1

email="${AI_COMMIT_EMAIL:-$(git config user.email || true)}"
[ -n "$email" ] || die "no git user.email configured (or set AI_COMMIT_EMAIL)"

full_msg="$(printf '%s\n' "$msg" | git interpret-trailers \
  --trailer "AI-Model: $model" \
  --trailer "AI-Thinking: $thinking" \
  --trailer "AI-Agent: $agent")"

# Identity applies to this one process only; committer stays the human.
GIT_AUTHOR_NAME="AI-$model" \
GIT_AUTHOR_EMAIL="$email" \
  git commit -m "$full_msg" "$@"

echo "ai-commit: committed on '$branch' as author 'AI-$model' (thinking: $thinking); git identity unchanged."
