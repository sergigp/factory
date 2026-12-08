## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, from left to right: the project menu; a thin vertical divider; a navigation region (`nav`) holding "Board" and "Archive" as a segmented control (a light grey track, the current tab white with a small shadow and `aria-current="page"`; on the board "Board" is current); a spacer; a "Settings" icon button; and the "+ New task" primary button. The "Board" tab SHALL carry a small amber badge with the number of tasks in Needs you for the project on screen (see `desktop-board-sections`), and no badge when that number is 0. The "Settings" button SHALL be a 32px square bordered button showing "⚙" with the accessible name "Settings". The top bar SHALL NOT show a counts sentence ("<n> need you · <n> agents running · …"), the brand "Factory", a Queue button, the agents at work, a count or a link for cancelled tasks, nor the Claude usage (the sidebar shows it, see `desktop-claude-usage`). The project menu's list SHALL open aligned to the left edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's left edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its left edge, and lies wholly inside the viewport

#### Scenario: Needs you badge
- **WHEN** the project on screen has 3 tasks in Needs you
- **THEN** the "Board" tab shows the badge "3" and is marked as the current page

#### Scenario: Nothing needs you
- **WHEN** the project on screen has no task in Needs you
- **THEN** the "Board" tab shows no badge

#### Scenario: Counts
- **WHEN** the project has tasks in Needs you, Running, Pull requests, Queue and Done recently
- **THEN** the top bar shows no "need you", "agents running", "pull requests open", "queued" or "done recently" text

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but no agent is at work in any project
- **THEN** the top bar shows no "0 agents running" and no "No agent at work"

#### Scenario: Layout
- **WHEN** the board of a project is shown, an agent is at work and the Claude usage is known
- **THEN** the top bar has no "Factory" brand, no Queue button, no "Agents at work" list and no "Claude usage", and shows the project menu, the "Board" and "Archive" tabs, "Settings" and "+ New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue, one of them of the project on screen
- **THEN** the top bar shows no Queue button

#### Scenario: Top bar actions
- **WHEN** the user clicks "Archive", "Settings" or "+ New task"
- **THEN** the Archive screen (see `desktop-archive`), the settings dialog or the new task dialog opens
