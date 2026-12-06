## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, on the left, "<n> need you · <n> agents running · <n> pull requests open · <n> queued · <n> done today", its first part in bold, then the agents at work (see "Agents at work in the top bar"); on the right the project menu, a "Settings" link and a "+ New task" button. The counts SHALL be, for the project on screen, the tasks in Needs you, the tasks with an agent running, the tasks in review, revise or merging, the tasks in Queue and the tasks in Done today (see `desktop-board-sections`). It SHALL NOT show the brand "Factory", a Queue button, an Archive link, a count or a link for cancelled tasks, nor the Claude usage (the sidebar shows it, see `desktop-claude-usage`). The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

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
- **THEN** the top bar has no "Factory" brand, no Queue button and no "Claude usage", starts with the counts and the agents at work, and ends with the project menu, "Settings" and "+ New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue, one of them of the project on screen
- **THEN** the top bar shows no Queue button and reads "1 queued"

#### Scenario: Top bar actions
- **WHEN** the user clicks "Settings" or "+ New task"
- **THEN** the settings dialog or the new task dialog opens

### Requirement: Board follows the scheduler while agents work
While the scheduler's status lists any task at work, the app SHALL read the scheduler's status again every 5 seconds, on top of reading it whenever the factory changes, so the Claude usage moves while agents work. When none is at work, it SHALL stop reading it on a timer.

#### Scenario: Usage moves during a session
- **WHEN** an agent at work prints a usage event raising the five-hour usage from 42% to 43%
- **THEN** within about 5 seconds the Claude usage widget's "5-hour window" row reads 43%, without the factory sending an event

#### Scenario: Nobody at work
- **WHEN** the scheduler's status lists no task at work
- **THEN** the scheduler's status is read only when the factory changes

### Requirement: Board layout
Under the top bar the board SHALL show the sections (see `desktop-board-sections`) on the left and a sidebar on the right holding the Claude usage widget (see `desktop-claude-usage`) above the Activity column (see `desktop-board-activity`). The project error notice and the not-ready notice SHALL be above the sections. A project with no task SHALL show the empty project in place of the sections and the sidebar.

#### Scenario: Wide window
- **WHEN** the board of a project with tasks is shown in a window 1440 px wide
- **THEN** the sections fill the left and the sidebar, 400 px wide, is on the right with "Claude usage" above "Activity"

### Requirement: App look
Every screen SHALL use one look: the Inter font shipped with the app, the colours, radii, spacing and type sizes of the board's design, an amber for what needs the human, a red for failures, a green for agents running and one colour pair per phase, each phase's pair its own: Backlog and Closed SHALL each have a coloured pair, different from each other and from Cancelled, which stays gray. Task titles in lists and cards SHALL be in regular weight; section headers stay bold. Text SHALL have a contrast of at least 4.5:1 with its background, and every icon-only button an accessible name.

#### Scenario: Font
- **WHEN** the app is opened on a machine without Inter installed
- **THEN** its text is drawn in Inter

#### Scenario: Contrast
- **WHEN** the board shows a muted hint, a phase badge or a Needs you card's line
- **THEN** each text has a contrast of at least 4.5:1 with its background

#### Scenario: Status chips
- **WHEN** the board shows a Backlog, a Closed and a Cancelled badge
- **THEN** the three have different background colours, none of Backlog and Closed the gray of Cancelled

#### Scenario: Regular titles
- **WHEN** the board shows a task row in any section
- **THEN** its title is in regular weight and the section's header in bold

## REMOVED Requirements

### Requirement: Claude usage in the top bar
**Reason**: The Claude usage moves to the sidebar widget with both windows (see `desktop-claude-usage`).
**Migration**: None; the top bar no longer shows it.
