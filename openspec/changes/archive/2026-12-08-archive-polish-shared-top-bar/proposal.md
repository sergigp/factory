## Why

The Archive still has its old header ("‹ Board" button, title squeezed into the bar, Archive and Settings as plain links), "This week" mixes yesterday with older days, "Took" does not say it is agent time, rows do not look clickable, and the sidebar shows phases at 0% and offers copying a cancelled task, a feature we dropped. The target is `archive-design.png` (task attachments).

## What Changes

- Top bar: the board's own top bar (project menu, divider, **Board | Archive** tabs, ⚙ Settings, + New task), one component for both screens, with **Archive** current on the Archive and the Board tab's amber needs-you badge. **BREAKING** (UI): the "‹ Board" button and the bar's title and hint are gone.
- Page heading at the top of the main column, in the board's section-heading style: **Archive** · "tasks closed or cancelled before today · today's are on the board", "board" a link to the board.
- Groups under "Newest first": **Yesterday**, **This week** (earlier days since Monday), **Last week**, then one per month; empty groups hidden; headers keep "· n tasks · $cost".
- Columns: "Took" renamed **Agent time** with the tooltip "Time agents spent on the task"; fixed table layout with fixed widths for every column but Task; a narrow last column for the ›.
- Rows: the whole row opens the task (click, or focus and Enter); hover gives the ground colour and shows ›; the PR button opens only the pull request; cancelled tasks' titles in muted text.
- Sidebar: legend entries as an 8px square (radius 2) in the phase colour, the name, then the percentage in muted text; phases whose share rounds to 0% left out; "How it works" loses "A cancelled task can be copied into a new one."

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-archive`: screen frame (top bar, heading, note), rows, groups, where the money went.

## Complexity

**Level:** low · desktop-only UI changes on one screen plus reuse of the board's top bar; no API, storage or Rust change.

## Evidence

Screenshots of the Archive in a headless browser (the fake sample or `factory serve` over a seeded FACTORY_HOME), next to `archive-design.png`: the top bar with Archive current and the Board badge, the page heading, the Yesterday / This week / Last week / month groups, a hovered row with its ›, a cancelled row, and the sidebar legend.

## Manual checks for the reviewer

- Compare the Archive with `archive-design.png` side by side: spacing, column widths and the muted cancelled titles are visual judgement no tool asserts.
