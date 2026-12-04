## MODIFIED Requirements

### Requirement: Agent sessions and log dialog
Where shown, "Agent sessions" SHALL list the task's sessions from its timeline latest first with their time as the Logs tab says times, phase and outcome as the Logs tab says them, each with "Open log", and be hidden when there are none. The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the session as a transcript (see `agent-transcript`), "The session wrote nothing." when its log is empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

#### Scenario: Second session in the same second
- **WHEN** a task's sessions log to `20260101T000000Z-building.jsonl` and `20260101T000000Z-building-2.jsonl`
- **THEN** both sessions show the phase "Building", the `-2` one listed first

#### Scenario: Outcome shown
- **WHEN** a planning session's agent reported `done`
- **THEN** its row reads "Planning · reported done"

### Requirement: What the factory does with the task now
The Logs tab SHALL start with a line saying where the task stands with the scheduler, from its status (see `scheduler`): "An agent has been at work for <elapsed>." while a run holds it and the task's `agent_started_at` is known, "An agent is at work." while a run holds it otherwise; "Waiting for an agent: <i> of <n> in the queue." when queued; "Waiting: the scheduler is paused." when its queue entry is paused; "No agent started: <problem>" in danger tone when it has a problem. A task in none of these SHALL get no line.

#### Scenario: Preflight refused
- **WHEN** a task in planning is queued with problem "cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** the Logs tab starts with "No agent started: cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"

#### Scenario: Status cannot be read
- **WHEN** the scheduler's status cannot be read
- **THEN** the Logs tab shows no such line and still lists the timeline

#### Scenario: Agent at work for a while
- **WHEN** a run holds a task whose `agent_started_at` is 23 minutes ago
- **THEN** the Logs tab starts with "An agent has been at work for 23 min."

### Requirement: Session state in sentences
A session with no end recorded SHALL read "running for <elapsed>" when it is the newest session and an agent runs the task, and "no end recorded" otherwise. Its outcome SHALL read "reported done", "reported a gap in the plan", "stopped for you" or "reported nothing", and its duration as "<m>m <s>s" or nothing when unknown.

#### Scenario: Session at work
- **WHEN** the newest session started 5 minutes ago, has no end recorded and an agent runs the task
- **THEN** its row reads "<Phase> agent: running for 5 min"

#### Scenario: Server restarted during a session
- **WHEN** an older session has no end recorded
- **THEN** its row reads "<Phase> agent: no end recorded, reported nothing"

## ADDED Requirements

### Requirement: Times in the Logs tab
The Logs tab and the agent sessions list SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

#### Scenario: Yesterday
- **WHEN** today is 4 December 2026 and an entry is at 3 December 2026, 18:02
- **THEN** its time reads "3 Dec 18:02"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** its time reads "28 Nov 2025 09:15"
