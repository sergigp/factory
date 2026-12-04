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
- **THEN** the Logs tab starts with "An agent has been at work for 23 min."

#### Scenario: Waiting for the usage limit
- **WHEN** a task is queued, not paused, with no problem, and the scheduler's `usage_limit_resets_at` is today at 19:30 local time
- **THEN** the Logs tab starts with "Waiting: the Claude usage limit resets at 19:30."
