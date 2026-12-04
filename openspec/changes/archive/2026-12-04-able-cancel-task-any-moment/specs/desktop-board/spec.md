## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, from left to right: the project's status "<n> task(s) in progress" counting tasks in planning, ready-to-build, building, verification or publishing (shown only when the project has tasks), then, on the right, the project menu, a "Settings" link and a "New task" button. It SHALL NOT show the brand "Factory", nor a count or a link for cancelled tasks. When any task is in progress the status SHALL add, in parentheses, how many are in each of those phases, in phase order, leaving out phases with none, the phases said as "planning", "ready to build", "building", "verifying" and "publishing". The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its right edge, and lies wholly inside the viewport

#### Scenario: Counts
- **WHEN** a project has 1 task in planning, 1 ready to build, 2 building, 1 in verification and 1 cancelled task
- **THEN** the top bar shows "5 tasks in progress (1 planning, 1 ready to build, 2 building, 1 verifying)" and no "1 cancelled"

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but none between planning and publishing
- **THEN** the top bar shows "0 tasks in progress", with no breakdown

#### Scenario: Layout
- **WHEN** the board of a project with tasks is shown
- **THEN** the top bar has no "Factory" brand, starts with the status, and ends with the project menu, "Settings" and "New task", in that order

#### Scenario: Top bar actions
- **WHEN** the user clicks "Settings" or "New task"
- **THEN** the settings dialog or the new task dialog opens

### Requirement: Phase columns
The board SHALL show one column per phase in the order Backlog, Planning, Ready to build, Building, Verification, Publishing, Published, Closed, each headed "<Phase> · <count>". Cancelled tasks SHALL appear in the Closed column, together with the closed ones, and count in its heading. Within a column, cards SHALL be ordered by last update, latest first. A column with no tasks SHALL be folded into a narrow rail labelled "<Phase>, no tasks".

#### Scenario: Ordering
- **WHEN** two tasks are in Building
- **THEN** the one updated last is on top

#### Scenario: Empty column folds
- **WHEN** no task is in Publishing
- **THEN** the Publishing column is shown folded, headed "Publishing · 0"

#### Scenario: Cancelled tasks in Closed
- **WHEN** a project has 3 closed tasks and 2 cancelled tasks
- **THEN** the Closed column is headed "Closed · 5" and holds the five cards, latest update first

### Requirement: Task cards
Each card SHALL show the task's title, or its description while it has none, as a button that opens the task screen. A closed card SHALL be shown quietly with "Closed <day> <Mon>", and a cancelled card quietly with "Cancelled <day> <Mon>", the day of its last update. A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line and the time since the last update. Waiting cards SHALL be highlighted. Only published cards ("Open pull request", "Close if merged") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min" and offers no button

#### Scenario: Cancelled card
- **WHEN** a task was cancelled on 28 November
- **THEN** its card in Closed is quiet, reads "Cancelled 28 Nov" and offers no button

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

#### Scenario: Title arrives
- **WHEN** a task was just added and has no title yet
- **THEN** its card's button reads its description, and reads its title once the factory gave it one and the board updates

### Requirement: Empty project
A project with no task at all SHALL show "No tasks in <project> yet", a short explanation, an "Add the first task" button opening the new task dialog, and who moves a task in each phase, instead of the strip and columns. A project whose only tasks are cancelled SHALL show its columns.

#### Scenario: Who moves
- **WHEN** an empty project is shown
- **THEN** it lists Backlog "You", Planning "Agent, asks you", Ready to build "You approve", Building, Verification and Publishing "Agent", Published "You merge the PR", Closed "Done"

#### Scenario: First task
- **WHEN** the user clicks "Add the first task"
- **THEN** the new task dialog opens

#### Scenario: Only cancelled tasks
- **WHEN** a project's only task is cancelled
- **THEN** the board shows the columns with that task in Closed, not "No tasks in <project> yet"

## REMOVED Requirements

### Requirement: Cancelled tasks dialog
**Reason**: Cancelled tasks are shown in the Closed column, so the dialog that listed them off the board is no longer needed.
**Migration**: Open a cancelled task from its card in Closed; its task screen offers "Remove record" (see `desktop-task-screen`, "Cancel and remove").
