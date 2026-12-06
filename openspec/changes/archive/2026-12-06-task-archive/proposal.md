## Why

The board lists every task a project ever had, so it grows without end, and a finished task can only be found by scrolling past them. The design (artboards "Archive" and "Board") keeps only today's finished tasks on the board and moves older ones to an Archive screen that lists, searches and reopens them.

## What Changes

- A task is **archived** once it was closed or cancelled before today (the server's local day). It is computed from the task's history on every read: no stored flag, no event, no manual action, no restore.
- `factory list`, `factory list --all`, `GET /projects/{p}/tasks` and `GET /tasks` leave archived tasks out; the board's "Done today" therefore holds only tasks closed or cancelled today.
- New `GET /api/v1/projects/{p}/archive?search=&outcome=&offset=&limit=`: the archived tasks, newest closed first, a page at a time, each `{slug, number, title, description, outcome, pull_request_url, closed_at}`, `outcome` `merged`, `closed` (pull request closed unmerged) or `cancelled`; with `counts {all, merged, closed, cancelled}` over the search and `more`.
- New `factory list --archived [--offset N] [--limit N]`: the same list as text (date, outcome, pull request, slug and title per line) or JSON.
- Every task view gains `archived` (bool). `factory status` of an archived task still works.
- Desktop: an "Archive" link in the board's top bar opens the Archive screen ("‹ Board" back): search over titles and requests, chips All / Merged / Cancelled with counts, sort "Newest first", rows grouped by This week / Last week / month with each group's count, "Load older tasks", and a "How it works" aside. Done today's hint says "older tasks are in the archive".
- Desktop: an archived task opens in the normal task screen, read-only: no Cancel, Remove record, route change or other move. A cancelled task offers "Copy into a new task", which opens New task prefilled with its description and images.
- The fake factory archives, lists and filters as the server does.
- No worktree cleanup on archiving: every move to closed or cancelled already removes the worktree first, or refuses / blocks when work would be lost.
- Out (task `archive-cost-stats`): Took and Cost columns, cost/duration sorts, group cost totals, "Last 30 days" stats, "Where the money went".

## Capabilities

### New Capabilities

- `desktop-archive`: the Archive screen of the desktop app.

### Modified Capabilities

- `task-lifecycle`: the archived rule, lists without archived tasks, the archived list, `archived` in the task view.
- `http-api`: the archive route.
- `cli`: `list --archived`, its flags and its text.
- `desktop-board`: the Archive link in the top bar.
- `desktop-board-sections`: Done today's hint.
- `desktop-task-screen`: archived tasks read-only; copy a cancelled task.
- `desktop-shell`: the fake factory's archive.

## Impact

- `crates/factory-core`: `Ending`, `ArchivePage`, `Archive`, `ArchiveCounts`; `Task::{ended_at, ending, is_archived}`; `Clock::start_of_today`; `TaskLister` takes the clock, drops archived tasks, fills `TaskSummary.archived`; `ArchiveFinder` service; `Query::Archive`, `Reply::Archive`; `ArchiveView`, `ArchivedTaskView`, `ArchiveCountsView`; `TaskView.archived`.
- `crates/factory-server`: `GET /projects/{p}/archive`; `RequestQuery.{search, outcome, offset}`.
- `crates/factory-cli`: `list --archived --offset --limit`.
- `apps/desktop`: `api/` (types, HTTP and fake factories, seed), new `archive/` screen and logic, `app/useArchive.ts`, `App.tsx` and `app-context.ts` routes, `board/TopBar.tsx`, `board/DoneTodaySection.tsx`, `task/TaskAside.tsx`, `task/TaskScreen.tsx`, `dialogs/NewTaskDialog.tsx`, `app/moves.ts`.
- `e2e-tests`: a helper that backdates a task's end; an archive spec.
- Stored files: none changed. No new dependencies.
- Docs: `docs/server.md`, `docs/desktop-app.md`.

```mermaid
---
title: "Modules the change touches (green = new, yellow = changed, plain = unchanged caller)"
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  subgraph core[factory-core]
    task[domain/task: task.rs, ending, archive, archive_page]:::changed
    clock[shared/clock.rs]:::changed
    lister[services/task_lister.rs]:::changed
    finder[services/archive_finder.rs]:::new
    api[api: query, queries, reply]:::changed
    views[views: archive_view, task_view]:::changed
  end
  subgraph server[factory-server]
    http[http/projects.rs + dto.rs]:::changed
  end
  subgraph cli[factory-cli]
    list[cli/list.rs + mod.rs]:::changed
  end
  subgraph desktop[apps/desktop]
    dapi[api: factory, http, fake]:::changed
    screen[archive/ArchiveScreen + useArchive]:::new
    board[board/TopBar + DoneToday]:::changed
    taskscreen[task/TaskAside + TaskScreen]:::changed
    dialog[dialogs/NewTaskDialog]:::changed
  end
  http --> api
  list --> api
  api --> finder
  api --> lister
  finder --> task
  lister --> clock
  screen --> dapi
  taskscreen --> dialog
```

## Complexity

**Level:** high · touches core, server, CLI, desktop and e2e; a new screen and a rule that hides tasks from every list.

## Evidence

- `factory list --archived` and `curl …/archive?limit=2` output against a server on a temporary `FACTORY_HOME` with a backdated cancelled task, and `factory list` without it.
- Screenshots of the board's top bar with "Archive", the Archive screen (chips, groups, a row), an archived task read-only, and New task prefilled from a cancelled task.

## Manual checks for the reviewer

- In the Tauri window, the Archive screen's look against the design artboard (spacing, chips, aside): visual judgement.
