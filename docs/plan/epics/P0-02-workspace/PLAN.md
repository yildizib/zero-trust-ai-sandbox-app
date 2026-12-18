# P0-02 Workspace, module map, dependency check, CI stages

- Phase: 0  ·  Highest tier: T-Core (tier is set per sub-task)
- Epic issue: #7 (tracking only, no branch)  ·  Status: todo
- Depends on: none  ·  Blocked by: none
- Related: brainstorm K13, K14, K47, K53, K100, K117, K124, K130, 2.10 and 3.17; ADR 0001, 0005; QA-STANDARDS 3.7 and 4

## Goal

After this epic the repository builds and tests real code: a Cargo workspace with the module map as empty packages, a TypeScript scaffold, an automatic dependency-direction check that fails the build on a forbidden edge, dependency policy gates (licenses, advisories, vendored sources, offline build) and CI stages for Rust and TypeScript on macOS, Linux and Windows. No behavior is written here; every later epic lands inside this frame.

## Scope

In scope:
- Cargo workspace, pinned toolchain, lint baseline, `.editorconfig`.
- Empty packages for the trust core and the wiring: types, ports, vault, policy, filter, proxy, app (K130: trust core separate from day one). Other packages are created by the epic that needs them.
- Module map document and the dependency rules as data, enforced by a test inside the workspace.
- TypeScript scaffold with quality scripts and the UI import rule.
- Dependency gates and vendoring, CI stages and platform matrix.

Out of scope:
- Any behavior, types or interfaces (P0-13, P0-03), the Tauri shell (P0-13), the UI (P0-11).
- Plugin, platform and service packages (created with their epics).
- Release-profile signing and packaging (distribution track).

## Design notes

- The dependency check is a test (reads `cargo metadata`), not a script, so it runs in `cargo test --workspace` locally and in CI without touching `scripts/` or `.github/`.
- Rules are data in one file: allowed edges, the deny list of network and TLS client crates (allowed only in `proxy`), and the "only `app` wires concrete modules" rule.
- `spikes/` stays outside the workspace (`exclude`) if a throwaway trial is ever added again; the P0-01 spikes are deleted (recoverable from git history, see P0-01 EVIDENCE).
- Crate names carry the `zt-` prefix (CODING 2.1, proposal confirmed or changed in P0-02.1).
- Changes to `.github/` (P0-02.6) are on the merge-hold list: the maintainer reviews that diff.
- No ADR is expected; if a rule has to bend, write one.

## Acceptance criteria

- [ ] `scripts/check.sh` runs the Rust and TypeScript stages (not skipped) and passes.
- [ ] A forbidden dependency edge, a cycle and a network crate outside `proxy` each fail the build, shown by tests and once by a CI run on a scratch branch.
- [ ] `cargo deny check`, `cargo audit` and `npm audit --omit=dev` pass; a disallowed license is rejected.
- [ ] The workspace builds offline from vendored sources.
- [ ] CI is green on macOS, Linux and Windows; required check name `check` is unchanged.
- [ ] Module map document lists every package of the brainstorm table with its status.

## Security and quality

- Invariants touched (docs/architecture/principles.md): 4 (single network egress) is enforced at build time; the architecture rules (small packages, interfaces in `ports`, single assembly point) become checked.
- Required tests per QA-STANDARDS: negative fixtures that must fail, one mutation check on the rule file, lint fixture for the UI import rule.
- Risks and mitigations: the check could pass vacuously (fixtures prove it fails); the vendor directory enlarges the repository (documented update procedure, only needed crates); Windows runners differ in path rules (matrix from the start).

## Sub-task breakdown

See [TASKS.md](TASKS.md). Changes to the breakdown are made there; the last sub-task is always **Epic acceptance**.
