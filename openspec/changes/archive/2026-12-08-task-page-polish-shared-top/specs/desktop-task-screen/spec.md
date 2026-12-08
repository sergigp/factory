## MODIFIED Requirements

### Requirement: Task screen frame
The task screen SHALL show the board's top bar (project menu, Board and Archive tabs with the Board tab current and its needs-you badge, Settings, New task; see `desktop-board`). At the top of the main column it SHALL show the breadcrumb "‹ Board / #<number>" ("#<number>" left out while the task has none), "‹ Board" going back to the board. Neither the top bar nor the breadcrumb SHALL show the task's title or where it stands. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on task number 12 titled "Due dates for todos"
- **THEN** the top bar's "Board" tab is current, the breadcrumb reads "‹ Board / #12", and the side reads "#12" and the title "Due dates for todos"

#### Scenario: Back to the board
- **WHEN** the user clicks "‹ Board" in the breadcrumb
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
- **THEN** its time in the side's Activity section reads "3 Dec 14:50"

### Requirement: Cancel and remove
The side's Actions SHALL offer "Cancel task" for any task not in the backlog, closed or cancelled, which opens the cancel dialog, and "Delete task" for a task in the backlog, which removes it. Neither SHALL be offered for a closed or cancelled task, nor for an archived one. Deleting SHALL need no confirmation, go back to the board on success and stay on the task with the refusal otherwise.

#### Scenario: Task in progress
- **WHEN** a building task is opened
- **THEN** "Cancel task" is offered, and not "Delete task"

#### Scenario: Backlog task
- **WHEN** a backlog task is opened and the user clicks "Delete task"
- **THEN** the factory is asked to remove the task (`DELETE …/tasks/<slug>`) and the board is shown

#### Scenario: Closed task
- **WHEN** a task closed today is opened
- **THEN** neither "Cancel task", "Delete task" nor "Remove record" is offered

#### Scenario: Archived task
- **WHEN** a task cancelled last week is opened
- **THEN** neither "Cancel task", "Delete task" nor "Remove record" is offered

### Requirement: Route beside the task
For a task with a `route`, the Route document SHALL show "Merges alone" or "Needs a person", "(set by you)" when a person set it, the route's reasons as a list, and its complexity when reported ("Complexity: <level>"). Except on a closed, cancelled, archived or unknown-phase task, it SHALL offer "Needs a person" when the route is `auto` and "Can merge alone" when it is `human`, each asking the factory to set the route (`POST …/route` with `{route}`), disabled while it asks; a refusal coded `human-route-required` SHALL be shown as a passing notice with its message, any other in the banner. The route SHALL NOT be shown under Actions.

#### Scenario: Human route with reasons
- **WHEN** the user selects Route on a task in review with route `human` for `touches migrations/0003_due.sql (migrations/**)` and complexity `medium`
- **THEN** the document reads "Needs a person", that reason, "Complexity: medium", and offers "Can merge alone"

#### Scenario: Force a person
- **WHEN** the user clicks "Needs a person" in the Route document of a task whose route is `auto`
- **THEN** the app posts `{"route": "human"}` to the task's `route`, and the route reads "Needs a person (set by you)" once the task updates

#### Scenario: Auto refused
- **WHEN** the user clicks "Can merge alone" and the factory refuses with `human-route-required` "the route stays human: touches migrations/0003_due.sql (migrations/**)"
- **THEN** that message is shown as a passing notice and no refusal banner appears

#### Scenario: No route yet
- **WHEN** a task in building is opened
- **THEN** the list has no Route row and the side shows no route

### Requirement: Archived task is read-only
A task whose view says `archived` SHALL open in the normal task screen with every document and detail, and without any control that moves or changes it: no button in the state card but "Open PR", no Actions, no route switch, no request editing, no image attach or removal. Links that only open something (the pull request, a log, a diagram, a plan file on GitHub) SHALL stay.

#### Scenario: Merged last week
- **WHEN** a task merged last week with a human route is opened from the Archive
- **THEN** its documents and the closed card with "Open PR" are shown, and no button switches its route or removes it

#### Scenario: Closed today
- **WHEN** a task closed today is opened from Done recently
- **THEN** it has no Actions and no "Remove record", as any closed task

### Requirement: Back to the Archive
A task opened from the Archive SHALL read "‹ Archive / #<number>" in its breadcrumb, "‹ Archive" going back to the Archive; the top bar's Board tab SHALL still go to the board.

#### Scenario: Back
- **WHEN** the user opens an archived task from the Archive and clicks "‹ Archive"
- **THEN** the Archive screen is shown again

