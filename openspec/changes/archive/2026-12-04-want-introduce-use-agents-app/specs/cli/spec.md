## MODIFIED Requirements

### Requirement: Task view text
The human view of a task (`status`, `add`, `plan`, `build`, `feedback`, `report`, `answer`, `close`, `cancel`, `run`) SHALL be a line `<slug>  [<phase>]` followed by indented lines with labels padded to 14 characters, each only when it has a value, ending with `waits on:` and one `next:` line per legal command.

#### Scenario: New task
- **WHEN** the user runs `factory add "Add due dates to todos"`
- **THEN** stdout is `add-due-dates-todos  [backlog]`, `  description:  Add due dates to todos`, `  waits on:     human`, `  next:         factory plan add-due-dates-todos`

#### Scenario: Optional lines in order
- **WHEN** a task has values for them
- **THEN** `title:` comes before `description:`, and after `description:` come `note:`, `comment:`, `blocked:`, `reported:`, `failed gates: <n> (a human is needed at <cap+1>)`, `failed on:`, `pull request:`, `worktree:`, `branch:`, `task files:`, `plan:`, `playbook:` (or `playbook:     none, the phase cannot run: <problem>`), `waits on:`, `agent:        running`, `problem:`, then the `next:` lines

#### Scenario: Titled task
- **WHEN** the user runs `factory status add-due-dates-todos` on a task titled "Due dates for todos"
- **THEN** the line after `add-due-dates-todos  [backlog]` is `  title:        Due dates for todos`, followed by `  description:  Add due dates to todos`
