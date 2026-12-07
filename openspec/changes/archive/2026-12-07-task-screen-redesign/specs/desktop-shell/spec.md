## ADDED Requirements

### Requirement: Fake task screen states
The fake factory SHALL remove an image of a backlog task as the factory does, refusing it in another phase with "cannot remove images from a task in <phase>" and for a name the task does not list. Its sample data SHALL hold, besides its other tasks, a backlog task with images, a task blocked with a plan gap, a building task whose agent writes lines to its log, and a task in review with pull request status (one failing CI check), comments, changes and sessions of several phases, so every state card and every document of the task screen shows something with `npm run dev:fake`.

#### Scenario: Every card on screen
- **WHEN** the app runs with `npm run dev:fake`
- **THEN** the sample board has tasks that open on the Needs you card for questions, findings, a plan gap, a block, a plan verdict and an approval, on the Agent running card with log lines, on the Not started card with images, and on the neutral card

#### Scenario: Remove an image in the fake
- **WHEN** the fake factory is asked to remove `01-sketch.png` of a backlog task that has it
- **THEN** the task's attachments no longer list it
