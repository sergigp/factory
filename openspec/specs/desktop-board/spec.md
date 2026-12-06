# desktop-board Specification

## Purpose
The board view of the factory's front end (the same React app runs in the desktop window and as the web board the server serves): one project's tasks by phase, what waits on the human, the project menu, the empty project, the new task and cancelled tasks dialogs, and the moves offered from the board. The factory's own rules (which moves are legal, slug derivation) are in `task-lifecycle`; this spec covers only how the board presents and invokes them.

## Requirements

### Requirement: Project on screen
The board SHALL show one project at a time. Before any project is selected it SHALL show the first project the factory lists; a selected project that is no longer listed SHALL fall back to the first one.

#### Scenario: First project shown
- **WHEN** the board loads with projects `todo-cli`, `yarrtube`
- **THEN** the board of `todo-cli` is shown

### Requirement: No board to show
In place of the board the app SHALL show "Loading…" while loading, "Could not load the board: <message>" when the board cannot be read, and "The factory is not set up for any repository yet. Run `factory init` in one." when the factory lists no project; the last two SHALL offer a Settings button.

#### Scenario: Server unreachable
- **WHEN** the board cannot be read
- **THEN** "Could not load the board: <message>" is shown with a Settings button that opens the settings dialog

#### Scenario: No project
- **WHEN** the factory lists no project
- **THEN** the app tells the user to run `factory init` in a repository, with a Settings button

### Requirement: Top bar
The board's top bar SHALL show, from left to right: the agents at work (see "Agents at work in the top bar"), then, on the right, the Claude usage when it is known (see "Claude usage in the top bar"), a "Queue" button, the project menu, a "Settings" link and a "New task" button. The Queue button SHALL read "Queue · <n>", n being how many tasks of every project wait in the scheduler's queue, or "Queue" while the scheduler's status is not known, and SHALL open the Queue dialog (see `desktop-queue`). It SHALL NOT show the brand "Factory", a count of tasks in progress or per phase, nor a count or a link for cancelled tasks. The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its right edge, and lies wholly inside the viewport

#### Scenario: Counts
- **WHEN** a project has 1 task in planning, 1 ready to build, 2 building, 1 in verification and 1 cancelled task
- **THEN** the top bar shows no "tasks in progress" text, no per-phase breakdown and no "1 cancelled"

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but no agent is at work in any project
- **THEN** the top bar starts with "No agent at work", and shows no "0 tasks in progress"

#### Scenario: Layout
- **WHEN** the board of a project is shown, an agent is at work and the Claude usage is known
- **THEN** the top bar has no "Factory" brand, starts with the agents at work, and ends with the Claude usage, the Queue button, the project menu, "Settings" and "New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue
- **THEN** the top bar shows "Queue · 3", and clicking it opens the Queue dialog

#### Scenario: Top bar actions
- **WHEN** the user clicks "Settings" or "New task"
- **THEN** the settings dialog or the new task dialog opens

### Requirement: Project could not be read
When the factory reports an error for the project on screen, the board SHALL show "Could not read this project: <error>" above its content.

#### Scenario: Project error
- **WHEN** the project on screen carries an error
- **THEN** a danger notice "Could not read this project: <error>" is shown

### Requirement: Phase columns
The board SHALL show one column per phase in the order Backlog, Planning, Ready to build, Building, Verification, Publishing, Review, Revise, Merging, Closed, each headed "<Phase> · <count>". Cancelled tasks SHALL appear in the Closed column, together with the closed ones, and count in its heading. Within a column, cards SHALL be ordered by last update, latest first. A column with no tasks SHALL be folded into a narrow rail labelled "<Phase>, no tasks".

#### Scenario: Ordering
- **WHEN** two tasks are in Building
- **THEN** the one updated last is on top

#### Scenario: Empty column folds
- **WHEN** no task is in Publishing
- **THEN** the Publishing column is shown folded, headed "Publishing · 0"

#### Scenario: Cancelled tasks in Closed
- **WHEN** a project has 3 closed tasks and 2 cancelled tasks
- **THEN** the Closed column is headed "Closed · 5" and holds the five cards, latest update first

