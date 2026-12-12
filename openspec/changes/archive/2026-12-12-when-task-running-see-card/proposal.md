## Why

On a Running card only the title and the small "Open task" link open the task; the rest of the card is dead, and a building task's progress is a small muted line ("plan task 6 of 10") that is easy to miss.

## What Changes

- A click anywhere on a Running card opens the task screen, except on its own controls ("Full log", image thumbnails), which keep doing their own thing. The title button stays the keyboard way in.
- The "Open task" link of the Running card is removed.
- A building task with a known plan progress shows a progress bar with "<done>/<total> tasks" in the card head, replacing "plan task <i> of <n>". Other phases keep "round <n>".
- The task screen's "Agent running" card is unchanged (it keeps "plan task <i> of <n>").

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `desktop-board-sections`: Running cards are clickable as a whole, lose "Open task", and show build progress as a bar with "<done>/<total> tasks".
- `desktop-board`: the "Board follows a build" scenario reads the new progress text; the "Text links" requirement no longer names "Open task".

## Complexity

**Level:** low · one desktop component, one small UI primitive, CSS and an e2e step; no server change.

## Evidence

A screenshot of the board with a building Running card showing the progress bar and "1/3 tasks", next to a planning card showing "round 1".
