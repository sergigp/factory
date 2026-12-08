# Proposal

## Why

The board showed only the tasks that ended today, and the Archive showed the same kind of task in a different design (a table with headings, other columns, no phase badge). PR #68 keeps ended tasks on the board for 3 days and gives the board and the Archive one row design; the specs still describe the old behaviour.

## What Changes

- A closed or cancelled task is archived once it ended before the start of the day 2 days before today (server's local time): it stays on the board for 3 days, today included. `factory list` and the board's routes keep it for those days.
- The board section "Done today" becomes "Done recently" and lists the tasks of those 3 days.
- Done recently and the Archive show the same row: phase badge, title, cost, how and when it ended, pull request button. The ended text names the day: "✓ Merged at 14:01" today, "✓ Merged yesterday at 14:01", "✕ Cancelled on Dec 6th at 14:01".
- The Archive is no longer a table: no column headings, no Agent time, Outcome or Closed columns, no "›" on hover. The title opens the task (the row as a whole no longer does), as on the board.
- Archive groups under "Newest first": one per local day for the last 14 days ("Fri, Dec 5th"), then one per month. "Yesterday", "This week" and "Last week" are gone.
- The Archive heading has no hint and no board link; the aside has no "How it works" note; the "Sort" control looks like the app's compact buttons. The empty Archive says "Tasks closed or cancelled more than 3 days ago show here."

## Capabilities

### New Capabilities

### Modified Capabilities
- `task-lifecycle`: archived means ended before the board's 3 days; lists keep tasks of those days.
- `desktop-board-sections`: "Done recently" replaces "Done today": its days, its header, its rows (shared with the Archive).
- `desktop-archive`: frame without hint or note, rows as Done recently's, per-day groups, sort control look, empty text.
- `desktop-board`: the top bar never shows a "done recently" count.
- `desktop-board-activity`: the narrow-window scenario names "Done recently".
- `desktop-task-screen`: the "Remove record" scenario names "Done recently".
- `desktop-shell`: the fake factory archives with the same 3-day rule and its Archive shows day groups.

## Impact

- `crates/factory-core`: when a task is archived (`archived` in task views, `factory list`, `GET /tasks`, the archived list).
- `apps/desktop`: board sections, the Done recently section, the Archive screen, a shared done row, the fake factory.
- No HTTP route, CLI verb or stored-file change; only which tasks the existing ones leave out.

```mermaid
---
title: Modules the change touches
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    archived[archived rule]:::changed
    lister[task lists]
    archive[archived list]
  end
  subgraph desktop[apps/desktop]
    sections[board sections]:::changed
    done[Done recently]:::changed
    row[shared done row]:::new
    screen[Archive screen]:::changed
    table[grouped table]:::removed
    fake[fake factory]:::changed
  end
  lister --> archived
  archive --> archived
  done --> row
  screen --> row
  sections --> done
```
Colours: green = new, yellow = changed, red = removed, plain = unchanged.
