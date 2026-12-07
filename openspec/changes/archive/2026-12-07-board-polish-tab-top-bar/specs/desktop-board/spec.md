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
- **WHEN** the project has tasks in Needs you, Running, Pull requests, Queue and Done today
- **THEN** the top bar shows no "need you", "agents running", "pull requests open", "queued" or "done today" text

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

### Requirement: Project menu
The project menu's button SHALL show, with no border at rest, a small square mark holding the current project's first letter, the project's name and "▾"; the mark is decoration, so the button's accessible name starts with the project's name. When opened, the menu SHALL list every project as a radio item (the current one checked) with a summary: "<n> waiting on you" (emphasised) when tasks wait on the human, else "<n> open task(s)" counting tasks not closed or cancelled, else "No open tasks". Selecting a project SHALL close the menu and show its board, also from a task screen. The menu SHALL close on Escape, a click outside, or a second click of its button, and stay open on a click inside.

#### Scenario: Mark
- **WHEN** the board of project `factory` is shown
- **THEN** the project menu's button shows the mark "f", then "factory" and "▾"

#### Scenario: Summaries
- **WHEN** the menu is opened over projects with 4 waiting, 0 open and 1 open backlog task
- **THEN** they read "4 waiting on you", "No open tasks" and "1 open task"

#### Scenario: Switch from a task
- **WHEN** the user picks another project while on a task screen
- **THEN** the other project's board is shown

### Requirement: Text links
Every text link of the board, the task screen and the Archive (pull request links of the task screen and the Archive, "Open task", "Full log", "See what failed", "Review plan", "Earlier activity ▸", "Whole queue", …) SHALL look the same: the link colour, 12px, regular weight, no underline until hovered, the same spacing. A link that cancels or removes something SHALL be in the failure red instead. The board's top bar tabs, its Settings button and its pull request buttons are not text links.

#### Scenario: Danger link
- **WHEN** the task screen shows "Cancel task"
- **THEN** it is in the failure red, 12px, regular weight and not underlined until hovered

#### Scenario: Pull request link
- **WHEN** the Archive shows "PR #53 ↗"
- **THEN** it is in the link colour, 12px, regular weight and not underlined, and is underlined while hovered

#### Scenario: Links alike
- **WHEN** the board shows "Open task" and "Full log" on a Running card, "Earlier activity ▸" under Activity and "Whole queue" in the Queue header
- **THEN** each has the same colour, size, weight and underline
