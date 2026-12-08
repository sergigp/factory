## MODIFIED Requirements

### Requirement: Archived tasks
A closed or cancelled task SHALL be archived once the time it was closed or cancelled is before the start of the day 2 days before the current day, in the server's local time zone: an ended task stays out of the archive for 3 days, today included. That time SHALL be the time of its latest history entry that moved it into `closed` or `cancelled`. It SHALL be decided on every read from the stored task: nothing is stored, nothing moves the task, and no command archives or restores one.

#### Scenario: Cancelled yesterday
- **WHEN** a task was cancelled yesterday at 23:50 local time
- **THEN** it is not archived

#### Scenario: Cancelled 3 days ago
- **WHEN** on Wednesday a task was cancelled on Saturday at 23:50 local time
- **THEN** it is archived

#### Scenario: Closed 2 days ago
- **WHEN** on Wednesday a task was closed on Monday at 00:05 local time
- **THEN** it is not archived, and it is from the first moment of Thursday

#### Scenario: Closed today
- **WHEN** a task was closed today at 00:05 local time
- **THEN** it is not archived

#### Scenario: Never finished
- **WHEN** a task is in `review`, however old it is
- **THEN** it is not archived

#### Scenario: Stored before the archive existed
- **WHEN** a task closed a month ago was stored by an older factory
- **THEN** it is archived, with no change to its file

### Requirement: Lists leave archived tasks out
`factory list`, `factory list --waiting`, `factory list --all` and every route that answers them SHALL leave archived tasks out. A task closed or cancelled today, yesterday or the day before SHALL still be listed.

#### Scenario: Board after midnight
- **WHEN** one task was cancelled yesterday and one closed today
- **THEN** `factory list` lists both

#### Scenario: Board over 3 days
- **WHEN** on Wednesday one task was cancelled on Saturday, one closed on Monday and one closed today
- **THEN** `factory list` lists the one closed today and the one closed on Monday, not the one cancelled on Saturday

#### Scenario: Every project
- **WHEN** a project has a task closed last week and a backlog task
- **THEN** `factory list --all` lists only the backlog task under that project
