#!/usr/bin/env bash
# check.sh - pre-commit quality gate (see docs/QA-STANDARDS.md, docs/WORKFLOW.md 4.3.2).
# Runs: format check, lint (incl. unused imports/vars), type check, build, tests.
# Each stage runs only if the project has that toolchain; absent = skipped with a note.
# Exit code != 0 means: do not commit.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
step() { printf '\n==> %s\n' "$1"; }
run()  { echo "+ $*"; "$@" || { echo "FAILED: $*" >&2; fail=1; }; }

if [ -f Cargo.toml ]; then
  command -v cargo >/dev/null || { echo "cargo not found but Cargo.toml exists" >&2; exit 1; }
  step "Rust: format";  run cargo fmt --all -- --check
  # -D warnings turns unused imports, unused variables and dead code into errors
  step "Rust: lint";    run cargo clippy --workspace --all-targets -- -D warnings
  step "Rust: build";   run cargo build --workspace --all-targets
  step "Rust: tests";   run cargo test --workspace
else
  echo "(no Cargo.toml: Rust stages skipped)"
fi

if [ -f package.json ]; then
  command -v npm >/dev/null || { echo "npm not found but package.json exists" >&2; exit 1; }
  has() { node -e "process.exit(require('./package.json').scripts?.['$1']?0:1)" 2>/dev/null; }
  [ -d node_modules ] || run npm ci
  has format:check && { step "TS: format"; run npm run --silent format:check; }
  has lint         && { step "TS: lint (unused imports/vars)"; run npm run --silent lint; }
  has typecheck    && { step "TS: types"; run npm run --silent typecheck; }
  has build        && { step "TS: build"; run npm run --silent build; }
  has test         && { step "TS: tests"; run npm test --silent; }
else
  echo "(no package.json: TypeScript stages skipped)"
fi

step "Plan consistency"
run scripts/plan-check.sh

# Privacy scan on staged changes (docs/SECURITY.md: private data rules)
# Locally the staged diff is scanned; CI sets PRIVACY_SCAN_RANGE (e.g. origin/develop...HEAD) to scan the PR diff.
step "Privacy scan (${PRIVACY_SCAN_RANGE:-staged diff})"
if { if [ -n "${PRIVACY_SCAN_RANGE:-}" ]; then git diff -U0 "$PRIVACY_SCAN_RANGE"; else git diff --cached -U0; fi; } | grep -E '^\+' | grep -vE '^\+\+\+' \
   | grep -nE '(/Users/[A-Za-z0-9._-]+|/home/[A-Za-z0-9._-]+|C:\\Users\\|BEGIN [A-Z ]*PRIVATE KEY|[A-Za-z0-9._%+-]+@(gmail|outlook|hotmail|icloud)\.com)'; then
  echo "FAILED: possible private data in the scanned changes (see lines above)" >&2; fail=1
else
  echo "ok"
fi

if [ $fail -ne 0 ]; then echo; echo "check.sh: FAILED - fix the problems above before committing." >&2; exit 1; fi
echo; echo "check.sh: all checks passed."
