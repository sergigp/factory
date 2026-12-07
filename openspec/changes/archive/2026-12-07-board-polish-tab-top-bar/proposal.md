## Why

Parts of the board read badly: the top bar's counts sentence repeats the sections, Archive and Settings look like bare links, phase badges carry a useless dot and stretch to their column, "PR #60" clashes with task numbers, rows hide what a task cost, and Activity repeats a phase badge on every row and its `#n` does not look clickable. The target is `board-design.png` (task attachments).

## What Changes

- Top bar: no counts sentence; project switcher with a letter mark, a divider, a **Board | Archive** segmented `nav` (Board current, amber needs-you badge hidden at 0), a 32px ⚙ Settings icon button, "+ New task".
- Phase badges on the board (sections and Activity): no dot, as wide as their text (20px tall, 11px/600, radius 4), left-aligned in a fixed 104px column; Done today shows a cancelled task's Cancelled badge.
- Pull request references on the board become an outlined button "GitHub mark PR ↗" (26px tall, tooltip "Open the pull request on GitHub") in its own column; "Open PR ↗" at normal button height on the Needs you approval card. No PR number on the board. **BREAKING** for the board only: "PR #<n> ↗" links stay on the task screen and the Archive.
- Done today: "✓ Merged" (green) or "✕ Cancelled" (grey) in place of the "Merged" label.
- Task titles: the `#n` before the title in muted text.
- Cost: right-aligned, muted, tabular, before the time on Pull requests, Queue and Done today rows; beside the time on Running cards ("21 m · $9.40"); never on Not started; nothing while unknown.
- Activity rows: time · `#n` (blue, 600, fixed width) · event. A phase move shows two phase badges `[from] → [to]` and an optional grey note; any other event is text only, amber for needs-you events, red for failures. Hover shows the ground colour, radius 6 and a ›.
- Server: every task view carries `cost_usd`, the task's recorded agent cost in dollars, null while its record has no usage.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: top bar, project menu button, text links.
- `desktop-board-sections`: task titles, phase badge, Needs you approval card, running cards, pull request rows, queue rows, not started rows, done today rows, pull request links.
- `desktop-board-activity`: activity row layout and what a row says.
- `task-usage`: cost in the task view.

## Complexity

**Level:** medium · many small UI edits across every board section plus one additive field in the task JSON; easy to review piece by piece but wide.

## Evidence

Screenshots of the board in a headless browser served by `factory serve` over a seeded FACTORY_HOME: the top bar (Board tab with and without the badge), each section with costs and PR buttons, Done today with a merged and a cancelled task, and the Activity column with a phase move row, a needs-you row, a failure row and a hovered row.
