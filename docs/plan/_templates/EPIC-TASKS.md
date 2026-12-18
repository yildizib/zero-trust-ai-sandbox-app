# <ID> Tasks

Epic issue: #<n> · Plan: [PLAN.md](PLAN.md) · Evidence: [EVIDENCE.md](EVIDENCE.md)

Single place for sub-task state. Marks: `[ ]` open · `[x]` merged into `develop` · `[~]` dropped (reason on the line). Update the line **in the PR that completes the sub-task**. IDs are never reused or renumbered; new sub-tasks get the next free number. The last item is always **Epic acceptance**.

Line format (checked by `scripts/plan-check.sh`):
`- [ ] **<ID>.<n>** Title — <Tier> — issue #<n> — PR #<n> — deps: <IDs or none>`

- [ ] **<ID>.1** Title — T-Core — issue #<n> — PR - — deps: none
  - acceptance: ...
  - tests: ...
- [ ] **<ID>.2** Title — T-Sec — issue #<n> — PR - — deps: <ID>.1
- [ ] **<ID>.3** Epic acceptance — T-Docs — issue #<n> — PR - — deps: all above
  - acceptance criteria in PLAN.md verified, EVIDENCE.md complete, row in docs/plan/TASKS.md set to `done`; this PR closes the epic issue (`Closes #<sub>, Closes #<epic>`)
