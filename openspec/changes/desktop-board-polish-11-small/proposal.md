# Proposal

## Why

The board and the task screen say things twice, colour a queued task like a running one, hide failed agent sessions behind "reported nothing" and print absolute log paths. Twelve small frontend fixes make what a task waits for readable at a glance.

## What Changes

Frontend only (`apps/desktop`): no change to the binary, the HTTP API or the agent skills.

Board
- Card titles (columns, Closed and the "Waiting on you" strip) clamp to 2 lines, drop a trailing `,` `:` `;`, and keep the full description as tooltip.
- A card shows one time: the status line's phase time. The "<n> min ago" line goes; backlog cards keep "Added <ago>", closed and cancelled cards their date.
- A queued task ("Waiting for an agent: …") is drawn in the neutral tone, not the agent's blue.
- A "Waiting on you" strip card is at most 420px wide.
- A cancelled card in Closed has a muted "Cancelled" tag next to its title and is quieter than a closed one.

Task screen
- The status sentence leaves the top bar and the overview heading; the phase chip and the side's box say it. A running agent and a usage-limit wait get a side box too.
- The side's box is amber only when the move is the human's; neutral while queued, paused or limited, blue while an agent runs.
- An agent session that ended without reporting reads "<Phase> · Failed: <reason>" in the danger colour.
- A history entry whose note ends "; its log is <path>" shows the sentence without the path and an "Open log" link; entries from another day show their date (no longer cut by the time column's width).
- The side shows the slug once when the branch has the same name.
- The plan viewer lists only markdown files, no hidden ones, and opens on `proposal.md` when there is one.
- The top bar's "Next" reads "Next waiting" and shows only when another task waits on the human.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: task status tone of a queued task, task cards (title clamp and trim, one time, cancelled tag), waiting strip card width.
- `desktop-task-screen`: frame (no status in the top bar), walking through what waits ("Next waiting"), overview (no status heading), plan viewer (markdown files only, proposal first), agent sessions (failed wording), task details (slug once), history (log link, dates), moves beside the task (box per state, tone).

## Impact

- `apps/desktop/src/board/`: `task-text.ts`, `TaskCard.tsx`, `WaitingStrip.tsx`.
- `apps/desktop/src/task/`: `TaskScreen.tsx`, `TaskAside.tsx`, `ChecksPanel.tsx` (`Sessions`), `PlanViewer.tsx`, new `plan-files.ts`.
- `apps/desktop/src/App.css`.
- `e2e-tests/tests/cancel.spec.js`: one step added.
- No HTTP API, CLI or stored-file change.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph board["apps/desktop board/"]
    tasktext["task-text.ts"]:::changed
    card["TaskCard.tsx"]:::changed
    strip["WaitingStrip.tsx"]:::changed
    boardc["Board.tsx"]
  end
  subgraph task["apps/desktop task/"]
    screen["TaskScreen.tsx"]:::changed
    aside["TaskAside.tsx"]:::changed
    checks["ChecksPanel.tsx"]:::changed
    viewer["PlanViewer.tsx"]:::changed
    planfiles["plan-files.ts"]:::new
    logs["LogsTab.tsx"]
  end
  css["App.css"]:::changed
  cancel["CancelDialog.tsx"]
  boardc --> card
  boardc --> strip
  card --> tasktext
  strip --> tasktext
  screen --> tasktext
  aside --> tasktext
  checks --> tasktext
  logs --> tasktext
  cancel --> tasktext
  viewer --> planfiles
  screen --> viewer
  screen --> aside
```

## Evidence

- A screenshot of the board with sample data: a queued card in grey, a running card in blue, a card with no "min ago" line, a clamped title, a 420px waiting card and a cancelled card with its tag.
- A screenshot of a task screen: no status in the top bar or heading, the side box in its tone, a failed session row, a history entry with "Open log" and a date, the slug once, the plan viewer opened on `proposal.md`, and "Next waiting".

## Manual checks for the reviewer

- In the Tauri window (`scripts/run-desktop.sh`), the same board and task screen look as in the browser: titles clamp to 2 lines and the colours read as described.
