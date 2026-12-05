# Proposal

## Why

The task screen's "Task" tab is one long scroll (the panel the task needs, agent sessions, answered questions, then the "Change" section with the plan at the bottom), and the same story is told twice: "Agent sessions" in the page and "History" in the side. The human has to scroll to find what the task needs from them, and reads every agent run as two or three lines.

## What Changes

- The middle of the task screen gets five tabs, in order: **Overview**, **Plan**, **Questions**, **Activity**, **Logs**. A tab with nothing in it is not shown (Plan without plan files, Questions without questions).
- **Overview** holds what the task needs from the human now: the questions form, the findings form, the plan-gap panel with "Your decision" (moved from the side), the checks panel with "Your answer" to a blocked task (moved from the side). A task that needs no form gets one sentence on where it stands (a paragraph, not a heading: the side's box stays the one heading of the status) and its latest 5 activity entries, plus the findings table when it has findings.
- **Plan**: the plan viewer at the full width of the middle, in every phase; it replaces the "Change" section stacked under every panel. The verdict stays in the side.
- **Questions**: every question, open and answered, with the answer given. The label carries the count ("Questions · 3"), or the open count when some are open ("Questions · 2 open"). When a question was answered is not shown: the app does not receive it (see Out of scope).
- **Activity**: one timeline, built in the app from the task's history and its agent sessions, replacing "Agent sessions" (Overview, checks panel, plan-gap panel) and the side's "History". Newest first, a heading per day ("Today", "Yesterday", "3 Dec"), a time on each entry. An agent session is one entry (phase, duration, how it ended, "Open log"), standing for its `agent started`, `agent stalled` and `reported …` entries. Consecutive sessions of the same phase that failed the same way are one collapsed group. Human and factory moves are lighter entries that say who acted. Failed entries are in the danger colour. No absolute path appears in an entry; a note naming its log offers "Open log"; long notes are cut behind "more".
- **Logs**: unchanged.
- The tab that opens: Plan when the plan waits for approval, Overview otherwise. The open tab is kept while the task updates; it changes by itself only when the task starts needing the human.
- Tabs are ARIA tabs: roles, arrow keys, Home/End, the selected one announced.
- The side loses "History" and gains "Activity" below "Usage": the latest 3 timeline entries in short form and "See all activity", which opens the Activity tab. Phase chip and path, the state or "your move" box, the task's details, images, usage and actions stay.
- **BREAKING** (UI only): the "Task" tab, the "Change" section, the "Agent sessions" list and the side's "History" are gone.

Out of scope: changes to the binary, the HTTP API, what the history records, or the agent skills; when a question was answered (no such data reaches the app); live output of a running agent; the board, the Closed column and the "Waiting on you" strip.

## Capabilities

### New Capabilities

- `desktop-task-activity`: the task's activity timeline as the app builds it from history and sessions (unlike `task-timeline`, which the server builds for the Logs tab): session entries, failed-attempt groups, who acted, day headings, the rules for notes.

### Modified Capabilities

- `desktop-task-screen`: the middle's tabs, which tab opens and when it changes, the Overview's content by need, the blocked answer and the plan-gap decision moving to the Overview, the Plan tab replacing the "Change" section, the side's Activity section replacing History, and "Agent sessions" removed.

## Impact

- `apps/desktop/src/task/`: `TaskScreen.tsx` (tabs, opening tab, Overview), `TaskAside.tsx` (Activity section; History, "Your answer" and "Your decision" out), `ChecksPanel.tsx` (`Sessions` removed, answer form in), `PlanGapPanel.tsx` (sessions out, decision in); new tab logic, activity logic, `ActivityList`, `QuestionsTab`, `TaskTabs`; `HistoryList.tsx` and `history-lines.ts` removed (their rules move into the activity).
- `apps/desktop/src/app/time.ts`: day headings and times of day.
- `apps/desktop/src/board/task-text.ts`: `sessionRow` removed (its only caller, `Sessions`, goes); no board component changes.
- `apps/desktop/src/api/fake-seed.ts`: one sample task blocked after three failed building runs in a row.
- Tests that wait for the "History" heading or read the "Change" region; e2e specs that read the side's history, the "Change" region or an unscoped `tabpanel` (now nested with the plan viewer's own).
- `docs/desktop-app.md`: the task screen's tabs and activity.
- No change to `crates/`, the HTTP API, stored files or dependencies.

```mermaid
---
title: "Modules the change touches (green = new, yellow = changed, red = removed, plain = unchanged caller)"
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph desktop[apps/desktop/src]
    subgraph task[task/]
      screen[TaskScreen]:::changed
      aside[TaskAside]:::changed
      checks[ChecksPanel]:::changed
      gap[PlanGapPanel]:::changed
      history[HistoryList + history-lines]:::removed
      tabs[task-tabs + TaskTabs]:::new
      activity[activity + ActivityList]:::new
      qtab[QuestionsTab]:::new
      logs[LogsTab]
      plan[PlanViewer]
    end
    text[board/task-text]:::changed
    time[app/time]:::changed
    seed[api/fake-seed]:::changed
    app[App]
  end
  app --> screen
  screen --> tabs
  screen --> activity
  screen --> qtab
  screen --> checks
  screen --> gap
  screen --> logs
  screen --> plan
  screen --> aside
  aside --> activity
  activity --> text
  activity --> time
```

## Evidence

Screenshots of the task screen, from the app on the fake factory (`npm run dev:fake`), of a task in each state: waiting with open questions (Overview), plan waiting for approval (Plan), agent running (Overview), queued for an agent (Overview), failed several times in a row (Activity with the failed group, collapsed and expanded), closed (Overview). Plus the output of the desktop app's typecheck, tests and build passing.

## Manual checks for the reviewer

- In the Tauri window, the tabs read well and a screen reader announces the selected tab (visual judgement and a real screen reader).
