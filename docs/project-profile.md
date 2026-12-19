# Project profile

Project facts for the devflow kit. It belongs to the project: `/devflow update` never overwrites it. `AGENTS.md` points here.

```
Project: Zero Trust AI Sandbox App (design phase, no source code yet)
Language and tools: Rust (Tauri 2 core), TypeScript + React (UI); cargo, npm; scripts/check.sh is the gate
Repo provider (GitHub: gh CLI | GitLab: glab): GitHub (gh)
Mobile project (yes/no): no (mobile companion is Phase 6)
Risk level (low/medium/high): high (security product; risk tiers T-Sec, T-Core, T-Plugin, T-UI, T-Docs in docs/QA-STANDARDS.md)
Maximum epic duration: not set (epics are delivered as small task PRs; no dates or estimates, docs/project-plan.md)
Critical core (tested on every change): policy engine, vault, proxy, filters, audit log (tier T-Sec, coverage 90% proposal)
Setup command (installs dependencies; full QA runs it first, SETUP_CMD): none yet (npm ci once package.json exists, E02-T04)
Static check command: scripts/check.sh (cargo clippy -D warnings, eslint once they exist)
Format command: scripts/check.sh (cargo fmt --check, prettier once they exist)
Method to find affected modules (dependency graph): dependency-direction check from epic E02 (task E02-T03); none yet
Build command for affected modules: scripts/check.sh builds the whole workspace; per-module build not set up yet
Targeted test command: none yet (cargo test -p <crate> once the workspace exists)
Quick layer command (scripts/quick.sh, reads qa.conf): scripts/quick.sh (runs scripts/check.sh until real quick commands exist)
Contract test command: none yet (epic E03)
Full QA command (scripts/full_qa.sh --freeze <epic>): scripts/full_qa.sh --freeze E<nn>; commands in qa.conf are empty until code exists
Secret scan command: privacy scan inside scripts/check.sh (staged diff, or PRIVACY_SCAN_RANGE in CI)
Dependency scan command: none yet (cargo-audit and cargo-deny with E02-T05)
Smoke test scenario: thin end-to-end slice with fakes (epic E13)
Definition of done for the first release (N scenarios): v0.1.0 acceptance in docs/project-plan.md and epic E12
```

Own rules that win over the generic kit guidelines: [AGENTS.md](../AGENTS.md), [WORKFLOW.md](WORKFLOW.md), [QA-STANDARDS.md](QA-STANDARDS.md), [SECURITY.md](SECURITY.md), [CODING.md](CODING.md).