#### Scenario: Review loop columns
- **WHEN** one task is in review, one in revise and one in merging
- **THEN** they are in the Review, Revise and Merging columns, between Publishing and Closed

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; blocked with a `plan_gap` → plan-gap; other blocked → blocked; backlog → start; ready-to-build → plan; review waiting for `approval` → approve; review → review; merging → merging; else agent if an agent is running, not-ready if its project is not ready, and otherwise from the scheduler's queue entry for the task (see `scheduler`): agent-idle if it has a problem, paused if it is paused, limited if the scheduler's `usage_limit_resets_at` is set, queued if it is there, agent-idle if it is not there or the scheduler's status cannot be read. A task SHALL count as waiting on the human when its need is questions, findings, plan-gap, blocked, plan, approve, not-ready or agent-idle. A task without `plan_gap` (as from a server older than the field) SHALL be read as having none, and one without `waiting_for` as waiting for nothing.

#### Scenario: Blocked with questions
- **WHEN** a task is blocked and has 2 open questions and findings to decide
- **THEN** its need is questions

#### Scenario: Blocked by a plan gap
- **WHEN** a planning task is blocked, has no open questions and its `plan_gap` is `{ "from": "building", "reason": R }`
- **THEN** its need is plan-gap and it waits on the human

#### Scenario: Agent's move with no agent
- **WHEN** a building task is not blocked, no agent runs for it, its project is ready and the scheduler does not list it
- **THEN** it waits on the human (agent-idle)

#### Scenario: Agent's move in a project that is not ready
- **WHEN** a planning task is not blocked, no agent runs for it and its project is not ready
- **THEN** its need is not-ready and it waits on the human

#### Scenario: Backlog is not waiting
- **WHEN** a task is in the backlog
- **THEN** it is not counted as waiting on the human

#### Scenario: Queued for an agent
- **WHEN** a building task is not blocked, no agent runs for it, and it is second of three in the scheduler's queue with no problem, not paused
- **THEN** its need is queued and it does not wait on the human

#### Scenario: Paused
- **WHEN** a building task's queue entry is paused
- **THEN** its need is paused and it does not wait on the human

#### Scenario: Waiting for the usage limit
- **WHEN** a building task is in the scheduler's queue with no problem, not paused, and the scheduler's `usage_limit_resets_at` is set
- **THEN** its need is limited and it does not wait on the human

#### Scenario: In review
- **WHEN** a task in review waits for `checks`
- **THEN** its need is review and it does not wait on the human

#### Scenario: Waiting for an approval
- **WHEN** a task in review waits for `approval`
- **THEN** its need is approve and it waits on the human

#### Scenario: Revise agent at work
- **WHEN** an agent runs a task in revise
- **THEN** its need is agent

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need. When the task's phase time is known, the line SHALL end with " · <phase time>", the phase time being the task's `phase_clock` `seconds` plus, while its `since` is set, the time since `since`. A task blocked on a human therefore shows a time that does not move until a human answers. The line SHALL be in the human's tone for a need that waits on the human, in the agent's tone (blue) only for an agent at work, and in the neutral tone otherwise, a queued task included.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, plan-gap, blocked, plan, agent, not-ready, agent-idle, queued, paused, approve, merging or start, and its phase time is not known
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: decide how the plan changes", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request|revising the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Waiting on you: approve the pull request", "Merging the pull request", "Not started"

#### Scenario: Review status lines
- **WHEN** a task's need is review and it waits for `checks`, for `mergeability`, or for nothing named
- **THEN** its status reads "In review: waiting for CI", "In review: waiting for GitHub to check for conflicts" or "In review: the factory watches the pull request", in the neutral tone

#### Scenario: Queued in the neutral tone
- **WHEN** a building task is second of two in the scheduler's queue and no agent runs for it
- **THEN** its status "Waiting for an agent: 2 of 2 in the queue" is in the neutral tone, not the agent's blue

