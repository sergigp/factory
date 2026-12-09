## ADDED Requirements

### Requirement: Readable documents
The documents SHALL be set for reading: a plan document's markdown at 15px with line height 1.7, 16px between blocks, its section headings at 18px; the lines of Tasks, Questions, Findings and Route at 15px. Text between backquotes in a task, a question, an answer, a finding's summary or a route's reason SHALL be shown as code (monospace on a light ground), the backquotes left out; a backquote left open SHALL be shown as it is. Every document SHALL be titled at 15px over a rule.

#### Scenario: Code in a task
- **WHEN** a line of `tasks.md` reads "Add `--json` to `list`"
- **THEN** the Tasks document shows "--json" and "list" as code, and no backquote

## MODIFIED Requirements

### Requirement: Task screen frame
The task screen SHALL show the board's top bar (project menu, Board and Archive tabs with the Board tab current and its needs-you badge, Settings, New task; see `desktop-board`); the Board tab SHALL go back to the board. The screen SHALL show no breadcrumb. Neither the top bar nor the main column SHALL show the task's title or where it stands outside the state card. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on task number 12 titled "Due dates for todos"
- **THEN** the top bar's "Board" tab is current, there is no breadcrumb, and the side reads "#12" and the title "Due dates for todos"

#### Scenario: Back to the board
- **WHEN** the user clicks the "Board" tab on a task
- **THEN** the board is shown

#### Scenario: Status said once
- **WHEN** a task queued "2 of 2" for an agent, or one an agent is building, is opened
- **THEN** the top bar shows neither "Waiting for an agent: 2 of 2 in the queue", "Agent is building", "Waiting on you" nor "Next ›"

### Requirement: Task details beside the task
The side SHALL start with the task's "#<number>" in muted text on its own line (left out while it has none), then its title, or its description while it has none, without a trailing ",", ":" or ";", as a level 1 heading (18px, line height 1.3) with the full description as its tooltip. The side SHALL NOT show the task's slug, its branch nor its description: Your request shows the description.

#### Scenario: Details
- **WHEN** a task number 32 with slug `add-due-dates` titled "Due dates" is opened
- **THEN** the side reads "#32" then the heading "Due dates", and nowhere "add-due-dates"

#### Scenario: Branch named otherwise
- **WHEN** a task with slug `add-due-dates` on branch `feature/due-dates` is opened
- **THEN** the side reads neither "add-due-dates" nor "feature/due-dates"

#### Scenario: Untitled task
- **WHEN** a task with no title, described "Add due dates to todos, and a filter:", is opened
- **THEN** the side's heading reads "Add due dates to todos, and a filter"

#### Scenario: Entry from another day
- **WHEN** the latest activity entry is from 3 December at 14:50 and today is 4 December
- **THEN** its row in the side's Activity section reads "3 Dec 14:50"

### Requirement: Findings panel
The findings panel SHALL be headed "<n> finding(s) need(s) your decision" and show each finding awaiting decision with id, summary, severity, category, its location as a line of code and "At stake: <risk>" when given, offering "Fix it", "Leave it" and "The code is right, change the plan", the recommendation marked "· recommended" and preselected ("Fix it" without one). An optional comment SHALL be offered. Other findings SHALL be listed under "Already settled · <n>" as the Findings document lists them.

#### Scenario: Settled table
- **WHEN** a task has fixed and left findings
- **THEN** they are listed under "Already settled" each with its id, its severity and status chips ("Fixed", "Left"), its category, its summary and its location as code

### Requirement: Checks panel
For a task whose need is blocked (blocked without questions, findings or a plan gap), the Needs you card SHALL be titled "<Phase> stopped: <reason>", add "The last attempt failed: <checks>." when known, and offer a Checks section that never runs by itself. "Run the checks now" SHALL ask the factory for the phase's gate checks, reading "Running the checks in the worktree…" while disabled; a failure SHALL be shown as a danger notice in the section. Checks SHALL be listed one per line, a green tick in a circle before a passed one and a red cross before a failed one, the failed one's name in red, then the output of each failed check.

#### Scenario: Run the checks
- **WHEN** the user clicks "Run the checks now"
- **THEN** each check is listed with a tick or a cross, the output of each failed check is shown, and the button becomes "Run checks again"

