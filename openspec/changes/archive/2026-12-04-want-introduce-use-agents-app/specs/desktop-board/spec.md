## MODIFIED Requirements

### Requirement: Task cards
Each card SHALL show the task's title, or its description while it has none, as a button that opens the task screen. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line and the time since the last update. Waiting cards SHALL be highlighted. Only published cards ("Open pull request", "Close if merged") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min" and offers no button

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

### Requirement: Waiting on you strip
Above the columns the board SHALL show a "Waiting on you · <n>" strip with a card per waiting task of the project, in the order the factory lists them, each with its title, or its description while it has none (opening the task), a sentence saying why and its next move. For each other project with waiting tasks it SHALL show a pill "<n> waiting in <project>" that switches to that project. When no task of the project waits, the strip SHALL show only those pills, with no heading; when no project has a waiting task, the board SHALL show no strip at all.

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

### Requirement: Cancelled tasks dialog
The "Cancelled tasks" dialog (subtitle "In <project>") SHALL list the project's cancelled tasks with their title, or their description when they have none, and "<slug> · cancelled <date>", a "History" button that closes the dialog and opens the task screen, and a "Remove record" button that removes the task without further confirmation; its footer SHALL say "Removing a record deletes the task's history. The branch is not touched.". With none it SHALL say "No cancelled tasks.".

#### Scenario: Remove a record
- **WHEN** the user clicks "Remove record"
- **THEN** the task is removed and disappears from the list when the board updates

#### Scenario: Remove refused
- **WHEN** the factory refuses the removal
- **THEN** the refusal is shown inside the dialog

#### Scenario: Titled cancelled task
- **WHEN** a cancelled task has a title
- **THEN** the dialog lists it by its title
