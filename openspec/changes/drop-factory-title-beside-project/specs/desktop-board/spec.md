## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, from left to right: the project's status "<n> task(s) in progress" counting tasks in planning, ready-to-build, building, verification or publishing (shown only when the project has non-cancelled tasks), a "<n> cancelled" link when the project has cancelled tasks, then, on the right, the project menu, a "Settings" link and a "New task" button. It SHALL NOT show the brand "Factory". When any task is in progress the status SHALL add, in parentheses, how many are in each of those phases, in phase order, leaving out phases with none, the phases said as "planning", "ready to build", "building", "verifying" and "publishing". The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its right edge, and lies wholly inside the viewport

#### Scenario: Counts
- **WHEN** a project has 1 task in planning, 1 ready to build, 2 building, 1 in verification and 1 cancelled task
- **THEN** the top bar shows "5 tasks in progress (1 planning, 1 ready to build, 2 building, 1 verifying)" and "1 cancelled"

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but none between planning and publishing
- **THEN** the top bar shows "0 tasks in progress", with no breakdown

#### Scenario: Layout
- **WHEN** the board of a project with tasks is shown
- **THEN** the top bar has no "Factory" brand, starts with the status, and ends with the project menu, "Settings" and "New task", in that order

#### Scenario: Top bar actions
- **WHEN** the user clicks "1 cancelled", "Settings" or "New task"
- **THEN** the cancelled tasks dialog, the settings dialog or the new task dialog opens
