## ADDED Requirements

### Requirement: Board layout
Under the top bar the board SHALL show the sections (see `desktop-board-sections`) on the left and the Activity column (see `desktop-board-activity`) on the right. The project error notice and the not-ready notice SHALL be above the sections. A project with no task SHALL show the empty project in place of the sections and the Activity column.

#### Scenario: Wide window
- **WHEN** the board of a project with tasks is shown in a window 1440 px wide
- **THEN** the sections fill the left and the Activity column, 360 px wide, is on the right

### Requirement: App look
Every screen SHALL use one look: the Inter font shipped with the app, the colours, radii, spacing and type sizes of the board's design, an amber for what needs the human, a red for failures, a green for agents running and one colour pair per phase. Text SHALL have a contrast of at least 4.5:1 with its background, and every icon-only button an accessible name.

#### Scenario: Font
- **WHEN** the app is opened on a machine without Inter installed
- **THEN** its text is drawn in Inter

#### Scenario: Contrast
- **WHEN** the board shows a muted hint, a phase badge or a Needs you card's line
- **THEN** each text has a contrast of at least 4.5:1 with its background

## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, on the left, "<n> need you · <n> agents running · <n> pull requests open · <n> queued · <n> done today", its first part in bold, then the agents at work (see "Agents at work in the top bar") and the Claude usage when it is known (see "Claude usage in the top bar"); on the right the project menu, a "Settings" link and a "+ New task" button. The counts SHALL be, for the project on screen, the tasks in Needs you, the tasks with an agent running, the tasks in review, revise or merging, the tasks in Queue and the tasks in Done today (see `desktop-board-sections`). It SHALL NOT show the brand "Factory", a Queue button, an Archive link, nor a count or a link for cancelled tasks. The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its right edge, and lies wholly inside the viewport

#### Scenario: Counts
- **WHEN** the project has 3 tasks needing the human, 2 agents running, 2 tasks in review or merging, 3 queued tasks and 2 tasks done today
- **THEN** the top bar reads "3 need you · 2 agents running · 2 pull requests open · 3 queued · 2 done today", "3 need you" in bold

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but no agent is at work in any project
- **THEN** the top bar shows "0 agents running" and "No agent at work"

#### Scenario: Layout
- **WHEN** the board of a project is shown, an agent is at work and the Claude usage is known
- **THEN** the top bar has no "Factory" brand and no Queue button, starts with the counts, the agents at work and the Claude usage, and ends with the project menu, "Settings" and "+ New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue, one of them of the project on screen
- **THEN** the top bar shows no Queue button and reads "1 queued"

#### Scenario: Top bar actions
- **WHEN** the user clicks "Settings" or "+ New task"
- **THEN** the settings dialog or the new task dialog opens

### Requirement: Project not ready notice
When the project on screen is not ready (see `project-readiness`), the board SHALL show, above the sections or above the empty project, a warning "This project is not ready: nothing can start in it until it is." followed by one item per entry of its `missing`, in order. A ready project SHALL show no such notice. The notice SHALL follow the board as it is read again.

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
- **THEN** its status on the task screen reads "Agent is building"

#### Scenario: Server older than the phase clock
- **WHEN** an agent runs a building task and the factory's task JSON has neither `phase_clock` nor `agent_started_at`
- **THEN** its Running card shows no time and the Logs tab starts with "An agent is at work."

#### Scenario: Not a valid time
- **WHEN** an agent runs a building task whose `phase_clock.since` and `agent_started_at` are "not a time"
- **THEN** its Running card shows no time and the Logs tab's scheduler line reads "An agent is at work."

### Requirement: Board follows a build
While any task of the board is in building with an agent running, the app SHALL read the board again every 5 seconds, on top of reading it whenever the factory changes, so build progress moves without the factory sending an event. When no agent builds, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building a task with plan progress 1 of 3 ticks one more checkbox in its `tasks.md`
- **THEN** within about 5 seconds its Running card reads "plan task 3 of 3", without a reload

#### Scenario: Nothing building
- **WHEN** no agent builds any task
- **THEN** the board is read only when the factory changes

### Requirement: Live tail on running cards
A Running card (see `desktop-board-sections`) whose `current_log` is known SHALL follow that log from its last 50 lines and show, in its dark log box, the last 5 tool calls or messages of the agent, one line each (a tool call as its tool's name and what it works on, a message as its first line), cut to the card's width, the last one followed by a blinking cursor. The card SHALL stop following when it leaves the board, when the agent stops running, or when `current_log` changes, and then follow the new log. A card whose log cannot be followed SHALL show no tail and no error.

#### Scenario: Agent at work
- **WHEN** the agent planning `add-due-dates` has written calls to Read `src/todo.rs` and Bash `cargo test`
- **THEN** its card in Running shows "Read src/todo.rs" then "Bash cargo test" with the cursor after the last

#### Scenario: Agent done
- **WHEN** the agent stops running on the task
- **THEN** the task leaves Running and no live tail is shown for it

## REMOVED Requirements

### Requirement: Phase columns
**Reason**: The board is ordered by what needs the human, in sections, not by phase.
**Migration**: See "Board sections" and "Which section a task goes in" in `desktop-board-sections`; the phase shows as a badge on each card and row.

### Requirement: Task cards
**Reason**: Each section has its own card or row.
**Migration**: Titles and the title skeleton are in "Task titles on the board"; backlog's "Start planning" is the Not started row's "Plan"; the pull request link is on Pull requests rows and the review card of Needs you; closed and cancelled tasks of today are in Done today, older ones are not on the board.

### Requirement: Waiting on you strip
**Reason**: Replaced by the Needs you section.
**Migration**: See "Needs you cards" and "Other projects waiting" in `desktop-board-sections`.

### Requirement: Waiting card sentences and moves
**Reason**: Replaced by the Needs you cards' lines and actions.
**Migration**: See "Needs you cards" and "Failed runs in Needs you" in `desktop-board-sections`.

### Requirement: Build progress on cards
**Reason**: A building task's progress is said on its Running card.
**Migration**: See "Running cards" in `desktop-board-sections` ("plan task <i> of <n>").
