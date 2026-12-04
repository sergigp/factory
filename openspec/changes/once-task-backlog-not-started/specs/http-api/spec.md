## MODIFIED Requirements

### Requirement: Task command routes
The API SHALL have these command routes on a task, relative to `/api/v1/projects/{p}/tasks/{t}`: `DELETE` on the task (`remove`), `POST /plan`, `POST /run`, `POST /questions`, `POST /findings`, `POST /findings/fixed`, and `POST /{verb}` for `build`, `close`, `advance`, `feedback`, `answer`, `cancel`, `report` and `edit`. An `advance` that did not move the task SHALL still be 200.

#### Scenario: Verb bodies
- **WHEN** a client posts a verb
- **THEN** `build`, `close`, `advance`, `plan` and `run` need no body (one sent to `run` is ignored), `feedback` takes `{text}`, `answer` `{answers?: [{question, answer}], decisions?: [{finding, decision}], comment?}`, `cancel` `{force?}` (default false), `report` `{outcome, reason?}`, `edit` `{description}`, `questions` `{question, context?, options, recommendation}`, `findings` `{severity, category, location, summary, status, risk?, recommendation?}`, `findings/fixed` `{ids}`

#### Scenario: Verb answers
- **WHEN** a command succeeds
- **THEN** `DELETE` answers `{slug, phase}`, `advance` answers `{slug, from, to, moved, blocked, waits_on, checks, next_steps}`, `questions` the question, `findings` the finding, and the others the task

#### Scenario: Advance that does not move
- **WHEN** a client posts `…/advance` and the gate fails
- **THEN** the answer is 200 with `moved: false` and `from` equal to `to`

#### Scenario: Edit a backlog task
- **WHEN** a client posts `…/edit` with `{"description": "Add due dates and an overdue filter"}` on a backlog task
- **THEN** the answer is 200 with the task, its new description and `"title": null`, and a `changed` event names the task
