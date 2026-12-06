## MODIFIED Requirements

### Requirement: List archived tasks
`factory list --archived` SHALL return `{tasks, counts, more}`: the project's archived tasks, newest `closed_at` first then by slug, each `{slug, number, title, description, outcome, pull_request_url, closed_at, cost_usd, agent_seconds}`, `cost_usd` its cost in dollars and `agent_seconds` its agent time (see `task-usage`). `search` SHALL keep tasks whose title or description contains it, ignoring case and surrounding blanks; `outcome` SHALL keep one outcome. `offset` (default 0) and `limit` (1–200, default 50) SHALL page what is kept.

#### Scenario: Newest first
- **WHEN** one task was cancelled 3 days ago and one merged 2 days ago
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

### Requirement: Archived list refusals
The archived list SHALL fail with `invalid-input` and change nothing for a `limit` outside 1–200 ("limit must be between 1 and 200, not <n>"), an unknown `outcome` ("unknown outcome '<value>'; expected one of: merged, closed, cancelled") or an unknown `sort` ("unknown sort '<value>'; expected one of: newest, cost, longest").

#### Scenario: Limit zero
- **WHEN** the archived list is asked for with `limit` 0
- **THEN** it fails with `invalid-input` "limit must be between 1 and 200, not 0"

#### Scenario: Unknown outcome
- **WHEN** the archived list is asked for with `outcome` `lost`
- **THEN** it fails with `invalid-input` "unknown outcome 'lost'; expected one of: merged, closed, cancelled"

#### Scenario: Unknown sort
- **WHEN** the archived list is asked for with `sort` `cheapest`
- **THEN** it fails with `invalid-input` "unknown sort 'cheapest'; expected one of: newest, cost, longest"

## ADDED Requirements

### Requirement: Archive sort
The archived list SHALL take `sort`: `newest` (the default) lists newest `closed_at` first; `cost` lists the highest cost first; `longest` lists the most agent time first. Ties SHALL fall back to newest `closed_at` first, then slug. Search, outcome, counts and paging SHALL work the same under every sort.

#### Scenario: Most expensive first
- **WHEN** archived tasks cost $5, $40 and $12 and `sort` is `cost`
- **THEN** they are listed $40, $12, $5

#### Scenario: Longest first
- **WHEN** archived tasks took 600, 11400 and 3000 agent seconds and `sort` is `longest`
- **THEN** they are listed 11400, 3000, 600

#### Scenario: Tie
- **WHEN** two archived tasks both cost $5 and `sort` is `cost`
- **THEN** the one closed later is listed first

### Requirement: Archive stats
The project's archive stats SHALL be `{tasks_merged, spent_usd, median_agent_seconds, median_cost_usd, cost_by_phase}` over the tasks closed or cancelled since the server's local midnight 29 days before today, today included. `tasks_merged` counts those whose outcome is `merged`; `spent_usd` sums their cost, cancelled and closed ones included; `cost_by_phase` is `{planning, building, verification, publishing, review}` in dollars summed over them.

#### Scenario: Last 30 days
- **WHEN** within 30 days 2 tasks merged costing $20 and $30, 1 was cancelled costing $4, 1 merged today costing $6, and one merged 40 days ago costing $100
- **THEN** `tasks_merged` is 3 and `spent_usd` is 60

#### Scenario: Cost by phase
- **WHEN** the only task in the window spent $3 planning, $10 building and $1 in revise
- **THEN** `cost_by_phase` is `{"planning": 3, "building": 10, "verification": 0, "publishing": 0, "review": 1}`

#### Scenario: Task in flight
- **WHEN** a task in building spent $8 this week
- **THEN** it counts in none of the stats

#### Scenario: Ended today
- **WHEN** a task merged today, so is not archived yet
- **THEN** it counts in the stats

### Requirement: Archive stats medians
`median_agent_seconds` and `median_cost_usd` SHALL be the medians of the agent time and of the cost of every task in the stats' window, whatever its outcome: the middle value, or with an even count the mean of the two middle ones (agent seconds rounded down to a whole second). With no task in the window both SHALL be null.

#### Scenario: Odd count
- **WHEN** the window holds tasks of 600, 9600 and 3000 agent seconds costing $5, $40 and $12
- **THEN** `median_agent_seconds` is 3000 and `median_cost_usd` is 12

#### Scenario: Even count
- **WHEN** the window holds tasks of 600 and 3001 agent seconds costing $5 and $12
- **THEN** `median_agent_seconds` is 1800 and `median_cost_usd` is 8.5

#### Scenario: Nothing ended
- **WHEN** no task ended in the last 30 days
- **THEN** the stats are `{"tasks_merged": 0, "spent_usd": 0, "median_agent_seconds": null, "median_cost_usd": null, "cost_by_phase": {…every phase 0}}`
