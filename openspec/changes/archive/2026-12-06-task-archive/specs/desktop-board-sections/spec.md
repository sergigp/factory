## ADDED Requirements

### Requirement: Done today points to the archive
Done today's header SHALL read "Done today" with the hint "older tasks are in the archive". The board SHALL never show an archived task: the factory leaves them out of the board (see `task-lifecycle`).

#### Scenario: Header
- **WHEN** a task was closed today
- **THEN** Done today's header reads "Done today" and "older tasks are in the archive"

#### Scenario: Cancelled last week
- **WHEN** a task was cancelled last week
- **THEN** no section of the board shows it
