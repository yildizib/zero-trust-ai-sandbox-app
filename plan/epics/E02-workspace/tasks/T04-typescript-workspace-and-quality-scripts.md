---
id: T04
epic: E02
title: TypeScript workspace and quality scripts
status: created
issue:
branch:
pr: 
legacy_id: P0-02.4
legacy_issue: 38
tier: T-UI
depends_on: 
---

## Goal

ui/ scaffold: package.json with pinned versions and lockfile, .npmrc with install scripts disabled, strict tsconfig, Prettier, ESLint (unused imports and variables are errors; rule: UI code must not import filesystem or vault APIs), Vitest, Vite build with an empty placeholder page. No Tauri and no features here (P0-13).

## Acceptance criteria
- E02-C11: npm run format:check, lint, typecheck, build and test pass through scripts/check.sh
- E02-C12: ESLint rule blocks an import of fs, child_process and a forbidden path, proven by a failing fixture
- E02-C13: lockfile committed; install scripts disabled

## Out of scope

See the epic scope.

## Tests required

Vitest smoke test; ESLint fixture that must fail.

## Notes

Context: K14, K129, CODING 2.2, brainstorm 3.13 (npm hygiene). check.sh already runs npm scripts format:check, lint, typecheck, build and test when a package.json exists.

Security notes: Few dependencies, each justified in the PR (3.13). npm audit result recorded.

Tier: T-UI. Migrated from P0-02.4 (old issue #38, closed unmigrated).