### Requirement: Task screen layout
The task screen SHALL show, under its top bar, the breadcrumb, the state card and the documents in the main column, and the fact side on the right, in every state, the backlog included. The main column SHALL have 20px padding on top, 32px on the sides and 48px at the bottom, with 16px between breadcrumb, state card and documents. The documents SHALL be a 208px list, a 24px gap, then the document card. The side SHALL be 340px wide with 24px padding and 24px between its sections. The screen SHALL draw only with the design library's colours and blocks: amber only for a human's move, green only for a live agent or something done, red only for failures and for "Cancel task" and "Delete task", a phase's colours for where the task is, greys for the rest, and an ink primary button.

#### Scenario: Task at work
- **WHEN** a task an agent is building is opened
- **THEN** the screen shows the breadcrumb, the state card, the document list with the selected document beside it, and the fact side

#### Scenario: Backlog task
- **WHEN** a backlog task is opened
- **THEN** the screen shows the "Not started" card, the document list with Your request selected, and the request beside it

#### Scenario: Same spacing in every state
- **WHEN** a running, a needs-you, a closed and a backlog task are opened in turn at the same window size
- **THEN** the document list starts at the same x and is 208px wide in each, and the side is 340px wide in each

### Requirement: Card for every other need
For needs agent-idle, not-ready, review, merging, queued, paused, limited and nothing, the state card SHALL be neutral, with a title and a sentence:
- agent-idle: "No agent is running", the task's `problem` or "The task is ready for an agent, and none was started.", and "Start agent", which asks the factory to run the task;
- not-ready: "The project is not ready", "No agent starts in it until it has:" and the missing items, no "Start agent";
- review: "In review", the review status sentence, "Open pull request" and "Check now", which asks the factory to run the task;
- merging: "Merging" and "Open pull request";
- queued: "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.";
- paused: "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.";
- limited: "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it);
- nothing: where the task stands, as the board's status line says it.
A closed or cancelled task SHALL show the closed card instead (see "Closed state card"). An archived task's card SHALL offer no button but "Open PR".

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

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the card is the closed card and the word "Closed" appears in it at most once

### Requirement: Documents
Beside the selected document the screen SHALL show the list "Documents", its rows under the headings Request, Plan, Decisions, Proof, Usage and Agents (11px, uppercase, weight 700, grey `#8a8a92`), in this order: Your request; Proposal, Design, Specs, Tasks; Questions, Findings, Route; Checks, Changes, Pull request; Cost and tokens; Sessions and logs, Activity. A row SHALL be left out while its document has nothing and no placeholder applies (see "Document counts"), and a heading with no row left SHALL be left out. Rows SHALL be 32px tall with radius 6, the name on the left and the count on the right in tabular figures. Clicking a row SHALL select it (`aria-current`) and show its document in a white card beside the list; the selected row SHALL be a white card with a 1px border, a light shadow and weight 600. A placeholder row ("after planning", "not found") SHALL be greyed and not selectable.

#### Scenario: Task at work
- **WHEN** a building task with proposal, design, two spec files and tasks, two answered questions, no finding, a worktree with changes, no pull request, sessions and activity is opened
- **THEN** the list reads Your request, Proposal, Design, Specs, Tasks, Questions, Findings, Checks, Changes, Cost and tokens, Sessions and logs, Activity under their headings, with no Route and no Pull request

#### Scenario: Backlog task
- **WHEN** a backlog task with two images is opened
- **THEN** the list reads Your request "2 images" (selected), Proposal "after planning" greyed, and Activity

#### Scenario: Select a document
- **WHEN** the user clicks "Tasks"
- **THEN** "Tasks" is the current row and the Tasks document is shown

### Requirement: Document counts
Each row SHALL say on its right, muted unless said otherwise: Your request "<n> image(s)" (nothing without images); Proposal "after planning" grey before the task has a plan, in the backlog and in planning; Specs the number of its files; Tasks "<done> of <total>", green when all are done; Questions "<k> open · <n>" amber while any is open, "<n> answered", or "none" once the task left the backlog without a question; Findings "<n> · <k> to decide" amber while any awaits a decision, "<n> · live" while the task is in verification, "<n> · all decided", or "none yet" without a finding before the task is closed or cancelled, "none" after; Route "needs a person" or "merges alone"; Checks "<k> failing" red, "passed" green, or "not run yet" grey; Changes "<n> file(s)"; Pull request "merged" green when merged, else "#<number>"; Cost and tokens the total cost; Sessions and logs the number of sessions; Activity nothing.

