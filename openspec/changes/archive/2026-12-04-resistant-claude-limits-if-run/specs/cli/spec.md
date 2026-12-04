## MODIFIED Requirements

### Requirement: Scheduler, history and project text
`scheduler` verbs SHALL print `scheduler:  paused|running|running, paused for <names>`, then, while the scheduler waits for the usage limit, `limit:      the Claude usage limit was reached; agents start again at <usage_limit_resets_at>`, then `agents:     <n> at work, <max> at once`, then `  running:  <project>/<task>` per agent and `  waiting:  <project>/<task>` per queued task, suffixed `  not started: <problem>` or `  paused`. `history` SHALL print one line per entry, oldest first. `projects` SHALL print `<name>  <repository>` per project, names padded to the longest.

#### Scenario: History line
- **WHEN** the user runs `factory history t` on a task just added
- **THEN** stdout is one line like `2026-12-02 08:15:11  [backlog]  created`, with `[<from>] -> [<to>]` for a move and `: <note>` appended when the entry has a note

#### Scenario: Scheduler paused
- **WHEN** the scheduler is paused and nothing runs, with 3 agents allowed
- **THEN** stdout is `scheduler:  paused` and `agents:     0 at work, 3 at once`

#### Scenario: Scheduler waiting for the usage limit
- **WHEN** the scheduler runs, waits for the usage limit until 2026-12-04T19:30:00Z and nothing runs, with 3 agents allowed
- **THEN** stdout is `scheduler:  running`, `limit:      the Claude usage limit was reached; agents start again at 2026-12-04T19:30:00Z` and `agents:     0 at work, 3 at once`