### Requirement: Timeline in the Logs tab
The Sessions and logs document SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as "Times in the Logs tab" says it, its phase as a badge in a column of its own so the sentences line up, and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in the failure red; a gate as "Checks passed" or "Checks failed: <failed names>", in the failure red when failed. A failure to read it as a danger notice.

#### Scenario: Session that reported nothing
- **WHEN** a building session exited with status 1 after 75 seconds without reporting
- **THEN** its row shows the "Building" badge and reads "Building agent: the agent exited with status 1, 1m 15s, reported nothing" with "Open log"

#### Scenario: Task just added
- **WHEN** a task just added is opened on Sessions and logs
- **THEN** it lists one row, with the "Backlog" badge, "Task added to the backlog."

### Requirement: Gate rounds in the Logs tab
A gate round SHALL be one line of Sessions and logs, its phase's badge and "Checks passed" or "Checks failed: <failed names>"; its checks SHALL be in the Checks document.

#### Scenario: Open a failed round
- **WHEN** a building round failed on lint
- **THEN** Sessions and logs shows the "Building" badge and "Checks failed: lint" in red, and no list of checks

### Requirement: Times in the Logs tab
Sessions and logs and the Checks document SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

#### Scenario: Yesterday
- **WHEN** today is 4 December 2026 and an entry is at 3 December 2026, 18:02
- **THEN** its time reads "3 Dec 18:02"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** its time reads "28 Nov 2025 09:15"

### Requirement: Tokens in the usage
Each usage row SHALL say its output tokens and its cache-write tokens in columns of their own, each count under 1,000 as is, under a million in thousands with one decimal and "k", and above in millions with one decimal and "M".

#### Scenario: Building tokens
- **WHEN** the building sessions used 60,323 output tokens and 224,848 cache-write tokens
- **THEN** the Building row reads "60.3k" output tokens and "224.8k" cache write

#### Scenario: Large and small counts
- **WHEN** a phase used 512 output tokens and 1,250,000 cache-write tokens
- **THEN** its row reads "512" and "1.3M"

### Requirement: Route beside the task
For a task with a `route`, the Route document SHALL show, under its title, "Merge" with a chip "Merges alone" (green) or "Needs a person" (amber), "set by you" when a person set it, "Complexity" with a chip of its level when reported, and "Why" with the route's reasons as a list. Except on a closed, cancelled, archived or unknown-phase task, it SHALL offer, beside its title, "Needs a person" when the route is `auto` and "Can merge alone" when it is `human`, each asking the factory to set the route (`POST …/route` with `{route}`), disabled while it asks; a refusal coded `human-route-required` SHALL be shown as a passing notice with its message, any other in the banner. The route SHALL NOT be shown under Actions.

#### Scenario: Human route with reasons
- **WHEN** the user selects Route on a task in review with route `human` for `touches migrations/0003_due.sql (migrations/**)` and complexity `medium`
- **THEN** the document reads "Needs a person", that reason, the complexity "medium", and offers "Can merge alone"

#### Scenario: Force a person
- **WHEN** the user clicks "Needs a person" in the Route document of a task whose route is `auto`
- **THEN** the app posts `{"route": "human"}` to the task's `route`, and the route reads "Needs a person" "set by you" once the task updates

#### Scenario: Auto refused
- **WHEN** the user clicks "Can merge alone" and the factory refuses with `human-route-required` "the route stays human: touches migrations/0003_due.sql (migrations/**)"
- **THEN** that message is shown as a passing notice and no refusal banner appears

#### Scenario: No route yet
- **WHEN** a task in building is opened
- **THEN** the list has no Route row and the side shows no route

### Requirement: Back to the Archive
A task opened from the Archive SHALL show the top bar with the Archive tab current, going back to the Archive; the Board tab SHALL still go to the board.

#### Scenario: Back
- **WHEN** the user opens an archived task from the Archive and clicks the "Archive" tab
- **THEN** the Archive screen is shown again

### Requirement: Task screen layout
The task screen SHALL show, under its top bar, the state card and the documents in the main column, and the fact side on the right, in every state, the backlog included. The main column SHALL have 20px padding on top, 32px on the sides and 48px at the bottom, with 16px between state card and documents. The documents SHALL be a 208px list, a 24px gap, then the document card. The side SHALL be 340px wide with 24px padding and 24px between its sections. The screen SHALL draw only with the design library's colours and blocks: amber only for a human's move, green only for a live agent or something done, red only for failures and for "Cancel task" and "Delete task", a phase's colours for where the task is, greys for the rest, and an ink primary button.

