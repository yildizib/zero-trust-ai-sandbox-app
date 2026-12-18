# Epics (main tasks)

One row per epic, **one line per row** (fewer merge conflicts). Sub-task detail lives in `epics/<ID>-<slug>/TASKS.md`. Rules and ID policy: [PLAN.md](PLAN.md) section 4. Consistency is checked by `scripts/plan-check.sh`.

**Status** (merged reality only): `todo` (no sub-task merged) · `in-progress` (at least one merged) · `done` (all merged or dropped, incl. Epic acceptance) · `dropped`. There is no `blocked` status; use the **Blocked by** column.

**Tier** = highest risk tier among the epic's sub-tasks ([QA-STANDARDS](../QA-STANDARDS.md) section 2): `T-Sec`, `T-Core`, `T-Plugin`, `T-UI`, `T-Docs`.

**Folder** = `epics/<ID>-<slug>/`, or `-` while the epic is only a title (no breakdown yet; status must be `todo`).

| ID | Title | Phase | Tier | Epic issue | Status | Depends on | Blocked by (A / ADR / ID) | Folder |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |

<!-- Example row (added after the planning session):
| P0-01 | Workspace, CI and quality gates | 0 | T-Docs | #12 | todo | - | - | epics/P0-01-workspace-ci/ |
-->
