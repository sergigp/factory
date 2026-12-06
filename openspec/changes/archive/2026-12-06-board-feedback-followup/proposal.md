## Why

The board shipped in #53 is hard to scan: tasks have no short handle, Backlog and Closed chips read as plain gray, the Activity column dumps whole notes in bold (17 lines for one finding report), its filters wrap, PR references cannot be opened, and the Claude usage label shows one window and vanishes at its reset. This follow-up fixes that feedback against the design ("Board" and "Claude usage widget · states" artboards).

## What Changes

- Every task gets a short number per project (`#n`), assigned in sequence at creation and stored in its record; existing tasks are numbered by creation date. Task views and activity entries carry `number`.
- The board shows `#n` before every task title (Needs you, Running, Pull requests, Queue, Not started, Done today, Activity) and in the task screen's header; every row and title opens the task.
- Backlog and Closed get their own chip colours, Closed distinct from Cancelled, in the design library.
- Activity rows become compact: time, `#n` and title (regular weight) on line one; phase chip and a short text on line two; the whole row opens the task. Notes are not shown; "N question(s)" and "N finding(s) need a decision" reasons get short human wording.
- Activity filters keep one font weight whether pressed or not and fit one line; the sidebar is 400 px wide.
- Every PR reference is a link that opens the pull request ("PR #53 ↗"); Done today drops the redundant "✓ closed" / "✕ cancelled" text.
- Task titles in lists are regular weight; section headers stay bold.
- A Claude usage widget in the sidebar, above Activity, replaces the top bar label: "5-hour window" and "Weekly" rows with percent, bar and reset, "as of <time>", amber at 80 %, red with "Agents paused until …" at a limit, "—" once a window passed its reset.
- **BREAKING** (server ↔ board, same repo): the scheduler status's `claude_usage` becomes `{as_of, five_hour, seven_day}`, each window `{percent, resets_at, status}`; it is kept past resets and saved in `FACTORY_HOME/claude-usage.json` so a restarted server still shows it.
- The fake factory and the e2e fake agent print both windows and `written_at`.

## Capabilities

### New Capabilities
- `task-numbers`: the per-project task number: allocation, numbering of existing tasks, where it is exposed.
- `desktop-claude-usage`: the sidebar Claude usage widget and its states.

### Modified Capabilities
- `scheduler`: `claude_usage` shape, both windows, kept past resets and saved.
- `desktop-board`: top bar without the usage label; sidebar width; chip colours; regular-weight titles; scheduler polling scenario.
- `desktop-board-activity`: compact rows, short wording, clickable rows, filters on one line.
- `desktop-board-sections`: `#n` before titles; Done today ending text and PR links.
- `desktop-task-screen`: `#n` in the task screen's header.

## Impact

- `crates/factory-core`: task domain (`TaskNumber`, `Task.number`), task creation, a numbering service and API entry, activity, Claude usage parsing and views.
- `crates/factory-server`: scheduler usage state, a file repository for the saved usage, numbering at start.
- `apps/desktop`: board sections, activity column, new usage widget, task screen header, `App.css` tokens, fake factory.
- `e2e-tests`: fake agent's usage event; build-progress and happy-path specs.

## Complexity

**Level:** medium · many small UI changes plus a stored-format addition (task number, saved usage) and a breaking `claude_usage` shape.

## Evidence

Screenshots of the board (light, 1440 px) showing `#n` titles, Backlog/Closed chips, compact Activity with filters on one line, Done today "PR #n ↗" links, and the Claude usage widget in its normal, amber, limited and "—" states (driven by the fake factory); a terminal excerpt of `GET /api/scheduler` with the new `claude_usage`.

## Manual checks for the reviewer

- In the Tauri window, a "PR #n ↗" link opens the pull request in the system browser: the native shell is out of the headless browser's reach.
- Visual judgement that the new Backlog and Closed colours read as status chips and sit well in the palette.
