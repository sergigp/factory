## ADDED Requirements

### Requirement: Archived tasks
A closed or cancelled task SHALL be archived once the time it was closed or cancelled is before the start of the current day in the server's local time zone. That time SHALL be the time of its latest history entry that moved it into `closed` or `cancelled`. It SHALL be decided on every read from the stored task: nothing is stored, nothing moves the task, and no command archives or restores one.

#### Scenario: Cancelled yesterday
- **WHEN** a task was cancelled yesterday at 23:50 local time
- **THEN** it is archived

#### Scenario: Closed today
- **WHEN** a task was closed today at 00:05 local time
- **THEN** it is not archived, and it is from the first moment of the next day

#### Scenario: Never finished
- **WHEN** a task is in `review`, however old it is
- **THEN** it is not archived

#### Scenario: Stored before the archive existed
- **WHEN** a task closed a month ago was stored by an older factory
- **THEN** it is archived, with no change to its file

### Requirement: How an archived task ended
Each archived task SHALL have an `outcome`: `cancelled` for a cancelled task; `closed` for a task closed because its pull request was closed without a merge (its closing history entry is `pull request closed`); `merged` for any other closed task. Its `closed_at` SHALL be the RFC 3339 time it was closed or cancelled.

#### Scenario: Merged by the factory
- **WHEN** an archived task's closing entry is `merged`, `merged outside` or `closed`
- **THEN** its `outcome` is `merged`

#### Scenario: Pull request closed
- **WHEN** an archived task's closing entry is `pull request closed`
- **THEN** its `outcome` is `closed`

### Requirement: Lists leave archived tasks out
`factory list`, `factory list --waiting`, `factory list --all` and every route that answers them SHALL leave archived tasks out. A task closed or cancelled today SHALL still be listed.

#### Scenario: Board after midnight
- **WHEN** one task was cancelled yesterday and one closed today
- **THEN** `factory list` lists only the one closed today

#### Scenario: Every project
- **WHEN** a project has a task closed last week and a backlog task
- **THEN** `factory list --all` lists only the backlog task under that project

### Requirement: List archived tasks
`factory list --archived` SHALL return `{tasks, counts, more}`: the project's archived tasks, newest `closed_at` first then by slug, each `{slug, number, title, description, outcome, pull_request_url, closed_at}`. `search` SHALL keep tasks whose title or description contains it, ignoring case and surrounding blanks; `outcome` SHALL keep one outcome. `offset` (default 0) and `limit` (1–200, default 50) SHALL page what is kept.

#### Scenario: Newest first
- **WHEN** one task was cancelled 3 days ago and one merged 2 days ago
- **THEN** the merged one is listed first

#### Scenario: Search
- **WHEN** archived tasks are described "Add due dates" and "Remote sync", and `search` is " DUE "
- **THEN** only the first is listed

#### Scenario: Paged
- **WHEN** there are 3 archived tasks and `offset` 1, `limit` 1 are asked for
- **THEN** only the second newest is listed and `more` is true

#### Scenario: Last page
- **WHEN** there are 3 archived tasks and `offset` 2, `limit` 50 are asked for
- **THEN** only the oldest is listed and `more` is false

### Requirement: Archive counts
The archived list's `counts` SHALL be `{all, merged, closed, cancelled}`: how many archived tasks match the `search`, in all and by outcome, whatever `outcome`, `offset` and `limit` are. `more` SHALL say whether tasks kept by `search` and `outcome` lie past the page.

#### Scenario: Counts ignore the outcome
- **WHEN** 2 archived tasks were merged and 1 cancelled, and `outcome` is `cancelled`
- **THEN** one task is listed and `counts` is `{all: 3, merged: 2, closed: 0, cancelled: 1}`

#### Scenario: Counts follow the search
- **WHEN** only one of those tasks matches `search`
- **THEN** `counts.all` is 1

### Requirement: Archived list refusals
The archived list SHALL fail with `invalid-input` and change nothing for a `limit` outside 1–200 ("limit must be between 1 and 200, not <n>") or an unknown `outcome` ("unknown outcome '<value>'; expected one of: merged, closed, cancelled").

#### Scenario: Limit zero
- **WHEN** the archived list is asked for with `limit` 0
- **THEN** it fails with `invalid-input` "limit must be between 1 and 200, not 0"

#### Scenario: Unknown outcome
- **WHEN** the archived list is asked for with `outcome` `lost`
- **THEN** it fails with `invalid-input` "unknown outcome 'lost'; expected one of: merged, closed, cancelled"

### Requirement: Archived in the task view
Every task view SHALL carry `archived`, true for an archived task and false otherwise. `factory status` SHALL answer for an archived task as for any other.

#### Scenario: Status of an archived task
- **WHEN** `factory status remote-sync` runs for a task cancelled last week
- **THEN** the task view has `phase` `cancelled` and `archived` true

#### Scenario: Status of a task done today
- **WHEN** `factory status pin-todos` runs for a task closed today
- **THEN** its `archived` is false

## MODIFIED Requirements

### Requirement: List tasks
`factory list` SHALL return the project's tasks that are not archived, ordered by creation time, then slug, each with `agent_running`, `open_questions` and `findings_awaiting_decision`. With `--waiting` it SHALL return only the tasks waiting on a human. A task file that cannot be read SHALL be skipped with a warning rather than fail the list.

#### Scenario: Oldest first
- **WHEN** `json-output` was created after `add-due-dates`
- **THEN** `add-due-dates` is listed first

#### Scenario: Only waiting tasks
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, blocked in `building`, `review` waiting for checks, `review` waiting for approval and `closed`
- **THEN** `factory list --waiting` returns the backlog, ready-to-build, blocked and approval-waiting tasks

#### Scenario: Archived left out
- **WHEN** a task was closed two days ago
- **THEN** `factory list` does not list it
