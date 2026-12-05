# Proposal

## Why

The task screen's "Task" tab is one long scroll (status, agent sessions, answered questions, then the plan at the bottom), and the same story is told twice: "Agent sessions" in the page and "History" in the side. The human has to scroll to find what the task needs from them, and reads every agent run as two or three lines.

## What Changes

- The middle of the task screen gets five tabs, in order: **Overview**, **Plan**, **Questions**, **Activity**, **Logs**. A tab with nothing in it is not shown (Plan without plan files, Questions without questions).
- **Overview** holds what the task needs from the human now: the questions form, the findings form, the checks panel with the answer to a blocked task (moved from the side). A task that needs no form gets one status sentence and its latest activity entries.
- **Plan**: the plan viewer at the full width of the middle; the verdict stays in the side.
- **Questions**: every question, open and answered, with the answer given. The label carries the count ("Questions · 3"), or the open count when some are open ("Questions · 2 open"). When a question was answered is not shown: the app does not receive it (see Out of scope).
- **Activity**: one timeline, built in the app from the task's history and its agent sessions, replacing "Agent sessions" and the side's "History". Newest first, a heading per day ("Today", "Yesterday", "3 Dec"), a time on each entry. An agent session is one entry (phase, duration, how it ended, "Open log"). Consecutive sessions of the same phase that failed the same way are one collapsed group. Human moves and factory moves are lighter entries that say who acted. Failed entries are in the danger colour. No absolute path appears in an entry.
- **Logs**: unchanged.
- The tab that opens: Plan when the plan waits for approval, Overview otherwise. The open tab is kept while the task updates; it changes by itself only when the task starts needing the human.
- Tabs are ARIA tabs: roles, arrow keys, Home/End, the selected one announced.
- The side loses "History" and gains "Activity": the latest 3 timeline entries in short form and "See all activity", which opens the Activity tab.
- **BREAKING** (UI only): the "Task" tab, the "Agent sessions" list and the side's "History" are gone.

Out of scope: changes to the binary, the HTTP API, what the history records, or the agent skills; when a question was answered (no such data reaches the app); live output of a running agent; the board, the Closed column and the "Waiting on you" strip.

## Capabilities

### New Capabilities

- `desktop-task-activity`: the task's activity timeline as the app builds it from history and sessions (unlike `task-timeline`, which the server builds for the Logs tab): session entries, failed-attempt groups, who acted, day headings, the text rules.

### Modified Capabilities

- `desktop-task-screen`: the middle's tabs (Overview, Plan, Questions, Activity, Logs), which tab opens and when it changes, the Overview's content by need, the blocked-task answer moving to the Overview, the side's Activity section replacing History, and "Agent sessions" removed.

## Impact

- `apps/desktop/src/task/`: `TaskScreen.tsx` (tabs, opening tab, Overview), `TaskAside.tsx` (Activity section, blocked answer moved out), `ChecksPanel.tsx` (`Sessions` removed, answer form added), new tab logic, activity logic, Activity list, Questions tab and tab bar.
- `apps/desktop/src/api/fake-seed.ts`: sample tasks for a queued task and for several failed attempts in a row, so each state can be opened in the fake.
- Tests under `apps/desktop/src/` that wait for the "History" heading; e2e `happy-path.spec.js` and `titles.spec.js`, which read the side's history.
- `docs/desktop-app.md`: the task screen's tabs and activity.
- No change to `crates/`, the HTTP API, stored files or dependencies.

```mermaid
---
title: "Modules the change touches (green = new, yellow = changed, plain = unchanged caller)"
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
      sessions[Sessions list]:::removed
      tabs[task-tabs + TaskTabs]:::new
      activity[activity + ActivityList]:::new
      qtab[QuestionsTab]:::new
      logs[LogsTab]
      plan[PlanViewer]
      qpanel[QuestionsPanel]
    end
    text[board/task-text]
    seed[api/fake-seed]:::changed
    app[App]
  end
  app --> screen
  screen --> tabs
  screen --> activity
  screen --> qtab
  screen --> checks
  screen --> logs
  screen --> plan
  screen --> qpanel
  screen --> aside
  aside --> activity
  activity --> text
```

## Evidence

Screenshots of the task screen, from the app on the fake factory (`npm run dev:fake`), of a task in each state: waiting with open questions (Overview), plan waiting for approval (Plan), agent running (Overview), queued for an agent (Overview), failed several times in a row (Activity with the failed group, collapsed and expanded), closed (Overview). Plus the output of the desktop app's typecheck, tests and build passing.

## Manual checks for the reviewer

- In the Tauri window, the tabs read well and a screen reader announces the selected tab (visual judgement and a real screen reader).
