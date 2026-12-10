## MODIFIED Requirements

### Requirement: List tasks
`factory list` SHALL return the project's open tasks (neither closed nor cancelled), ordered by creation time, then slug, each with `agent_running`, `open_questions` and `findings_awaiting_decision`; `factory list --all` SHALL add the project's ended tasks that are not archived. With `--waiting` it SHALL return only the tasks waiting on a human. A task file that cannot be read SHALL be skipped with a warning rather than fail the list.

#### Scenario: Oldest first
- **WHEN** `json-output` was created after `add-due-dates`
- **THEN** `add-due-dates` is listed first

#### Scenario: Only waiting tasks
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, blocked in `building`, `review` waiting for checks, `review` waiting for approval and `closed`
- **THEN** `factory list --waiting` returns the backlog, ready-to-build, blocked and approval-waiting tasks

#### Scenario: Archived left out
- **WHEN** a task was closed two days ago
- **THEN** `factory list` does not list it

#### Scenario: Ended tasks with --all
- **WHEN** a task was closed today
- **THEN** `factory list` does not list it and `factory list --all` does

### Requirement: List text form
As text, `factory list` SHALL print one short row per task as the `cli` capability's "List text" says. An empty list SHALL print `no tasks; add one with \`factory add "<description>"\``, or with `--waiting` `no task is waiting on you`.

#### Scenario: Nothing waiting
- **WHEN** only a closed task exists
- **THEN** `factory list --waiting` prints `no task is waiting on you`

#### Scenario: Running and blocked
- **WHEN** an agent started 4 minutes ago on task 29 "Phone CLI", in planning
- **THEN** its row reads `#29  planning  agent · 4m  Phone CLI`

### Requirement: Lists leave archived tasks out
`factory list`, `factory list --waiting`, `factory list --all`, `GET /tasks` and every route that answers them SHALL leave archived tasks out. A task closed or cancelled today or in the 6 days before SHALL still be listed by `factory list --all` and by the routes.

#### Scenario: Board after midnight
- **WHEN** one task was cancelled yesterday and one closed today
- **THEN** `factory list --all` lists both

#### Scenario: Board over 3 days
- **WHEN** on Wednesday one task was cancelled on Saturday, one closed on Monday and one closed today
- **THEN** `factory list --all` lists all three

#### Scenario: Board over 7 days
- **WHEN** on Wednesday one task was cancelled on the Wednesday before, one closed on the Thursday before and one closed today
- **THEN** `factory list --all` lists the one closed today and the one closed on Thursday, not the one cancelled on the Wednesday before

#### Scenario: Every project
- **WHEN** a project has a task closed two weeks ago and a backlog task
- **THEN** `GET /tasks` lists only the backlog task under that project

## REMOVED Requirements

### Requirement: List every project
**Reason**: the CLI no longer lists every project: `factory list --all` now adds the project's ended tasks (see `cli` "List text").
**Migration**: run `factory list` in each project's repository or with `--project <name>`; `GET /tasks` (see `http-api`) still answers every project, with the same `--project` refusal.
