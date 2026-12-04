## MODIFIED Requirements

### Requirement: System notifications for waiting tasks
Only in the desktop window talking to a server, the app SHALL show one system notification per `waits-on-human` event about a task, besides the notifications for ended phases, failed runs and readiness changes, and none for other events, reconnections or board reads. It SHALL read the board first: a task no longer waiting on the human, or gone, SHALL NOT be notified; one it cannot read SHALL be notified without a reason. The title SHALL be "<project>: <slug>". The browser and the fake SHALL show no notifications and ask no permission.

#### Scenario: Plan ready
- **WHEN** the server says `todo-cli`/`add-tags` waits on the human and it is ready to build
- **THEN** a notification "todo-cli: add-tags" / "The plan is ready for you to judge." is shown

#### Scenario: Answered before read
- **WHEN** the task no longer waits on the human when the app reads it
- **THEN** no notification is shown

#### Scenario: Unreadable
- **WHEN** the server does not answer, or the project's tasks cannot be read
- **THEN** the notification body is "Waiting on you."

### Requirement: Notification permission and clicks
The desktop app SHALL ask the system for permission once, before its first notification, and show nothing if refused or if permission cannot be determined; a failure to show SHALL be silent. A click on a notification about a task SHALL bring the window forward (unminimise, show, focus) and open that task: select its project, clear any refusal, close any dialog and show the task screen. A click on a notification about a project SHALL bring the window forward and show that project's board, closing any dialog. When the board is loaded and does not list the notification's project, a click SHALL instead leave the screen, any dialog and any refusal as they are and say "<project> is no longer on the board.". Actions other than a click SHALL be ignored.

#### Scenario: Click
- **WHEN** the user clicks a notification about `yarrtube`/`fix-dates` while a dialog is open on `todo-cli`
- **THEN** the window comes forward, the dialog closes and the task screen of `fix-dates` in `yarrtube` is shown

#### Scenario: Click about a project no longer listed
- **WHEN** the user clicks a notification about `gone`/`fix-dates` while the board of `todo-cli` is shown and `gone` is not on the board
- **THEN** the board of `todo-cli` stays on screen and the app says "gone is no longer on the board."

#### Scenario: Click on a readiness notification
- **WHEN** the user clicks a notification about the project `yarrtube` while the task screen of a `todo-cli` task is shown
- **THEN** the window comes forward and the board of `yarrtube` is shown

## ADDED Requirements

### Requirement: Notifications for ended phases
On each `agent-finished` event about a task, the desktop app SHALL read the task and its timeline and notify "<project>: <slug>" with how the newest session's phase ended, unless the task is gone or cannot be read, waits on the human (its `waits-on-human` notification says it), or its timeline's newest entry is a run failure (its `run-failed` notification says it).

#### Scenario: Ended waiting on the human
- **WHEN** a planning session ended and the task is blocked on questions
- **THEN** only the `waits-on-human` notification is shown

### Requirement: Ended phase sentences
The body SHALL be "<Phase> agent finished after <duration>" ("<Phase> agent finished" when unknown) followed by: ": checks passed, now in <Phase>." when the task moved on; ": checks failed (<failed names>), round <failed_gates> of <round_cap>. An agent tries again." after a failed gate round; ": it reported nothing, round <failed_gates> of <round_cap>. An agent tries again." when its agent reported nothing; "." otherwise.

#### Scenario: Phase passed
- **WHEN** a building session of `todo-cli`/`add-tags` ended after 39 minutes and the task is now in verification
- **THEN** a notification "todo-cli: add-tags" / "Building agent finished after 39m 0s: checks passed, now in Verification." is shown

#### Scenario: Gate failed
- **WHEN** a building session ended after 75 seconds, a gate round after it failed on lint, and the task has 1 failed gate of a cap of 2
- **THEN** the body reads "Building agent finished after 1m 15s: checks failed (lint), round 1 of 2. An agent tries again."

### Requirement: Notifications for failed runs
On each `run-failed` event about a task, the desktop app SHALL notify "<project>: <slug>" / "No agent started: <problem>" with the task's `problem` as read from the board, or "No agent started." when the task cannot be read or has no problem. A task gone from the board SHALL NOT be notified.

#### Scenario: Missing worktree
- **WHEN** the server says the run of `todo-cli`/`a-nowhere` failed and its problem is "task 'a-nowhere' has no worktree to work in"
- **THEN** a notification "todo-cli: a-nowhere" / "No agent started: task 'a-nowhere' has no worktree to work in" is shown

### Requirement: Notifications for readiness changes
The desktop app SHALL remember each project's readiness from its board reads after it starts notifying, and on each `changed` event about a project with no task, read the board and notify "<project>" when the project went from ready to not ready, with "Not ready: <missing joined by '; '>", and when it went from not ready to ready, with "Ready again: agents can start.". A project not read before SHALL NOT be notified.

#### Scenario: Playbooks removed
- **WHEN** `yarrtube` was ready, and after a `changed` event with no task it is not ready, missing "no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** a notification "yarrtube" / "Not ready: no playbook declared for planning; set `playbook` under [planning] in the config" is shown

#### Scenario: Fixed
- **WHEN** `yarrtube` was not ready and becomes ready
- **THEN** a notification "yarrtube" / "Ready again: agents can start." is shown

#### Scenario: First read
- **WHEN** the app starts while `yarrtube` is not ready
- **THEN** no notification is shown for it
