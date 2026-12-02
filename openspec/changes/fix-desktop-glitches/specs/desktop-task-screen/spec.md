## MODIFIED Requirements

### Requirement: Cancel dialog
"Cancel task" SHALL open a confirmation dialog "Cancel this task?" (subtitle "<description> · in <Phase>") saying what happens to the worktree, branch and pull request, offering "Open worktree" when there is one, "Keep the task" and "Cancel task". On success it SHALL close, go to the board and say "Cancelled. The branch <branch> is kept." when the task had a branch, or just "Cancelled." when it had none. A refusal other than `work-would-be-lost` SHALL close the dialog and show in the banner over the task screen.

#### Scenario: What it says
- **WHEN** the task has a worktree, branch `b` and no pull request
- **THEN** the dialog lists "Its worktree is removed.", "Its branch b is kept, so committed work can be recovered." and "It has no pull request to close."

#### Scenario: Cancelled with a branch
- **WHEN** a task with branch `b` is cancelled
- **THEN** the app goes to the board and says "Cancelled. The branch b is kept."

#### Scenario: Cancelled from the backlog
- **WHEN** a backlog task, which has no branch, is cancelled
- **THEN** the app goes to the board and says "Cancelled." without naming a branch

#### Scenario: Other refusal
- **WHEN** cancelling is refused for another reason
- **THEN** the dialog closes and the refusal banner shows it over the task screen
