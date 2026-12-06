## MODIFIED Requirements

### Requirement: Task screen frame
The task screen SHALL show a "Board" button back to the board, the project name, and the task's "#<number>" (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";" (the full description as its tooltip either way). The top bar SHALL NOT say where the task stands: the phase beside the task and the side's box say it. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on task number 12 titled "Due dates for todos" and described "Add due dates to todos and a filter for overdue ones"
- **THEN** the header reads "#12 Due dates for todos" with "Add due dates to todos and a filter for overdue ones" as its tooltip
- **AND** the side still reads the full description

#### Scenario: Status said once
- **WHEN** a task queued "2 of 2" for an agent, or one an agent is building, is opened
- **THEN** the top bar shows neither "Waiting for an agent: 2 of 2 in the queue", "Agent is building" nor "Waiting on you"
