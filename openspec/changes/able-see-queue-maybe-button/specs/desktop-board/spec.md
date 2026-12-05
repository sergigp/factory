## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, from left to right: the project's status "<n> task(s) in progress" counting tasks in planning, ready-to-build, building, verification or publishing (shown only when the project has tasks), then, on the right, a "Queue" button, the project menu, a "Settings" link and a "New task" button. The Queue button SHALL read "Queue · <n>", n being how many tasks of every project wait in the scheduler's queue, or "Queue" while the scheduler's status is not known, and SHALL open the Queue dialog (see `desktop-queue`). It SHALL NOT show the brand "Factory", nor a count or a link for cancelled tasks. When any task is in progress the status SHALL add, in parentheses, how many are in each of those phases, in phase order, leaving out phases with none, the phases said as "planning", "ready to build", "building", "verifying" and "publishing". The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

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
- **THEN** the top bar has no "Factory" brand, starts with the status, and ends with the Queue button, the project menu, "Settings" and "New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue
- **THEN** the top bar shows "Queue · 3", and clicking it opens the Queue dialog

#### Scenario: Top bar actions
- **WHEN** the user clicks "Settings" or "New task"
- **THEN** the settings dialog or the new task dialog opens
