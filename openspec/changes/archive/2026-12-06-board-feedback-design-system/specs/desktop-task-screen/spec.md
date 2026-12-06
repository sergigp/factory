## MODIFIED Requirements

### Requirement: What the factory does with the task now
The Logs tab SHALL start with a line saying where the task stands with the scheduler, from its status (see `scheduler`): "An agent has been at work for <elapsed>." while a run holds it and the task's `agent_started_at` is known, "An agent is at work." while a run holds it otherwise; "Waiting for an agent: <i> of <n> in the queue." when queued; "Waiting: the scheduler is paused." when its queue entry is paused; "Waiting: the Claude usage limit resets at <time>." when it is queued, not paused, and the scheduler's `usage_limit_resets_at` is set (the time as the app's clock times say it); "No agent started: <problem>" in danger tone when it has a problem. A task in none of these SHALL get no line.

#### Scenario: Preflight refused
- **WHEN** a task in planning is queued with problem "cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** the Logs tab starts with "No agent started: cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"

#### Scenario: Status cannot be read
- **WHEN** the scheduler's status cannot be read
- **THEN** the Logs tab shows no such line and still lists the timeline

#### Scenario: Agent at work for a while
- **WHEN** a run holds a task whose `agent_started_at` is 23 minutes ago
- **THEN** the Logs tab starts with "An agent has been at work for 23 m."

#### Scenario: Waiting for the usage limit
- **WHEN** a task is queued, not paused, with no problem, and the scheduler's `usage_limit_resets_at` is today at 19:30 local time
- **THEN** the Logs tab starts with "Waiting: the Claude usage limit resets at 19:30."

### Requirement: Session state in sentences
A session with no end recorded SHALL read "running for <elapsed>" when it is the newest session and an agent runs the task, and "no end recorded" otherwise. Its outcome SHALL read "reported done", "reported a gap in the plan", "stopped for you" or "reported nothing", and its duration as "<m>m <s>s" or nothing when unknown.

#### Scenario: Session at work
- **WHEN** the newest session started 5 minutes ago, has no end recorded and an agent runs the task
- **THEN** its row reads "<Phase> agent: running for 5 m"

#### Scenario: Server restarted during a session
- **WHEN** an older session has no end recorded
- **THEN** its row reads "<Phase> agent: no end recorded, reported nothing"

### Requirement: Time in the phase
The "Phase" section SHALL show "In this phase: <time>", the time since the task entered its current phase: the latest history entry that moved it into that phase, or the entry that created it for a task in the backlog. The time SHALL read "just now" under a minute, then whole days, hours and minutes as "<d> d <h> h <m> m" with the zero parts left out ("1 m", "1 h", "1 h 5 m", "2 d 3 h"). It SHALL stay current while the screen is open. With no such history entry, only the label SHALL be shown.

#### Scenario: Entered a while ago
- **WHEN** a task that moved to ready-to-build 25 minutes ago is opened
- **THEN** the "Phase" section reads "In this phase: 25 m"

#### Scenario: Just entered
- **WHEN** a task that moved to planning 30 seconds ago is opened
- **THEN** the "Phase" section reads "In this phase: just now"

#### Scenario: Back in a phase
- **WHEN** a task went planning → ready-to-build 50 minutes ago and was sent back to planning 10 minutes ago
- **THEN** the "Phase" section reads "In this phase: 10 m"

#### Scenario: Phase entry unknown
- **WHEN** a task in publishing has no history entry that moved it into publishing
- **THEN** the "Phase" section shows "Publishing" and no "In this phase" line

### Requirement: Usage beside the task
The side SHALL show a "Usage" section just above "Activity", with one row per phase that has an agent session, in pipeline order (Planning, Building, Verification, Publishing), then a "Total" row. Each row SHALL show the phase label, the summed run time of its sessions ("<1 m", "23 m", "1 h 5 m"), the summed cost, and the summed output and cache-write tokens. The section SHALL be hidden when the task has no session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** "Usage" lists "Planning" with "12 m" and "$4.23", "Building" with "1 h 5 m" and "$7.40", then "Total" with "1 h 17 m" and "$11.63"

#### Scenario: No session
- **WHEN** a task in the backlog is opened
- **THEN** the side has no "Usage" section
