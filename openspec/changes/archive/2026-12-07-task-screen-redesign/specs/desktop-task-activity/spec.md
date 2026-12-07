## MODIFIED Requirements

### Requirement: Activity from history and sessions
The activity SHALL be built from the task's `history` and `sessions` as the task screen already reads them, newest first, with nothing else asked of the factory. Gate rounds and run failures SHALL NOT be part of it (they stay in Sessions and logs and the Checks document).

#### Scenario: Task just added
- **WHEN** a task whose only history entry is `created` is opened on the Activity document
- **THEN** the activity lists one entry, "Task added to the backlog."

#### Scenario: Newest first
- **WHEN** a task was created, then its planning was started, then its plan approved
- **THEN** the activity lists "You approved the plan.", "You started planning.", "Task added to the backlog.", in that order

### Requirement: Open a session's log
Each session entry SHALL offer "Open log", which SHALL open that session's log dialog over the document shown, without changing the document selected.

#### Scenario: Open log
- **WHEN** the user clicks "Open log" on a building session in the Activity document
- **THEN** the "Agent session" dialog shows that session's log, and Activity stays selected

### Requirement: Short form
The short form of an entry SHALL be its time as the task screen says times and, for a session, "<Phase> agent · <how it ended>" without the duration; for a group, "<n> failed attempts in <Phase>"; for any other entry, its sentence with its note cut as above.

#### Scenario: Short session
- **WHEN** a building session exited with status 1 after 75 seconds
- **THEN** its short form reads "Building agent · exited with status 1"
