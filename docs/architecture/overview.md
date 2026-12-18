# Architecture overview

Distilled from the brainstorm design document (sections 2.3–2.10, 3.x). Details and rationale: the brainstorm and the ADRs.

## Core idea

The model touches nothing directly. It declares an **intent**; the **core** evaluates it against policy, hands it to the right plugin if allowed, filters the result, and only then returns it to the model.

## Components and trust boundaries

```
+--------------------------------------------------------------+
|                         USER INTERFACE                       |
|   chat, side panel (tasks), approval, diff, memory screens   |
|   (webview: no access to vault or filesystem)                |
+------------------------------+-------------------------------+
                               |
+------------------------------v-------------------------------+
|                      CORE (the trusted part)                 |
|  Policy engine  Vault  Audit log  Outbox                     |
|  Input/output filters (secret masking, decoy secrets, size)  |
|  Network proxy  Project and session manager                  |
|  Orchestrator (session, tool pipeline, fuses)                |
|  Context builder  Model adapters (vendor, Ollama)            |
+------+------------------------+---------------------+--------+
       |                        |                     |
+------v------+        +--------v--------+    +-------v--------+
|   MODEL     |        |    PLUGINS      |    | INTERNAL       |
| (untrusted) |        | (separate       |    | SERVICES       |
| vendor or   |        |  processes,     |    | (tiny model,   |
| local       |        |  narrow rights) |    |  extractor,    |
+-------------+        +-----------------+    |  importer)     |
                                              +----------------+
```

| Part | Trust | Notes |
| --- | --- | --- |
| Core | Trusted | The only trusted part. Small, modular, well tested |
| Model | Untrusted | Output is always validated |
| Plugins | Semi-trusted | Our own code, but can be misdirected by the model: separate process, narrow authority |
| UI | Untrusted content | Shows model output; no vault or filesystem access |
| Internal services | Separate processes | Not tools the model can call; the tiny model is not a security boundary |
| Work environments | Outside the app | AI-written code runs only there |

## Tool-call lifecycle (nine fixed steps)

1. Parse the tool call from model output
2. Schema validation (plugin, action, arguments)
3. Scope resolution (project, session, is the target defined for this project)
4. Policy evaluation: allow / route via outbox / ask / ask with strong approval / deny
5. Credential injection (vault signs, or the proxy adds credential headers; plugins never get secrets)
6. Execution (network only through the core proxy)
7. Output filter (secret masking, decoy check, size cut, control-character cleanup; output labeled as data; session may become tainted)
8. Audit record
9. Return to the model

Risk classes: R0 read, R1 local write, R2 external write, R3 irreversible.

## Projects and sessions

- A **project** is the unit of isolation: own workspace, memory, tasks, Storage/Artifacts, instructions, plugin grants, target list, environment definitions and encryption key. Each project has a data class ("local model only" or "approved providers").
- A **session** is one conversation inside a project. Its capabilities (tool set, stage set) are fixed at start; only the user can change them.
- The model cannot enable plugins, change rules or widen permissions.

## Plugins (by phase)

Phase 1: files, tasks, memory, git · Phase 2: git-remote, github, search, web, env · Phase 3: agent · Phase 4: ssh, mail, social, drive · Phase 5: schedule.

## Technology

Tauri 2, Rust core and plugins, TypeScript + React (Vite) UI, SQLite + SQLCipher, OpenAI-compatible and native Anthropic model adapters (Ollama for local). macOS first (Developer ID signed, notarized), Windows and Linux later. See ADRs 0001, 0006, 0007.

## Code layout (target)

One codebase, two layers: a platform-independent Rust layer (core, plugins, memory/tasks, backup format, UI in TypeScript) and a thin platform layer behind interfaces (key protection, biometrics, process restriction, managed sandbox provider as a separate Swift helper on macOS, packaging/signing/update). The core builds and its tests run on all three platforms from day one; unfinished platforms use fake "unsafe, test-only" backends and are never shipped.

## Roadmap

Phase 0 core → 1 foundation plugins → 2 developer (sandbox environments) → 3 sub-agents → 4 connections → 5 scheduled jobs → 6 mobile companion. See brainstorm part 4 for scope and order rationale.
