## MODIFIED Requirements

### Requirement: Project archive route
`GET /api/v1/projects/{p}/archive` SHALL answer the project's archived list `{tasks, counts, more}` (see `task-lifecycle`). Its `search`, `outcome`, `sort`, `offset` and `limit` queries SHALL be passed to the list as given; an `offset` or `limit` that is not a whole number SHALL be refused with `invalid-input` and a message starting with "invalid query: ".

#### Scenario: Archive of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?outcome=cancelled&limit=1`
- **THEN** the answer is 200 with `{"tasks": [...], "counts": {...}, "more": ...}`, at most one task, each `{slug, number, title, description, outcome: "cancelled", pull_request_url, closed_at, cost_usd, agent_seconds}`

#### Scenario: Sorted by cost
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?sort=cost`
- **THEN** the archived tasks are answered most expensive first

#### Scenario: Offset that is not a number
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?offset=next`
- **THEN** the answer is 400 `invalid-input` with a message starting with "invalid query: "

#### Scenario: Unknown outcome
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?outcome=lost`
- **THEN** the answer is 400 `invalid-input` "unknown outcome 'lost'; expected one of: merged, closed, cancelled"

## ADDED Requirements

### Requirement: Project archive stats route
`GET /api/v1/projects/{p}/archive/stats` SHALL answer the project's archive stats `{tasks_merged, spent_usd, median_agent_seconds, median_cost_usd, cost_by_phase}` (see `task-lifecycle`), dollars as numbers.

#### Scenario: Stats of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive/stats`
- **THEN** the answer is 200 with `{"tasks_merged": …, "spent_usd": …, "median_agent_seconds": …, "median_cost_usd": …, "cost_by_phase": {"planning": …, "building": …, "verification": …, "publishing": …, "review": …}}`

#### Scenario: Unknown project
- **WHEN** a client sends `GET /api/v1/projects/nowhere/archive/stats`
- **THEN** the answer is the same error `GET /api/v1/projects/nowhere/archive` gives
