# Architecture

Single place for the system's architecture and the decisions behind it. The original brainstorm ([../brainstorm/zero_trust_ai_sandbox.md](../brainstorm/zero_trust_ai_sandbox.md), Turkish, frozen snapshot v36) is the source these documents are distilled from; when they disagree, the decision records here win from now on.

| Document | Content |
| --- | --- |
| [principles.md](principles.md) | Security invariants and architecture rules. Every change must respect them |
| [overview.md](overview.md) | Components, trust boundaries, tool-call lifecycle, projects and sessions, code layout |
| [decisions/](decisions/README.md) | Architecture Decision Records (ADRs): what was decided, why, and what it costs |

## How to change the architecture

1. A change that touches a principle, a trust boundary, a core module interface, a dependency policy or a decided K/A item needs an **ADR** (copy [decisions/0000-template.md](decisions/0000-template.md)).
2. For a change to a **principle, invariant or trust boundary**, the ADR is merged first (its own `docs/` issue and PR) and the implementation follows; for other architectural changes the ADR may travel in the same PR as the change. An ADR carries `Proposed` while its PR is open and is set to `Accepted` in the last commit, after the maintainer's explicit OK, so it merges as `Accepted`. `Proposed` ADRs merge only for open decisions that are being discussed. ADR numbers are never reused.
3. Accepted ADRs are never edited except for status/links; to change a decision write a new ADR that supersedes it.
4. Update `overview.md` / `principles.md` if the picture changed, and reference the ADR number.
5. Open decisions from the brainstorm (A-numbers) are tracked as `Proposed` ADRs or issues until decided; do not implement them as if settled.
