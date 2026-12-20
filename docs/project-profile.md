# Project profile

Fill this in for every new project. It belongs to the project: `/devflow update` never overwrites it. `AGENTS.md` points here, and the assistant reads the provider (`gh` or `glab`) and the commands from it.

```
Project: Zero Trust AI Sandbox App (vendor-neutral, security-first desktop AI app; design phase, no code yet)
Language and tools: Rust core and plugins (pure-Rust preferred, ADR 0005 in git history), TypeScript + React (Vite) UI, Tauri 2, SQLite + SQLCipher; macOS first
Repo provider (GitHub: gh CLI | GitLab: glab): GitHub (gh)
Mobile project (yes/no): no (mobile companion is Phase 6)
Risk level (low/medium/high): high (vault, policy engine, crypto, network proxy)
Maximum epic duration: not decided
Critical core (tested on every change): policy engine, vault, audit log, output filters, network proxy (T-Sec areas)
Setup command (installs dependencies; full QA runs it first, SETUP_CMD): not set (no Cargo.toml / package.json yet)
Static check command: not set (planned: cargo clippy --workspace --all-targets -- -D warnings; ESLint)
Format command: not set (planned: cargo fmt --all -- --check; Prettier)
Method to find affected modules (dependency graph): not set (planned: cargo workspace dependency graph)
Build command for affected modules: not set
Targeted test command: not set
Quick layer command (.devflow/scripts/quick.sh, reads qa.conf): .devflow/scripts/quick.sh (NOT CONFIGURED yet)
Contract test command: not set
Full QA command (.devflow/scripts/full_qa.sh --freeze <epic>): .devflow/scripts/full_qa.sh --freeze <epic>
Secret scan command: not set (gitleaks not confirmed installed)
Dependency scan command: not set (planned: cargo deny + cargo audit)
Smoke test scenario: not defined (Phase 0 thin end-to-end slice)
Definition of done for the first release (N scenarios): not defined (see docs/brainstorm/zero_trust_ai_sandbox.md, roadmap)
```
