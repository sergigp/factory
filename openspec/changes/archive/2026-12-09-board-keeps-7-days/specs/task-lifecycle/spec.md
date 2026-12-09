## MODIFIED Requirements

### Requirement: Archived tasks
A closed or cancelled task SHALL be archived once the time it was closed or cancelled is before the start of the day 6 days before the current day, in the server's local time zone: an ended task stays out of the archive for 7 days, today included. That time SHALL be the time of its latest history entry that moved it into `closed` or `cancelled`. It SHALL be decided on every read from the stored task: nothing is stored, nothing moves the task, and no command archives or restores one.

#### Scenario: Cancelled yesterday
- **WHEN** a task was cancelled yesterday at 23:50 local time
- **THEN** it is not archived

#### Scenario: Cancelled 7 days ago
- **WHEN** on Wednesday a task was cancelled on the Wednesday before at 23:50 local time
- **THEN** it is archived

#### Scenario: Closed 6 days ago
- **WHEN** on Wednesday a task was closed on the Thursday before at 00:05 local time
- **THEN** it is not archived, and it is from the first moment of Thursday

#### Scenario: Cancelled 3 days ago
- **WHEN** on Wednesday a task was cancelled on Saturday at 23:50 local time
- **THEN** it is not archived

#### Scenario: Closed 2 days ago
- **WHEN** on Wednesday a task was closed on Monday at 00:05 local time
- **THEN** it is not archived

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
`factory list`, `factory list --waiting`, `factory list --all` and every route that answers them SHALL leave archived tasks out. A task closed or cancelled today or in the 6 days before SHALL still be listed.

#### Scenario: Board after midnight
- **WHEN** one task was cancelled yesterday and one closed today
- **THEN** `factory list` lists both

#### Scenario: Board over 3 days
- **WHEN** on Wednesday one task was cancelled on Saturday, one closed on Monday and one closed today
- **THEN** `factory list` lists all three

#### Scenario: Board over 7 days
- **WHEN** on Wednesday one task was cancelled on the Wednesday before, one closed on the Thursday before and one closed today
- **THEN** `factory list` lists the one closed today and the one closed on Thursday, not the one cancelled on the Wednesday before

#### Scenario: Every project
- **WHEN** a project has a task closed two weeks ago and a backlog task
- **THEN** `factory list --all` lists only the backlog task under that project

### Requirement: List archived tasks
`factory list --archived` SHALL return `{tasks, counts, more}`: the project's archived tasks, newest `closed_at` first then by slug, each `{slug, number, title, description, outcome, pull_request_url, closed_at, cost_usd, agent_seconds}`, `cost_usd` its cost in dollars and `agent_seconds` its agent time (see `task-usage`). `search` SHALL keep tasks whose title or description contains it, ignoring case and surrounding blanks; `outcome` SHALL keep one outcome. `offset` (default 0) and `limit` (1–200, default 50) SHALL page what is kept.

#### Scenario: Newest first
- **WHEN** one task was cancelled 9 days ago and one merged 8 days ago
- **THEN** the merged one is listed first

#### Scenario: Cost and agent time
- **WHEN** an archived task's agents spent $31.20 over 11400 seconds
- **THEN** its entry has `cost_usd` 31.2 and `agent_seconds` 11400

#### Scenario: Search
- **WHEN** archived tasks are described "Add due dates" and "Remote sync", and `search` is " DUE "
- **THEN** only the first is listed

#### Scenario: Paged
- **WHEN** there are 3 archived tasks and `offset` 1, `limit` 1 are asked for
- **THEN** only the second newest is listed and `more` is true

#### Scenario: Last page
- **WHEN** there are 3 archived tasks and `offset` 2, `limit` 50 are asked for
- **THEN** only the oldest is listed and `more` is false
