## MODIFIED Requirements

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

### Requirement: Task cards
Each card SHALL show the task's title, or its description while it has none, as a button that opens the task screen, clamped to 2 lines, without a trailing ",", ":" or ";", and with the full description as its tooltip. A card whose task has no title and whose `title_pending` is true SHALL instead be a skeleton: a spinner and "Naming the task…", with no description, no status line and no action; a task without `title_pending` (as from a server older than the field) SHALL be read as not pending. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A cancelled card SHALL be shown quieter still, with a muted "Cancelled" tag next to its title and "Cancelled <day> <Mon>", the day of its last update. A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line as their only time, with no time since the last update. Waiting cards SHALL be highlighted. Only published cards ("Open pull request", "Close if merged") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min", no "<n> min ago" line, and offers no button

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

## ADDED Requirements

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
