## Why

Feedback on the polished task screen: it says things twice (the merge line and cost in the side and the card, a breadcrumb under the Board tab, a Pull request document beside the card's "Open PR"), its documents are hard to read (small markdown, green task lists, a findings table, collapsed gate rounds with Pass/Fail, a usage list), and its activity looks nothing like the board's.

## What Changes

- **Side**: phase badges lose their dot everywhere (as on the board) and the side's phase badge is bigger; an ended task shows only its phase under the title (the card says how it ended); more room between the Phases rows; no Cost section. **BREAKING** (UI): "Cost … total/so far" and "Detail ▸" are gone from the side.
- **Activity**: the task's activity is its timeline in the board's one-line rows (day and time, what happened, phases as badges), in the side (latest 4) and in the Activity document; a session's row opens its log, other rows' notes are their tooltip. The board's rows show the day too ("9 Dec 10:14"). **BREAKING** (UI): actor labels, day headings, failed-attempt groups and "more"/"less" notes are gone.
- **Document list**: rows' text lines up with the group headings; a green count is bold.
- **Navigation**: no breadcrumb; the Board tab (or the Archive tab, current for a task opened from the Archive) goes back.
- **Header card**: a merged task's line is only its date and time; the closed card adds the route; the approve and the review and merging cards say the route.
- **Documents**: markdown at 15px with more spacing; backquoted text as code in tasks, questions, findings and route reasons; Tasks with neutral ticks, not green; Questions with spacing and the answer set apart; Findings as a list with severity and status chips and the location as code; Route as facts and reasons; Checks with every round open, its phase badge and a tick or cross per check; Cost and tokens as a table with phase badges; Sessions and logs with phase badges. **BREAKING** (UI): the Pull request document (and its comments) is dropped.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-task-screen`: frame, side, documents, header cards, layout.
- `desktop-task-activity`: the task's activity is its timeline in the board's rows.
- `desktop-board-activity`: rows show the day with the time; the task screen shares the rows.
- `desktop-board-sections`: a phase badge has no dot anywhere in the app.

## Complexity

**Level:** low · presentation only, no server or API change.

## Evidence

Screenshots of the task screen with `npm run dev:fake`: a merged task (side, Tasks, Cost and tokens, Sessions and logs), a task to approve (Route), a blocked task (Checks), a task with findings and one with answered questions, the Activity document, and the board's Activity column.
