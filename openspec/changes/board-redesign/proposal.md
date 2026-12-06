# Proposal

## Why

The board shows one column per phase, so what needs the human, what agents are doing and what waits for a slot are scattered across ten columns and a strip. The redesign (attached `board-design.png`) orders the board by what needs the human and gives the app one look, built on a small design library, that later screens can reuse.

## What Changes

- **BREAKING (UI)**: the phase columns, the "Waiting on you" strip and the task cards are replaced by six sections, in order: Needs you, Running, Pull requests, Queue, Not started, Done today. An empty section is not shown. Each task is in at most one section.
- An Activity column (360 px) on the right with the project's activity, newest first, four filters (All, Needs you, Phase moves, Failures) and "Earlier activity ▸"; under about 1100 px of window width it moves under the sections.
- Needs you: one amber card per task waiting on the human (backlog excepted), with why and since when, its main action and at most one secondary; failed runs styled as failures; a warning on a task waiting longer than usual; other projects' waiting tasks still announced.
- Running: a card per task with an agent running, two per row, with progress, time running, the live tail in a dark log box, "Open task" and "Full log".
- Pull requests: tasks in review or merging the factory watches, with CI checks, review state and the PR link.
- Queue: this project's queued tasks numbered by their place in the whole queue, reordered by drag and drop (with a drop line) or Move up / Move down, and "Whole queue" opening the existing Queue dialog.
- Not started (backlog, "Plan") and Done today (closed or cancelled today only).
- Top bar: "<n> need you · <n> agents running · <n> pull requests open · <n> queued · <n> done today", the agents at work and the Claude usage on the left; project menu, Settings and "+ New task" on the right. **BREAKING (UI)**: the top bar's Queue button is removed.
- A design library in `App.css`: CSS variables for every colour, radius, spacing, font size and weight (Inter, bundled), and shared building blocks (phase badge, primary and secondary buttons, section header, card, list row, dark log box). Every screen's hand-written colours and sizes move to the variables.
- The fake factory is seeded so that every section shows something, and says `waits_on` as the server does.
- No server change.

## Capabilities

### New Capabilities

- `desktop-board-sections`: the sections of the board (Needs you, Running, Pull requests, Queue, Not started, Done today), which task goes in which, what each row or card shows and offers.
- `desktop-board-activity`: the board's Activity column: the project's activity, its filters and its paging.

### Modified Capabilities

- `desktop-board`: the top bar (counts, no Queue button), the two-column layout, the look; the phase columns, the strip, the waiting cards and the task cards are removed; the live tail moves to the Running cards; the not-ready notice sits above the sections.
- `desktop-queue`: the Queue dialog opens from the Queue section's "Whole queue", not from the top bar.

## Impact

- `apps/desktop/src/App.css`: rewritten on CSS variables; every screen's styles use them.
- `apps/desktop/src/board/`: `Board.tsx` rewritten; new section components and pure helpers; `TaskCard.tsx` and `WaitingStrip.tsx` removed (their pull request buttons move to `task/`).
- `apps/desktop/src/ui/`: new shared building blocks.
- `apps/desktop/src/app/`: a hook for the paged activity.
- `apps/desktop/src/task/TaskAside.tsx`: imports the pull request buttons from their new place.
- `apps/desktop/src/api/fake-seed.ts`, `fake-task.ts`: seed for every section; `waits_on` as the server says it.
- `apps/desktop/package.json`: `@fontsource-variable/inter`.
- `e2e-tests/tests/*.spec.js`: board locators move from phase columns and the strip to the sections.
- No HTTP API, CLI or stored file change.

```mermaid
---
title: "Board redesign: what it touches (green = new, yellow = changed, red = removed, plain = unchanged caller)"
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph desktop[apps/desktop]
    App[App.tsx]
    Board[board/Board.tsx]:::changed
    Sections[board section components]:::new
    Logic[board/board-sections.ts and text helpers]:::new
    ActivityCol[board/ActivityColumn.tsx]:::new
    UseActivity[app/useActivity.ts]:::new
    UI[ui/ building blocks]:::new
    Css[App.css]:::changed
    TaskCard[board/TaskCard.tsx]:::removed
    Strip[board/WaitingStrip.tsx]:::removed
    PrActions[task/PullRequestActions.tsx]:::new
    Aside[task/TaskAside.tsx]:::changed
    QueueDialog[dialogs/QueueDialog.tsx]
    Fake[api/fake-seed.ts, fake-task.ts]:::changed
  end
  subgraph e2e[e2e-tests]
    Specs[tests/*.spec.js]:::changed
  end
  App --> Board
  Board --> Sections --> Logic
  Board --> ActivityCol --> UseActivity
  Sections --> UI
  Sections --> QueueDialog
  Aside --> PrActions
```

## Evidence

- Before and after screenshots of the board on the fake factory (`npm run dev:fake`), the "after" one at about 1440 px wide showing every section and the Activity column, plus one under 1100 px with Activity under the sections.
- A screenshot of the task screen after the change, showing it took the new look through the variables.

## Manual checks for the reviewer

- In the Tauri window, the board's look against the design (spacing, colours, Inter rendering): visual judgement.