#### Scenario: Open question
- **WHEN** a task asked 10 questions, one of them open
- **THEN** the Questions row reads "1 open · 10" in amber

#### Scenario: Build done
- **WHEN** the plan's `tasks.md` has 12 checkbox lines, all ticked
- **THEN** the Tasks row reads "12 of 12" in green

#### Scenario: Last round failed
- **WHEN** the task's latest gate round failed on one check
- **THEN** the Checks row reads "1 failing" in red

#### Scenario: Nothing decided yet
- **WHEN** a building task with no question and no finding is opened
- **THEN** the Questions row reads "none" and the Findings row "none yet", both muted

#### Scenario: Merged pull request
- **WHEN** a closed task whose pull request merged is opened
- **THEN** the Pull request row reads "merged" in green

### Requirement: Plan documents
Proposal, Design and Specs SHALL render, as GitHub-flavoured markdown with diagrams, the plan's `proposal.md`, `design.md`, and every other plan file but `tasks.md` (the files under `specs/` and any other, by path), each headed by its file name. While the task has a worktree they SHALL offer "Open in VS Code" on the shown file (path under the task's worktree unless the factory gave an absolute path; a failure said as a passing notice); a plan read from a branch of a task with a pull request SHALL offer "Open on GitHub" on the file instead. A plan read from elsewhere than the task's worktree plan folder SHALL say where in one muted line (see "Plan of an ended task"). Specs with more than one file SHALL offer one button per file, labelled by its path without the plan folder, the first selected; the file chosen SHALL stay chosen while the task is read again.

#### Scenario: Two spec files
- **WHEN** the plan has `specs/a/spec.md` and `specs/b/spec.md` and the user selects Specs
- **THEN** the Specs row reads "2", and buttons `specs/a/spec.md` (selected) and `specs/b/spec.md` are shown with `specs/a/spec.md` rendered

#### Scenario: Choice kept on a new read
- **WHEN** the user shows `specs/b/spec.md` and the task is read again
- **THEN** `specs/b/spec.md` is still the file shown

#### Scenario: Archived proposal on GitHub
- **WHEN** a merged task with pull request `https://github.com/acme/todo/pull/31` has its plan read from `openspec/changes/archive/2026-12-07-board-polish` on `main`, and the user clicks "Open on GitHub" on Proposal
- **THEN** `https://github.com/acme/todo/blob/main/openspec/changes/archive/2026-12-07-board-polish/proposal.md` is opened

### Requirement: Tasks document
The Tasks document SHALL be headed "Tasks" with muted "tasks.md · <done> of <total> done", show a progress bar of the ticked checkbox lines of the plan's `tasks.md`, green when all are done, then its checklist grouped under its level 2 headings, each item a checkbox that cannot be changed, ticked ones in green, and offer "Open in VS Code" or "Open on GitHub" as the plan documents do.

#### Scenario: Grouped checklist
- **WHEN** `tasks.md` has "## Walking skeleton" with one ticked item and "## Behaviour" with one ticked and one open item
- **THEN** the document reads "tasks.md · 2 of 3 done", lists the group "Walking skeleton" with its item checked, and "Behaviour" with one checked and one unchecked item, and the progress bar is at 2 of 3

### Requirement: Phase and status beside the task
Under the title, the side SHALL show the task's phase badge and its status: "● waiting on you · <elapsed since updated_at>" in amber when its need waits on the human; "● agent running · <elapsed since agent_started_at>" in green when an agent runs it (the time left out when unknown); "not started · added <when>" in the backlog ("added yesterday", "added 3 d ago"); "✓ merged <day month>" in green for a closed task whose pull request merged, "closed <day month>" muted for another closed task, "✕ cancelled <day month>" muted for a cancelled task, the date being when the task entered its phase; and where the task stands, as the board's status line says it, in grey otherwise.

#### Scenario: Waiting on you
- **WHEN** a task blocked with a question for 18 minutes is opened
- **THEN** the side reads the phase badge and "● waiting on you · 18 m" in amber

#### Scenario: Backlog
- **WHEN** a backlog task added yesterday is opened
- **THEN** the side reads "Backlog" and "not started · added yesterday"

#### Scenario: Merged
- **WHEN** a task whose pull request merged on 7 December is opened
- **THEN** the side reads "Closed" and "✓ merged 7 Dec" in green, and "Closed" nowhere else in the side but the Phases list

#### Scenario: Cancelled
- **WHEN** a task cancelled on 6 December is opened
- **THEN** the side reads "Cancelled" and "✕ cancelled 6 Dec" muted