#### Scenario: Task at work
- **WHEN** a task an agent is building is opened
- **THEN** the screen shows the state card, the document list with the selected document beside it, and the fact side

#### Scenario: Backlog task
- **WHEN** a backlog task is opened
- **THEN** the screen shows the "Not started" card, the document list with Your request selected, and the request beside it

#### Scenario: Same spacing in every state
- **WHEN** a running, a needs-you, a closed and a backlog task are opened in turn at the same window size
- **THEN** the document list starts at the same x and is 208px wide in each, and the side is 340px wide in each

### Requirement: Needs you card
The Needs you card SHALL be amber, headed "Needs you · <phase> is paused" (the phase in lower case), or "Needs you · the plan waits for your verdict" for need plan and "Needs you · the pull request waits for your approval" for need approve, with "waiting <elapsed>" on the right (elapsed since the task's `updated_at`). Under it SHALL be the need's form: the questions (see "Questions panel"), the findings panel, the plan-gap panel with "Your decision", the checks panel with "Your answer", "Your verdict", or "Approve" with "Open pull request" after the route line "Route · <route> · <reasons>" when the task has a route. A task blocked in merging SHALL show its blocked reason and "Close if merged" in this card.

#### Scenario: Blocked in publishing
- **WHEN** a task blocked in publishing on a check, with no question, finding or plan gap, waiting for 18 minutes, is opened
- **THEN** the card reads "Needs you · publishing is paused" and "waiting 18 m", with the checks panel and "Your answer"

#### Scenario: Plan to judge
- **WHEN** a task in ready-to-build is opened
- **THEN** the card reads "Needs you · the plan waits for your verdict" and offers "Approve plan, start building"

#### Scenario: Pull request to approve
- **WHEN** a task in review waiting for approval, with route `human` for "above your auto-merge level", is opened
- **THEN** the card reads "Needs you · the pull request waits for your approval", "Route · Needs a person · above your auto-merge level", with "Approve" and "Open pull request"

### Requirement: Card for every other need
For needs agent-idle, not-ready, review, merging, queued, paused, limited and nothing, the state card SHALL be neutral, with a title and a sentence:
- agent-idle: "No agent is running", the task's `problem` or "The task is ready for an agent, and none was started.", and "Start agent", which asks the factory to run the task;
- not-ready: "The project is not ready", "No agent starts in it until it has:" and the missing items, no "Start agent";
- review: "In review", the review status sentence, the route line when the task has a route, "Open pull request" and "Check now", which asks the factory to run the task;
- merging: "Merging", the route line when the task has a route, and "Open pull request";
- queued: "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.";
- paused: "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.";
- limited: "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it);
- nothing: where the task stands, as the board's status line says it.
The route line SHALL read "Route · <Merges alone|Needs a person>", " (set by you)" when a person set it, then " · <reasons>" joined by "; ". A closed or cancelled task SHALL show the closed card instead (see "Closed state card"). An archived task's card SHALL offer no button but "Open PR".

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the card shows "No agent is running", that problem and "Start agent", neutral

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the card shows "The project is not ready" and the 5 missing playbooks, and no "Start agent"

#### Scenario: Queued
- **WHEN** a building task second of two in the scheduler's queue is opened
- **THEN** the card reads "Waiting for an agent" and "2 of 2 in the queue. An agent starts on it when one is free."

#### Scenario: Check now
- **WHEN** the user clicks "Check now" on a task in review
- **THEN** the factory is asked to run the task

#### Scenario: Route in review
- **WHEN** a task in review with route `auto` and no reason is opened
- **THEN** the card reads "Route · Merges alone"

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the card is the closed card and the word "Closed" appears in it at most once

### Requirement: Documents
Beside the selected document the screen SHALL show the list "Documents", its rows under the headings Request, Plan, Decisions, Proof, Usage and Agents (11px, uppercase, weight 700, grey `#8a8a92`), in this order: Your request; Proposal, Design, Specs, Tasks; Questions, Findings, Route; Checks, Changes; Cost and tokens; Sessions and logs, Activity. A row SHALL be left out while its document has nothing and no placeholder applies (see "Document counts"), and a heading with no row left SHALL be left out. Rows SHALL be 32px tall with radius 6, the name on the left, lined up with the headings, and the count on the right in tabular figures; a row's ground SHALL reach 8px left of its name. Clicking a row SHALL select it (`aria-current`) and show its document in a white card beside the list; the selected row SHALL be a white card with a 1px border, a light shadow and weight 600. A placeholder row ("after planning", "not found") SHALL be greyed and not selectable. There SHALL be no Pull request document: the state card and the side link to the pull request.

#### Scenario: Task at work
- **WHEN** a building task with proposal, design, two spec files and tasks, two answered questions, no finding, a worktree with changes, a pull request, sessions and activity is opened
- **THEN** the list reads Your request, Proposal, Design, Specs, Tasks, Questions, Findings, Checks, Changes, Cost and tokens, Sessions and logs, Activity under their headings, with no Route and no Pull request

#### Scenario: Backlog task
- **WHEN** a backlog task with two images is opened
- **THEN** the list reads Your request "2 images" (selected), Proposal "after planning" greyed, and Activity

#### Scenario: Select a document
- **WHEN** the user clicks "Tasks"
- **THEN** "Tasks" is the current row and the Tasks document is shown

### Requirement: Document counts
Each row SHALL say on its right, muted unless said otherwise: Your request "<n> image(s)" (nothing without images); Proposal "after planning" grey before the task has a plan, in the backlog and in planning; Specs the number of its files; Tasks "<done> of <total>", green and bold when all are done; Questions "<k> open · <n>" amber while any is open, "<n> answered", or "none" once the task left the backlog without a question; Findings "<n> · <k> to decide" amber while any awaits a decision, "<n> · live" while the task is in verification, "<n> · all decided", or "none yet" without a finding before the task is closed or cancelled, "none" after; Route "needs a person" or "merges alone"; Checks "<k> failing" red, "passed" green and bold, or "not run yet" grey; Changes "<n> file(s)"; Cost and tokens the total cost; Sessions and logs the number of sessions; Activity nothing.

#### Scenario: Open question
- **WHEN** a task asked 10 questions, one of them open
- **THEN** the Questions row reads "1 open · 10" in amber

#### Scenario: Build done
- **WHEN** the plan's `tasks.md` has 12 checkbox lines, all ticked
- **THEN** the Tasks row reads "12 of 12" in bold green

#### Scenario: Last round failed
- **WHEN** the task's latest gate round failed on one check
- **THEN** the Checks row reads "1 failing" in red

#### Scenario: Nothing decided yet
- **WHEN** a building task with no question and no finding is opened
- **THEN** the Questions row reads "none" and the Findings row "none yet", both muted

#### Scenario: Merged pull request
- **WHEN** a closed task whose pull request merged is opened
- **THEN** the list has no Pull request row, and the closed card offers "Open PR"

### Requirement: Tasks document
The Tasks document SHALL be headed "Tasks" with muted "tasks.md · <done> of <total> done", show a grey progress bar of the ticked checkbox lines of the plan's `tasks.md`, then its checklist grouped under its level 2 headings (15px, bold), each item a box that cannot be changed, ticked (a white tick on grey) when done and empty when open, the item's text in the text colour either way, and offer "Open in VS Code" or "Open on GitHub" as the plan documents do. Nothing in it SHALL be green.

#### Scenario: Grouped checklist
- **WHEN** `tasks.md` has "## Walking skeleton" with one ticked item and "## Behaviour" with one ticked and one open item
- **THEN** the document reads "tasks.md · 2 of 3 done", lists the group "Walking skeleton" with its item ticked, and "Behaviour" with one ticked and one empty box, and the progress bar is at 2 of 3

### Requirement: Questions document
The Questions document SHALL list every question the task asked, open and answered, in the order asked, each with its id as a chip and its text (15px, weight 600), then under it, indented on a light ground with a grey left edge, "Answer" and the chosen option's text or the answer as written, or "Not answered yet" muted when open, with 20px above and below each question and a rule between them. When a question was answered SHALL NOT be shown: the app does not receive it.

#### Scenario: Some open
- **WHEN** a task asked 4 questions and 3 are open
- **THEN** the Questions row reads "3 open · 4" and the document lists Q1 with its answer and Q2 to Q4 as "Not answered yet"

### Requirement: Findings document
The Findings document SHALL list every finding of the task under "Findings of verification · <n>", one block each: its id, a chip of its severity (red for critical and high, orange for medium, grey otherwise), a chip of its status ("Fixed" green, "Needs your decision" amber, "To fix" blue, "Plan must change" red, "Left" and "Unknown" grey) and its category; then its summary (15px); then its location as a line of code.

#### Scenario: Decided findings
- **WHEN** a task has 4 findings, all fixed or left, and the user selects Findings
- **THEN** the row reads "4 · all decided" and the document lists the 4, each with its severity and status chips and its location as code

### Requirement: Checks document
The Checks document SHALL be titled "Checks" and list the task's gate rounds, latest first, each open in a bordered block: its phase's badge, "Checks passed" in green or "Checks failed" in red, its time on the right, then its checks as the checks panel lists them, with the output of each failed one. Under them it SHALL offer "Run them now" with "Run the checks now", as the checks panel does. It SHALL be listed once the task has a worktree, reading "not run yet" while it has no gate round.

#### Scenario: Not run yet
- **WHEN** a building task with a worktree and no gate round is opened
- **THEN** the Checks row reads "not run yet" and its document says "The checks have not run yet." with "Run the checks now"

#### Scenario: Failed round
- **WHEN** a building round failed on lint and passed build and test
- **THEN** the document shows the "Building" badge, "Checks failed", ticks before build and test, a cross before lint, and lint's output, without a click

### Requirement: Cost and tokens document
The Cost and tokens document SHALL show a table with the columns Phase, Agent time, Cost, Output tokens and Cache write: one row per phase that has an agent session, in pipeline order, its phase as a badge, then a bold "Total" row; each with the summed run time of its sessions ("<1 m", "23 m", "1 h 5 m"), the summed cost and its tokens (see "Tokens in the usage" and "Usage not yet known"), the figures right-aligned in tabular figures. Its row in the list SHALL read the total cost, ending with "+" when a session has no cost yet. It SHALL be listed only while the task has a session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** the table lists "Planning" with "12 m" and "$4.23", "Building" with "1 h 5 m" and "$7.40", then "Total" with "1 h 17 m" and "$11.63", and the row reads "$11.63"

### Requirement: Activity document
The Activity document SHALL list the task's whole activity in the board's rows (see `desktop-task-activity`). It SHALL be listed while the task has an activity entry.

#### Scenario: Failed attempts
- **WHEN** the user selects Activity on a task whose last three building sessions exited with status 1
- **THEN** it shows three rows "Agent started Building", each with its day and time, and no group

### Requirement: Phase and status beside the task
Under the title, the side SHALL show the task's phase badge, 26px tall with 13px text, and its status: "● waiting on you · <elapsed since updated_at>" in amber when its need waits on the human; "● agent running · <elapsed since agent_started_at>" in green when an agent runs it (the time left out when unknown); "not started · added <when>" in the backlog ("added yesterday", "added 3 d ago"); nothing for a closed or cancelled task, whose card says how it ended; and where the task stands, as the board's status line says it, in grey otherwise.

#### Scenario: Waiting on you
- **WHEN** a task blocked with a question for 18 minutes is opened
- **THEN** the side reads the phase badge and "● waiting on you · 18 m" in amber

#### Scenario: Backlog
- **WHEN** a backlog task added yesterday is opened
- **THEN** the side reads "Backlog" and "not started · added yesterday"

#### Scenario: Merged
- **WHEN** a task whose pull request merged on 7 December is opened
- **THEN** the side reads "Closed" under the title and nothing after it

#### Scenario: Cancelled
- **WHEN** a task cancelled on 6 December is opened
- **THEN** the side reads "Cancelled" under the title and nothing after it

### Requirement: Phases beside the task
The side SHALL show the list "Phases": backlog, planning, ready-to-build, building, verification and publishing, then review, revise and merging once the task entered them, then closed or cancelled when it is there; each with a dot in its phase's colour and its label, in rows 30px tall with 4px between them. Each phase the task was in SHALL show the time it spent there, summed over each stay from the history (the current stay up to now), as whole days, hours and minutes with the zero parts left out ("1 d", "26 m", "1 h 12 m"), "<1 m" under a minute. The current phase of a live task SHALL be bold, with a halo, and `aria-current="step"`; phases not reached SHALL be greyed with no time. On a closed or cancelled task, only the phases it was in SHALL be listed, all as done, with no current phase; its Closed or Cancelled row SHALL show the date and time it got there ("7 Dec 16:30") instead of a duration, not bold.

#### Scenario: Back in planning
- **WHEN** a task spent 1 day in the backlog, 20 minutes in planning, 10 minutes in ready-to-build, was sent back and has been in planning again for 6 minutes
- **THEN** "Phases" reads Backlog "1 d", Planning "26 m" (current), Ready to build "10 m", then Building, Verification and Publishing greyed

#### Scenario: Merged
- **WHEN** a task closed on 7 December at 16:30 went through review and merging
- **THEN** "Phases" lists every phase through Merging with its time, then Closed with "7 Dec 16:30", none bold nor `aria-current`, and no Revise

#### Scenario: Cancelled while building
- **WHEN** a task cancelled on 6 December at 10:05 while building is opened
- **THEN** "Phases" lists Backlog, Planning, Ready to build and Building with their times, then Cancelled with "6 Dec 10:05", and no Verification nor Publishing

### Requirement: Latest activity beside the task
The side SHALL show an "Activity" section with the latest 4 rows of the task's activity, as the board's rows say them (see `desktop-task-activity`), and "All activity ▸", which selects the Activity document. It SHALL be left out while the task has no activity entry. The side SHALL NOT show the task's cost: the closed card and Cost and tokens do.

#### Scenario: All activity
- **WHEN** the user clicks "All activity ▸" beside a task
- **THEN** the Activity document is selected

#### Scenario: Latest four
- **WHEN** a task has 6 activity entries
- **THEN** the side's Activity section lists the 4 newest

#### Scenario: Phase move
- **WHEN** the latest entry moved the task from planning to ready-to-build
- **THEN** its row shows the "Planning" and "Ready to build" badges with "→" between them, and "waits for you"

### Requirement: Closed state card
A closed or cancelled task SHALL show the closed card, with a 4px top border in its phase's colour, its outcome line on top and, under a divider, its figures: agent time (the sum of its sessions), cost, its route ("Merges alone" or "Needs a person", labelled "route", or "route, set by you" when a person set it; left out without a route), and "<n> findings" with "all decided" (left out without a finding).

#### Scenario: Merged task
- **WHEN** a task merged on 7 December at 16:30, with 1 h 16 m of sessions costing $11.45 and 9 decided findings, is opened
- **THEN** the card reads "✓ Merged", "7 Dec 16:30", "Open PR", then "1 h 16 m" agent time, "$11.45" cost and "9 findings" "all decided"

#### Scenario: Merged alone
- **WHEN** a merged task whose route was `auto` is opened
- **THEN** its figures include "Merges alone" "route"

### Requirement: Outcome line of a closed task
The closed card's first line SHALL read "✓ Merged" (15px, 700, green) when the pull request merged, else "Closed"; then muted "<day month> <time>" of the move that closed it; then "Open PR" on the right when there is a pull request. It SHALL NOT say how the pull request merged nor what happened to the worktree and branch. A cancelled task's SHALL read "✕ Cancelled" muted, then "by you · <day month>", plus " · branch kept" when the task says its cancel kept its branch (`kept_branch`, see `http-api`).

#### Scenario: Merge base unknown
- **WHEN** a task merged with `squash` on 7 December at 16:30 whose plan was not found is opened
- **THEN** the line reads "7 Dec 16:30", without "squashed" nor "worktree and branch removed"

#### Scenario: Cancelled task
- **WHEN** a task cancelled from building on 6 December (`kept_branch` set), with no pull request, is opened
- **THEN** the card reads "✕ Cancelled", "by you · 6 Dec · branch kept", no "Open PR", and its agent time and cost

#### Scenario: Cancelled in the backlog
- **WHEN** a task cancelled in the backlog on 6 December (no `kept_branch`) is opened
- **THEN** the card reads "by you · 6 Dec", without "branch kept"

#### Scenario: Open PR
- **WHEN** the user clicks "Open PR" on the closed card
- **THEN** the pull request's URL is opened outside the app

## REMOVED Requirements

### Requirement: Comments panel
**Reason**: The Pull request document that showed it is dropped; the pull request is one click away from the state card and the side.
**Migration**: Read the comments on GitHub.

### Requirement: Pull request document
**Reason**: It repeated the side's pull request card and the closed card's "Open PR".
**Migration**: None: the side's card and "Open PR" stay.

### Requirement: Cost beside the task
**Reason**: The closed card and Cost and tokens already say the cost.
**Migration**: Select Cost and tokens.