#### Scenario: Waiting for the usage limit
- **WHEN** a task's need is limited, the scheduler's `usage_limit_resets_at` is today at 19:30 local time, and its phase time is not known
- **THEN** its status reads "Waiting: the Claude usage limit resets at 19:30" (the reset time as the app's clock times say it: "3 Dec 19:30" on another day), in neutral tone

#### Scenario: Idle with a problem
- **WHEN** a task's need is agent-idle and it has a `problem` P
- **THEN** its status reads "Waiting on you: P"

#### Scenario: Agent at work for a while
- **WHEN** an agent builds a task whose `phase_clock` is `{ "seconds": 600, "since": <55 minutes ago> }`
- **THEN** its status reads "Agent is building · 1 h 05 min"

#### Scenario: Phase time stopped while waiting on you
- **WHEN** a verification task waits on 2 findings and its `phase_clock` is `{ "seconds": 2400, "since": null }`
- **THEN** its status reads "Waiting on you: 2 findings to decide · 40 min", whatever the time

### Requirement: Task cards
Each card SHALL show the task's title, or its description while it has none, as a button that opens the task screen, clamped to 2 lines, without a trailing ",", ":" or ";", and with the full description as its tooltip. A card whose task has no title and whose `title_pending` is true SHALL instead be a skeleton: a spinner and "Naming the task…", with no description, no status line and no action; a task without `title_pending` (as from a server older than the field) SHALL be read as not pending. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A cancelled card SHALL be shown quieter still, with a muted "Cancelled" tag next to its title and "Cancelled <day> <Mon>", the day of its last update. A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line as their only time, with no time since the last update. Waiting cards SHALL be highlighted. A card of a task in review, revise or merging SHALL show its route, "Merges alone" or "Needs a person". Only cards of tasks in review, revise or merging ("Open pull request") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min", no "<n> min ago" line, and offers no button

#### Scenario: Review card
- **WHEN** a task in review has route `human` and waits for CI
- **THEN** its card reads "In review: waiting for CI" and "Needs a person", and offers "Open pull request" only

#### Scenario: Cancelled card
- **WHEN** a task was cancelled on 28 November
- **THEN** its card in Closed is quieter than a closed card, shows a "Cancelled" tag next to its title, reads "Cancelled 28 Nov" and offers no button

#### Scenario: Title with trailing punctuation
- **WHEN** a task with no title and no title pending is described "Add a --due flag to the add command, and:"
- **THEN** its card's button reads "Add a --due flag to the add command, and" with the whole description as tooltip

#### Scenario: Long title
- **WHEN** a task's title or description runs over more than 2 lines of its card, in a column, in Closed or in the "Waiting on you" strip
- **THEN** the card shows its first 2 lines only

#### Scenario: Start planning from the board
- **WHEN** the user clicks "Start planning" on a backlog card
- **THEN** the app asks the factory to plan the task and the card moves to Planning when the board updates
- **AND** a refusal is shown in the refusal banner

#### Scenario: Start planning in a project that is not ready
- **WHEN** the project on screen is not ready
- **THEN** every backlog card's "Start planning" button is disabled, its title reads "The project is not ready", and clicking it sends nothing

#### Scenario: Titled task
- **WHEN** a task described in ten lines has the title "Due dates and overdue filter for todos"
- **THEN** its card's button reads "Due dates and overdue filter for todos"

#### Scenario: Title being made
- **WHEN** a task was just added, has no title and its `title_pending` is true
- **THEN** its card shows a spinner and "Naming the task…", not its description, and offers no "Start planning"

#### Scenario: Title arrives
- **WHEN** a card shows "Naming the task…" and the factory gives the task its title and the board updates
- **THEN** the card's button reads the title

#### Scenario: Title fails
- **WHEN** a card shows "Naming the task…" and the title agent fails, so the task has no title and `title_pending` false when the board updates
- **THEN** the card's button reads the task's description, as for a task without a title

### Requirement: Relative times
The app SHALL say a past time as "just now" under a minute, "<n> min ago" under an hour, "<n> h ago" under a day, and otherwise "<day> <short month>" (en-GB), refreshing every 30 seconds.

#### Scenario: Hours
- **WHEN** a backlog task was added 3 hours and 10 minutes ago
- **THEN** its card says "Added 3 h ago"

#### Scenario: Days
- **WHEN** a backlog task was added two days ago on 28 November
- **THEN** its card says "Added 28 Nov"

### Requirement: Waiting on you strip
Above the columns the board SHALL show a "Waiting on you · <n>" strip with a card per waiting task of the project, in the order the factory lists them, each at most 420px wide, with its title, or its description while it has none (opening the task), a sentence saying why and its next move. For each other project with waiting tasks it SHALL show a pill "<n> waiting in <project>" that switches to that project. When no task of the project waits, the strip SHALL show only those pills, with no heading; when no project has a waiting task, the board SHALL show no strip at all.

#### Scenario: One waiting task
- **WHEN** one task of the project waits on the human and the window is 1400px wide
- **THEN** its strip card is 420px wide, not the width of the window

#### Scenario: Other projects waiting
- **WHEN** `yarrtube` has 1 waiting task and the user is on `todo-cli`
- **THEN** the strip shows "1 waiting in yarrtube", which switches to `yarrtube`

#### Scenario: Nothing waiting here, something elsewhere
- **WHEN** no task of `todo-cli` waits on the human, `yarrtube` has 1 waiting task and the user is on `todo-cli`
- **THEN** the strip shows only the pill "1 waiting in yarrtube", with no "Waiting on you · 0" heading and no "Nothing here needs you."

#### Scenario: Nothing waiting
- **WHEN** no task of any project waits on the human
- **THEN** the board shows no "Waiting on you" strip above the columns

#### Scenario: Titled waiting task
- **WHEN** a waiting task has a title
- **THEN** its strip card's button reads the title

### Requirement: Waiting card sentences and moves
Each waiting card SHALL say why it waits and offer the move for its need. "Start agent" SHALL ask the factory to run the task's agent now, a refusal going to the banner; "Open worktree" SHALL open the worktree in VS Code (see `desktop-shell`), a failure shown as a passing notice; every other move SHALL open the task screen.

#### Scenario: Questions
- **WHEN** a task waits on 2 questions
- **THEN** its card says "The planner has 2 questions for you." and offers "Answer 2 questions"

#### Scenario: Findings
- **WHEN** a task waits on 1 finding
- **THEN** its card says "Verification found 1 thing that needs your decision." and offers "Decide"

#### Scenario: Plan gap
- **WHEN** a task's need is plan-gap and its `plan_gap` says it was sent back from verification
- **THEN** its card says "Sent back from Verification: the plan must change." and offers "Decide", and no "Open worktree"

#### Scenario: Plan
- **WHEN** a task's plan waits for approval
- **THEN** its card says "The plan is written and needs your approval before anything is built." and offers "Review plan"

#### Scenario: Pull request to approve
- **WHEN** a task's need is approve
- **THEN** its card says "The pull request is green and needs a person's approval before it merges." and offers "Review pull request"

#### Scenario: Idle agent
- **WHEN** a building task has no agent running and no problem
- **THEN** its card says "It is ready for building, and no agent is running." and offers "Start agent"

#### Scenario: Idle agent with a problem
- **WHEN** a building task has no agent running and its `problem` is P
- **THEN** its card says "It is ready for building, and its last run did not go through: P." and offers "Start agent"

#### Scenario: Project not ready
- **WHEN** a planning task's need is not-ready
- **THEN** its card says "It is ready for planning, and no agent starts until the project is ready." and offers no "Start agent"

#### Scenario: Blocked
- **WHEN** a task is blocked in Building with reason R and failed checks C
- **THEN** its card says "Stopped in Building: R." and "Failed check: C." and offers "See what failed" and, if it has a worktree, "Open worktree"

### Requirement: Project menu
The project menu SHALL show the current project's name and, when opened, list every project as a radio item (the current one checked) with a summary: "<n> waiting on you" (emphasised) when tasks wait on the human, else "<n> open task(s)" counting tasks not closed or cancelled, else "No open tasks". Selecting a project SHALL close the menu and show its board, also from a task screen. The menu SHALL close on Escape, a click outside, or a second click of its button, and stay open on a click inside.

#### Scenario: Summaries
- **WHEN** the menu is opened over projects with 4 waiting, 0 open and 1 open backlog task
- **THEN** they read "4 waiting on you", "No open tasks" and "1 open task"

#### Scenario: Switch from a task
- **WHEN** the user picks another project while on a task screen
- **THEN** the other project's board is shown

### Requirement: Empty project
A project with no task at all SHALL show "No tasks in <project> yet", a short explanation, an "Add the first task" button opening the new task dialog, and who moves a task in each phase, instead of the strip and columns. A project whose only tasks are cancelled SHALL show its columns.

#### Scenario: Who moves
- **WHEN** an empty project is shown
- **THEN** it lists Backlog "You", Planning "Agent, asks you", Ready to build "You approve", Building, Verification, Publishing and Revise "Agent", Review "The factory watches; you approve when it needs a person", Merging "The factory", Closed "Done"

#### Scenario: First task
- **WHEN** the user clicks "Add the first task"
- **THEN** the new task dialog opens

#### Scenario: Only cancelled tasks
- **WHEN** a project's only task is cancelled
- **THEN** the board shows the columns with that task in Closed, not "No tasks in <project> yet"

### Requirement: New task dialog
The "New task" dialog SHALL ask "What do you want?" and an optional "Short name" (blank is sent as none, so the factory derives it). "Add to backlog" and "Add and start planning" SHALL be disabled while the description is blank or while adding; the latter SHALL add, then plan the task. On success the dialog SHALL close; a refusal SHALL be shown in the dialog, which stays open. When the add succeeds but planning is refused, the dialog SHALL switch to an added state: it says "Added to the backlog as <slug>. Planning did not start.", its fields can no longer be edited, it offers "Close" and "Start planning" in place of "Cancel" and the add buttons, and "Start planning" (also what Enter does in the dialog) SHALL only ask the factory to plan that task, being disabled while it asks, closing the dialog when it goes through and showing a refusal in the dialog otherwise.

#### Scenario: Description required
- **WHEN** the description is blank
- **THEN** both add buttons are disabled

#### Scenario: Name taken
- **WHEN** the short name is already used
- **THEN** the dialog stays open showing "A task with that short name already exists. Pick another name."

#### Scenario: Planning refused after add
- **WHEN** the add succeeds and planning is refused
- **THEN** the refusal is shown in the dialog, the dialog says "Added to the backlog as <slug>. Planning did not start." and offers "Start planning" and "Close" but no add button, and the task stays in the backlog

#### Scenario: Planning started again from the dialog
- **WHEN** planning was refused after the add and the user clicks "Start planning" once the factory accepts it
- **THEN** the factory is asked only to plan the task already added, the dialog closes and the task moves to Planning

#### Scenario: Planning refused again
- **WHEN** planning was refused after the add and "Start planning" is refused again
- **THEN** the dialog stays in its added state showing the new refusal

#### Scenario: Closed after the refusal
- **WHEN** planning was refused after the add and the user clicks "Close"
- **THEN** the dialog closes and the task stays in the backlog

#### Scenario: Enter after the refusal
- **WHEN** planning was refused after the add and the user presses Enter in the dialog
- **THEN** the factory is asked only to plan the task already added, never to add it again

#### Scenario: Start planning is busy
- **WHEN** the user clicks "Start planning" in the added state
- **THEN** "Start planning" is disabled until the factory answers, so a double click asks once

### Requirement: Project not ready notice
When the project on screen is not ready (see `project-readiness`), the board SHALL show, above the strip and the columns or above the empty project, a warning "This project is not ready: nothing can start in it until it is." followed by one item per entry of its `missing`, in order. A ready project SHALL show no such notice. The notice SHALL follow the board as it is read again.

#### Scenario: Fresh project
- **WHEN** the board shows `yarrtube`, just initialised, with no tasks
- **THEN** the notice lists the 4 undeclared playbooks above "No tasks in yarrtube yet"

#### Scenario: Fixed
- **WHEN** the project becomes ready and the factory sends `changed` for it
- **THEN** the notice disappears without the user doing anything

### Requirement: Elapsed time
The app SHALL say for how long something has lasted as "<1 min" under a minute, "<n> min" under an hour and "<h> h <mm> min" otherwise, minutes padded to two digits, refreshed every 30 seconds. A time that is not known SHALL be left out of the text that would say it. A phase time is not known when `phase_clock` is null, missing from the task's JSON (a factory server older than the field) or its `since` is not a valid time; an agent's start is not known when `agent_started_at` is null, missing or not a valid time. The app SHALL never show "NaN".

#### Scenario: Over an hour
- **WHEN** an agent started 1 hour and 5 minutes ago
- **THEN** its elapsed time reads "1 h 05 min"

#### Scenario: Start not known
- **WHEN** an agent runs a building task whose `phase_clock` is null
- **THEN** its status reads "Agent is building"

#### Scenario: Server older than the phase clock
- **WHEN** an agent runs a building task and the factory's task JSON has neither `phase_clock` nor `agent_started_at`
- **THEN** its card reads "Agent is building" and the Logs tab starts with "An agent is at work."

#### Scenario: Not a valid time
- **WHEN** an agent runs a building task whose `phase_clock.since` and `agent_started_at` are "not a time"
- **THEN** its status reads "Agent is building" and the Logs tab's scheduler line reads "An agent is at work."

### Requirement: Build progress on cards
A card of a task in building whose `plan_progress` is set SHALL show, under its status line, "<done> of <total> tasks done" and a progress bar named "Build progress" whose value is `done` out of `total`. A card whose `plan_progress` is null or missing (a factory server older than the field) SHALL show neither.

#### Scenario: Building with progress
- **WHEN** an agent builds a task whose `plan_progress` is `{ "done": 2, "total": 5 }`
- **THEN** its card shows "2 of 5 tasks done" and a "Build progress" bar at 2 of 5

#### Scenario: No progress known
- **WHEN** a building task's `plan_progress` is null
- **THEN** its card shows no task count and no progress bar

### Requirement: Board follows a build
While any task of the board is in building with an agent running, the app SHALL read the board again every 5 seconds, on top of reading it whenever the factory changes, so build progress moves without the factory sending an event. When no agent builds, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building a task ticks one more checkbox in its `tasks.md`
- **THEN** within about 5 seconds its card's count and bar show one more task done, without a reload

#### Scenario: Nothing building
- **WHEN** no agent builds any task
- **THEN** the board is read only when the factory changes

### Requirement: Picking images
Where a form takes images, the person SHALL be able to paste images into its text box, drop image files on it, or choose files with "Add images". Each image taken SHALL be shown under the text box as a thumbnail named by its file name, with "Remove <name>" to drop it before sending. A file that is not a PNG, JPEG, GIF or WebP image, or is over 10 MiB, SHALL NOT be taken, and the form SHALL say why. Pasted text SHALL be left to the text box.

#### Scenario: Pick two screenshots
- **WHEN** the person chooses `bug.png` and `mockup.jpg` with "Add images"
- **THEN** both are shown as thumbnails, each with its "Remove" button

#### Scenario: Paste a screenshot
- **WHEN** the person pastes an image copied to the clipboard into the text box
- **THEN** it is shown as a thumbnail, and the text box's text is unchanged

#### Scenario: Not an image
- **WHEN** the person drops `notes.pdf`
- **THEN** it is not taken and the form says "notes.pdf is not a PNG, JPEG, GIF or WebP image"

#### Scenario: Image too large
- **WHEN** the person picks `huge.png` of 11 MiB
- **THEN** it is not taken and the form says "huge.png is over 10 MiB"

#### Scenario: Remove before sending
- **WHEN** the person clicks "Remove bug.png"
- **THEN** `bug.png` is no longer shown and is not sent

### Requirement: Images on a new task
The New task dialog SHALL take images on its description (see "Picking images"). Adding SHALL add the task, then attach each image in order, then, for "Add and start planning", plan it. When the add succeeds but an image is refused, the dialog SHALL show the refusal and switch to its added state saying "Added to the backlog as <slug>. Not every image was attached.", offering "Close" and "Start planning" as after a refused planning.

#### Scenario: Add with images
- **WHEN** the person describes a task, adds `bug.png` and clicks "Add to backlog"
- **THEN** the task is added with `bug.png` attached and the dialog closes

#### Scenario: Image refused after the add
- **WHEN** the add succeeds and the factory refuses an image
- **THEN** the refusal is shown, the dialog says "Added to the backlog as <slug>. Not every image was attached.", planning is not started, and "Start planning" only plans the task added

### Requirement: Agents at work in the top bar
The top bar SHALL list each task of every project that has an agent running, oldest agent start first, as "<title> · <phase> · <elapsed>", the title as the card says it, the phase as "planning", "building", "verifying" or "publishing", and the elapsed time since `agent_started_at` (see "Elapsed time"), left out when not known. A task of another project than the one on screen SHALL be prefixed with "<project>: ". With no agent at work the top bar SHALL show "No agent at work".

#### Scenario: Two agents
- **WHEN** the board shows `todo-cli`, an agent has been building `todo-cli`'s "Queue fix" for 12 minutes and an agent has been planning `yarrtube`'s "Fix dates" for 3 minutes
- **THEN** the top bar shows "Queue fix · building · 12 min" then "yarrtube: Fix dates · planning · 3 min"

#### Scenario: Start not known
- **WHEN** an agent is verifying "Queue fix" and its `agent_started_at` is null
- **THEN** the top bar shows "Queue fix · verifying"

#### Scenario: Nobody at work
- **WHEN** no task of any project has an agent running
- **THEN** the top bar shows "No agent at work"

### Requirement: Claude usage in the top bar
When the scheduler's status has a `claude_usage` whose `resets_at` is later than now, the top bar SHALL show "Claude usage: <percent>% · resets <time>", the time as the app's clock times say it ("18:00" today, "6 Dec 02:00" on another day). It SHALL show nothing for the usage while the scheduler's status is not known, has no `claude_usage` (as from a server older than the field) or its reset time has passed.

#### Scenario: Usage known
- **WHEN** the scheduler's `claude_usage` is `{ "percent": 64, "resets_at": <today at 18:00 local> }` and it is 15:20
- **THEN** the top bar shows "Claude usage: 64% · resets 18:00"

#### Scenario: Usage not known
- **WHEN** the scheduler's `claude_usage` is null
- **THEN** the top bar shows no "Claude usage"

#### Scenario: Reset time passed
- **WHEN** the scheduler's `claude_usage` resets at 18:00 and it is now 18:01
- **THEN** the top bar shows no "Claude usage"

### Requirement: Board follows the scheduler while agents work
While the scheduler's status lists any task at work, the app SHALL read the scheduler's status again every 5 seconds, on top of reading it whenever the factory changes, so the Claude usage moves while agents work. When none is at work, it SHALL stop reading it on a timer.

#### Scenario: Usage moves during a session
- **WHEN** an agent at work prints a usage event raising the five-hour usage from 42% to 43%
- **THEN** within about 5 seconds the top bar shows "Claude usage: 43% · resets <time>", without the factory sending an event

#### Scenario: Nobody at work
- **WHEN** the scheduler's status lists no task at work
- **THEN** the scheduler's status is read only when the factory changes

### Requirement: Live tail on running cards
A card of a task whose agent is running and whose `current_log` is known SHALL follow that log from its last 50 lines and show, under its status, the last 5 tool calls or messages of the agent, one line each (a tool call as its tool's name and what it works on, a message as its first line), cut to the card's width, the last one followed by a blinking cursor. The card SHALL stop following when it leaves the board, when the agent stops running, or when `current_log` changes, and then follow the new log. A card whose log cannot be followed SHALL show no tail and no error.

#### Scenario: Agent at work
- **WHEN** the agent planning `add-due-dates` has written calls to Read `src/todo.rs` and Bash `cargo test`
- **THEN** its card in Planning shows "Read src/todo.rs" then "Bash cargo test" with the cursor after the last

#### Scenario: Agent done
- **WHEN** the agent stops running on the task
- **THEN** its card shows no live tail
