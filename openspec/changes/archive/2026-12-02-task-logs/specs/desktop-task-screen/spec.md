# Spec Delta

## ADDED Requirements

### Requirement: Task and Logs tabs
The middle of the task screen SHALL offer two tabs, "Task" and "Logs", on every task. "Task" SHALL show the panel chosen by the task's need (see "Main panel by need") and be selected when the screen opens; "Logs" SHALL show the task's logs. The tab chosen SHALL stay while the task is read again.

#### Scenario: Logs of a task with no agent run
- **WHEN** the user opens a task in planning that no agent has run and clicks "Logs"
- **THEN** the Logs tab is shown instead of the task's panel, and "Task" brings the panel back

#### Scenario: Task read again
- **WHEN** the Logs tab is shown and the factory changes the task
- **THEN** the Logs tab stays shown with the task's logs read again

### Requirement: What the factory does with the task now
The Logs tab SHALL start with a line saying where the task stands with the scheduler, from its status (see `scheduler`): "An agent is at work." while a run holds it; "Waiting for an agent: <i> of <n> in the queue." when queued; "Waiting: the scheduler is paused." when its queue entry is paused; "No agent started: <problem>" in danger tone when it has a problem. A task in none of these SHALL get no line.

#### Scenario: Preflight refused
- **WHEN** a task in planning is queued with problem "cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** the Logs tab starts with "No agent started: cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"

#### Scenario: Status cannot be read
- **WHEN** the scheduler's status cannot be read
- **THEN** the Logs tab shows no such line and still lists the timeline

### Requirement: Timeline in the Logs tab
The Logs tab SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as the agent sessions show it and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in danger tone; a gate as "Checks passed" or "Checks failed: <failed names>". A failure to read it as a danger notice.

#### Scenario: Session that reported nothing
- **WHEN** a building session exited with status 1 after 75 seconds without reporting
- **THEN** its row reads "Building agent: the agent exited with status 1, 1m 15s, reported nothing" with "Open log"

#### Scenario: Task just added
- **WHEN** a task just added is opened on the Logs tab
- **THEN** it lists one row, "Task added to the backlog."

### Requirement: Gate rounds in the Logs tab
A gate row SHALL open to list its checks as Pass or Fail and the detail of each failed one, as the checks panel shows checks run by hand. It SHALL be closed when shown.

#### Scenario: Open a failed round
- **WHEN** the user opens a "Checks failed: lint" row
- **THEN** build, test and lint are listed with lint as Fail, and lint's detail is shown

### Requirement: Session state in sentences
A session with no end recorded SHALL read "running" when it is the newest session and an agent runs the task, and "no end recorded" otherwise. Its outcome SHALL read "reported done", "reported a gap in the plan", "stopped for you" or "reported nothing", and its duration as "<m>m <s>s" or nothing when unknown.

#### Scenario: Session at work
- **WHEN** the newest session has no end recorded and an agent runs the task
- **THEN** its row reads "<Phase> agent: running"

#### Scenario: Server restarted during a session
- **WHEN** an older session has no end recorded
- **THEN** its row reads "<Phase> agent: no end recorded, reported nothing"

## MODIFIED Requirements

### Requirement: Agent sessions and log dialog
Where shown, "Agent sessions" SHALL list the task's sessions from its timeline latest first with their time ("HH:MM" today, "<day> <Mon>" before), phase and outcome as the Logs tab says them, each with "Open log", and be hidden when there are none. The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the log text as is, "The session wrote nothing." when empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

#### Scenario: Second session in the same second
- **WHEN** a task's sessions log to `20260101T000000Z-building.jsonl` and `20260101T000000Z-building-2.jsonl`
- **THEN** both sessions show the phase "Building", the `-2` one listed first

#### Scenario: Outcome shown
- **WHEN** a planning session's agent reported `done`
- **THEN** its row reads "Planning · reported done"
