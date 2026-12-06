## ADDED Requirements

### Requirement: Changed files in the task status
The status of a task (`factory status --json`, `GET …/tasks/{t}`) SHALL carry `changes`: `{files, insertions, deletions}` the commits of its branch change against its base branch (from where they diverged), uncommitted files left out; a binary file counts as a file with no lines. A task without a worktree SHALL have `changes: null`. Only the status reads it: task lists and the board SHALL carry `changes: null`.

#### Scenario: A branch that changes two files
- **WHEN** a task's branch adds a 3-line file and changes one line of another against its base
- **THEN** its status has `"changes": {"files": 2, "insertions": 4, "deletions": 1}`

#### Scenario: No worktree
- **WHEN** a task in the backlog is shown
- **THEN** its status has `"changes": null`