### Requirement: Pull request beside the task
For a task with a pull request that is neither closed nor cancelled, the side SHALL show, right under its header, a card "Pull request #<number>" with a badge "Open", "Merged" or "Closed" from its `pull_request_status`, each CI check as "✓ <name>", "✕ <name>" or "○ <name>" (passed, failed, pending or skipped), the review ("No review yet", "Approved", "Changes requested"), "branch up to date" or "branch behind its base", and "Open on GitHub ↗". Without a known status it SHALL show only the title and "Open on GitHub ↗". Without a pull request, and on a closed or cancelled task (whose closed card has "Open PR"), there SHALL be no card.

#### Scenario: Open with a failing check
- **WHEN** a task's pull request #48 is open, its checks `tests` passed and `ci green` failed, with no review and its branch up to date
- **THEN** the card reads "Pull request #48", "Open", "✓ tests", "✕ ci green", "No review yet" and "branch up to date"

#### Scenario: Closed task
- **WHEN** a closed task with a merged pull request is opened
- **THEN** the side has no pull request card

### Requirement: Phases beside the task
The side SHALL show the list "Phases": backlog, planning, ready-to-build, building, verification and publishing, then review, revise and merging once the task entered them, then closed or cancelled when it is there; each with a dot in its phase's colour and its label. Each phase the task was in SHALL show the time it spent there, summed over each stay from the history (the current stay up to now), as whole days, hours and minutes with the zero parts left out ("1 d", "26 m", "1 h 12 m"), "<1 m" under a minute. The current phase of a live task SHALL be bold, with a halo, and `aria-current="step"`; phases not reached SHALL be greyed with no time. On a closed or cancelled task, only the phases it was in SHALL be listed, all as done, with no current phase; its Closed or Cancelled row SHALL show the date and time it got there ("7 Dec 16:30") instead of a duration, not bold.

#### Scenario: Back in planning
- **WHEN** a task spent 1 day in the backlog, 20 minutes in planning, 10 minutes in ready-to-build, was sent back and has been in planning again for 6 minutes
- **THEN** "Phases" reads Backlog "1 d", Planning "26 m" (current), Ready to build "10 m", then Building, Verification and Publishing greyed

#### Scenario: Merged
- **WHEN** a task closed on 7 December at 16:30 went through review and merging
- **THEN** "Phases" lists every phase through Merging with its time, then Closed with "7 Dec 16:30", none bold nor `aria-current`, and no Revise

#### Scenario: Cancelled while building
- **WHEN** a task cancelled on 6 December at 10:05 while building is opened
- **THEN** "Phases" lists Backlog, Planning, Ready to build and Building with their times, then Cancelled with "6 Dec 10:05", and no Verification nor Publishing

### Requirement: Cost beside the task
While the task has a session, the side SHALL show "Cost" with the total cost and "so far", or "total" on a closed or cancelled task, ending with "+" when a session has no cost yet, and "Detail ▸", which selects Cost and tokens.

#### Scenario: Detail
- **WHEN** the user clicks "Detail ▸" beside a task that cost $38.32
- **THEN** the Cost and tokens document is selected

#### Scenario: Ended task
- **WHEN** a closed task that cost $11.45 is opened
- **THEN** the side's Cost reads "$11.45 total"

