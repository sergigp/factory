## ADDED Requirements

### Requirement: Title made again after an edit
When the server edits a task's description, it SHALL answer at once with the task, its `title` null, and then, in the background, ask the title agent for a title of the new description, as after an add. A task that still has its title after the edit (its description did not change) SHALL keep it without asking the agent.

#### Scenario: New title after an edit
- **WHEN** a client sends `POST /projects/{p}/tasks/{t}/edit` with a new description and the title agent answers "Due dates and overdue filter"
- **THEN** the answer is 200 with the new description and `"title": null`
- **AND** soon after, the task shows `"title": "Due dates and overdue filter"` with the `updated_at` the edit answered with, and a `changed` event names the task

### Requirement: Title made from an older description is dropped
A title SHALL be stored only when the task still has no title and still has the description the title was made from. A title the agent made from a description that was edited meanwhile SHALL be dropped without failing.

#### Scenario: Edit while a title is being made
- **WHEN** the title agent is still making a title for a task and a human edits the task's description
- **THEN** the title made from the old description is not stored, and the task gets the title made from the new one
