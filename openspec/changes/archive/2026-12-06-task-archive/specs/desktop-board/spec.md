## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, on the left, "<n> need you · <n> agents running · <n> pull requests open · <n> queued · <n> done today", its first part in bold, then the agents at work (see "Agents at work in the top bar"); on the right the project menu, an "Archive" link, a "Settings" link and a "+ New task" button. The counts SHALL be, for the project on screen, the tasks in Needs you, the tasks with an agent running, the tasks in review, revise or merging, the tasks in Queue and the tasks in Done today (see `desktop-board-sections`). It SHALL NOT show the brand "Factory", a Queue button, a count or a link for cancelled tasks, nor the Claude usage (the sidebar shows it, see `desktop-claude-usage`). The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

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
- **THEN** the top bar has no "Factory" brand, no Queue button and no "Claude usage", starts with the counts and the agents at work, and ends with the project menu, "Archive", "Settings" and "+ New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue, one of them of the project on screen
- **THEN** the top bar shows no Queue button and reads "1 queued"

#### Scenario: Top bar actions
- **WHEN** the user clicks "Archive", "Settings" or "+ New task"
- **THEN** the Archive screen (see `desktop-archive`), the settings dialog or the new task dialog opens
