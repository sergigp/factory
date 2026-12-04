## MODIFIED Requirements

### Requirement: Task screen frame
The task screen SHALL show a "Board" button back to the board, the project name, the task's title, or its description while it has none (the full description as its tooltip either way), followed by "Waiting on you" when the task waits on the human or the agent status (e.g. "Agent is building") while an agent works. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on a task titled "Due dates for todos" and described "Add due dates to todos and a filter for overdue ones"
- **THEN** the header reads "Due dates for todos" with "Add due dates to todos and a filter for overdue ones" as its tooltip
- **AND** the side still reads the full description

### Requirement: Cancel dialog
"Cancel task" SHALL open a confirmation dialog "Cancel this task?" (subtitle "<title, or description while it has none> · in <Phase>") saying what happens to the worktree, branch and pull request, offering "Open worktree" when there is one, "Keep the task" and "Cancel task". On success it SHALL close, go to the board and say "Cancelled. The branch <branch> is kept." when the task had a branch, or just "Cancelled." when it had none. A refusal other than `work-would-be-lost` SHALL close the dialog and show in the banner over the task screen.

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

#### Scenario: Titled task
- **WHEN** the task titled "Due dates for todos" is in Building
- **THEN** the dialog's subtitle reads "Due dates for todos · in Building"
