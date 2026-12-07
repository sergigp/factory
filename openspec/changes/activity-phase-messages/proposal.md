## Why

The board's Activity rows are too generic to read at a glance: "Checks passed", "The agent said it is done", "Route: needs a person" don't say in which phase, and a stalled agent reads "The agent ended with nothing to act on" whatever happened. What the factory knows about an event lives in free-text notes, so the board can't template from it.

## What Changes

- Every Activity row becomes one short line: the phase as its badge, then a few words ("[Verification] checks passed", "[Building] agent crashed", "[Planning] questions for you"). Phase moves keep "[From] → [To]" with their note. No durations, counts, messages or notes in the row: the task screen has them.
- A failed run row reads "[<Phase>] run failed", without its message.
- History entries gain an optional structured `details` object next to `note`, written by the factory for the events whose row needs it:
  - `agent stalled`: `{"kind": "agent-stalled", "exit": "ended" | "failed" | "killed" | "timed-out"}`, from how the agent's session ended.
  - `needs-human`: `{"kind": "waiting", "on": "questions" | "findings" | "other"}`, from the task's open questions and the findings that await a decision when the agent stops.
- The timeline and activity answers carry `details` on history entries (null when absent). Existing task files, with no `details`, keep reading; their rows fall back to today's note-based wording.

## Capabilities

### New Capabilities

### Modified Capabilities
- `desktop-board-activity`: "What an activity row says" becomes phase badge + short words for every text row; scenarios updated.
- `task-timeline`: history entries in the timeline and activity carry `details`.
- `task-lifecycle`: a stalled agent and a needs-human report record structured `details` in the task's history.

## Impact

- `crates/factory-core`: `HistoryEntry` (stored in `task.json`, additive optional field), `Task::stall` / `Task::report` (needs-human), `TaskRunner::stall`, `OutcomeReporter` (reads questions and findings), timeline view.
- `apps/desktop`: `api/factory.ts` timeline types, `board/activity-rows.ts`, `board/ActivityColumn.tsx`.
- Stored format: `task.json` history entries may hold `details`; absent means none. No migration.
- HTTP: `GET /api/v1/projects/<p>/activity` and the task timeline gain `details` on `history` entries (additive).

```mermaid
---
title: Modules touched
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  subgraph core[factory-core]
    HE[HistoryEntry + HistoryDetails]:::changed
    T[Task stall / report]:::changed
    TR[TaskRunner]:::changed
    OR[OutcomeReporter]:::changed
    TV[TimelineEntryView]:::changed
  end
  subgraph desktop[apps/desktop]
    API[api/factory.ts]:::changed
    AR[activity-rows.ts]:::changed
    AC[ActivityColumn.tsx]:::changed
  end
  TR --> T --> HE
  OR --> T
  HE --> TV --> API --> AR --> AC
```
Colours: green = new, yellow = changed, plain = unchanged.