### Requirement: Actions beside the task
At the bottom of the side, under a top border, "Actions" SHALL hold 34px buttons of one style in a two-column grid: "Open in VS Code" (opening the task's worktree) when the task has a worktree, then "Cancel task", for any task neither in the backlog, closed nor cancelled; "Delete task" alone for a task in the backlog. A single button SHALL take the full width. "Cancel task" and "Delete task" SHALL be outlined in red. A closed, cancelled, archived or unknown-phase task SHALL have no Actions.

#### Scenario: Task at work
- **WHEN** a building task with a worktree is opened
- **THEN** Actions offers "Open in VS Code" and "Cancel task" side by side at equal width

#### Scenario: Backlog
- **WHEN** a backlog task is opened
- **THEN** Actions offers only "Delete task", at full width

#### Scenario: No worktree
- **WHEN** a task queued for planning without a worktree is opened
- **THEN** Actions offers only "Cancel task", at full width

#### Scenario: Closed or cancelled
- **WHEN** a closed or a cancelled task is opened
- **THEN** the side has no Actions section

### Requirement: Latest activity beside the task
The side SHALL show an "Activity" section with the latest 4 activity entries in their short form (see `desktop-task-activity`), each with its time, a phase move showing both phase labels as "<from> → <to>", and "All activity ▸", which selects the Activity document. It SHALL be left out while the task has no activity entry.

#### Scenario: All activity
- **WHEN** the user clicks "All activity ▸" beside a task
- **THEN** the Activity document is selected

#### Scenario: Latest four
- **WHEN** a task has 6 activity entries
- **THEN** the side's Activity section lists the 4 newest

#### Scenario: Phase move
- **WHEN** the latest entry moved the task from planning to ready-to-build
- **THEN** its row shows the "Planning" and "Ready to build" labels with "→" between them

## ADDED Requirements

### Requirement: Closed state card
A closed or cancelled task SHALL show the closed card, with a 4px top border in its phase's colour, its outcome line on top and, under a divider, its figures: agent time (the sum of its sessions), cost, and "<n> findings" with "all decided" (left out without a finding).

#### Scenario: Merged task
- **WHEN** a task merged with `squash` on 7 December at 16:30, its plan read from `main`, with 1 h 16 m of sessions costing $11.45 and 9 decided findings, is opened
- **THEN** the card reads "✓ Merged", "7 Dec 16:30 · squashed into main · worktree and branch removed", "Open PR", then "1 h 16 m" agent time, "$11.45" cost and "9 findings" "all decided"

### Requirement: Outcome line of a closed task
The closed card's first line SHALL read "✓ Merged" (15px, 700, green) when the pull request merged, else "Closed"; then muted "<day month> <time> · <squashed|merged|rebased> into <branch> · worktree and branch removed", " into <branch>" only when the plan's source branch is known; then "Open PR" on the right when there is a pull request. A cancelled task's SHALL read "✕ Cancelled" muted, then "by you · <day month>", plus " · branch kept" when the task says its cancel kept its branch (`kept_branch`, see `http-api`).

#### Scenario: Merge base unknown
- **WHEN** a task merged with `squash` on 7 December at 16:30 whose plan was not found is opened
- **THEN** the line reads "7 Dec 16:30 · squashed · worktree and branch removed"

#### Scenario: Cancelled task
- **WHEN** a task cancelled from building on 6 December (`kept_branch` set), with no pull request, is opened
- **THEN** the card reads "✕ Cancelled", "by you · 6 Dec · branch kept", no "Open PR", and its agent time and cost

#### Scenario: Cancelled in the backlog
- **WHEN** a task cancelled in the backlog on 6 December (no `kept_branch`) is opened
- **THEN** the card reads "by you · 6 Dec", without "branch kept"

#### Scenario: Open PR
- **WHEN** the user clicks "Open PR" on the closed card
- **THEN** the pull request's URL is opened outside the app

### Requirement: Route document
A task with a `route` SHALL list "Route" under Decisions, opening the Route document (see "Route beside the task").

#### Scenario: Route row
- **WHEN** a task in review with route `auto` is opened
- **THEN** the list has "Route" reading "merges alone" under Decisions, and selecting it shows the route with "Needs a person"

### Requirement: Plan of an ended task
A plan read from elsewhere than the task's worktree plan folder (the plan's `source`, see `http-api`) SHALL be said at the top of Proposal, Design, Specs and Tasks in one muted line: "Read from <folder>/ on <branch>." or "Read from <folder>/ in the worktree." A closed or cancelled task that had been planned (its history left planning) and whose plan has no file SHALL list Proposal, Design, Specs and Tasks greyed with "not found", not selectable.

#### Scenario: Merged task read from the archive
- **WHEN** a merged task's plan comes with source folder `openspec/changes/archive/2026-12-07-board-polish` on branch `main`, and the user selects Tasks
- **THEN** the Tasks document says "Read from openspec/changes/archive/2026-12-07-board-polish/ on main." and lists its checklist

#### Scenario: Plan not found
- **WHEN** a merged task whose plan has no file is opened
- **THEN** Proposal, Design, Specs and Tasks are listed greyed with "not found", and clicking one changes nothing

#### Scenario: Never planned
- **WHEN** a task cancelled in the backlog is opened
- **THEN** the list has no Plan heading

## REMOVED Requirements

### Requirement: Walking through what waits
**Reason**: The task screen now uses the board's shared top bar, which the designs show without "<i> of <n> waiting on you · Next ›".
**Migration**: Go back to the board with "‹ Board" or the Board tab and open the next task from Needs you.

### Requirement: Copy a cancelled task
**Reason**: Closed and cancelled tasks have no Actions (decided in planning, Q2).
**Migration**: Start a new task from "+ New task" and paste the cancelled task's request.
