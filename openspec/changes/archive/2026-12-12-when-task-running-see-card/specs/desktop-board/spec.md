## MODIFIED Requirements

### Requirement: Board follows a build
While any task of the board is in building with an agent running, the app SHALL read the board again every 5 seconds, on top of reading it whenever the factory changes, so build progress moves without the factory sending an event. When no agent builds, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building a task with plan progress 1 of 3 ticks one more checkbox in its `tasks.md`
- **THEN** within about 5 seconds its Running card reads "2/3 tasks", without a reload

#### Scenario: Nothing building
- **WHEN** no agent builds any task
- **THEN** the board is read only when the factory changes

### Requirement: Text links
Every text link of the board, the task screen and the Archive (pull request links of the task screen and the Archive, "Full log", "See what failed", "Review plan", "Earlier activity ▸", "Whole queue", …) SHALL look the same: the link colour, 12px, regular weight, no underline until hovered, the same spacing. A link that cancels or removes something SHALL be in the failure red instead. The board's top bar tabs, its Settings button and its pull request buttons are not text links.

#### Scenario: Danger link
- **WHEN** the task screen shows "Cancel task"
- **THEN** it is in the failure red, 12px, regular weight and not underlined until hovered

#### Scenario: Pull request link
- **WHEN** the Archive shows "PR #53 ↗"
- **THEN** it is in the link colour, 12px, regular weight and not underlined, and is underlined while hovered

#### Scenario: Links alike
- **WHEN** the board shows "Full log" on a Running card, "Earlier activity ▸" under Activity and "Whole queue" in the Queue header
- **THEN** each has the same colour, size, weight and underline
