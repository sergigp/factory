## MODIFIED Requirements

### Requirement: New task dialog
The "New task" dialog SHALL ask "What do you want?" and an optional "Short name" (blank is sent as none, so the factory derives it). "Add to backlog" and "Add and start planning" SHALL be disabled while the description is blank or while adding; the latter SHALL add, then plan the task. On success the dialog SHALL close; a refusal SHALL be shown in the dialog, which stays open. When the add succeeds but planning is refused, the dialog SHALL switch to an added state: it says "Added to the backlog as <slug>. Planning did not start.", its fields can no longer be edited, it offers "Close" and "Start planning" in place of "Cancel" and the add buttons, and "Start planning" (also what Enter does in the dialog) SHALL only ask the factory to plan that task, being disabled while it asks, closing the dialog when it goes through and showing a refusal in the dialog otherwise.

#### Scenario: Description required
- **WHEN** the description is blank
- **THEN** both add buttons are disabled

#### Scenario: Name taken
- **WHEN** the short name is already used
- **THEN** the dialog stays open showing "A task with that short name already exists. Pick another name."

#### Scenario: Planning refused after add
- **WHEN** the add succeeds and planning is refused
- **THEN** the refusal is shown in the dialog, the dialog says "Added to the backlog as <slug>. Planning did not start." and offers "Start planning" and "Close" but no add button, and the task stays in the backlog

#### Scenario: Planning started again from the dialog
- **WHEN** planning was refused after the add and the user clicks "Start planning" once the factory accepts it
- **THEN** the factory is asked only to plan the task already added, the dialog closes and the task moves to Planning

#### Scenario: Planning refused again
- **WHEN** planning was refused after the add and "Start planning" is refused again
- **THEN** the dialog stays in its added state showing the new refusal

#### Scenario: Closed after the refusal
- **WHEN** planning was refused after the add and the user clicks "Close"
- **THEN** the dialog closes and the task stays in the backlog

#### Scenario: Enter after the refusal
- **WHEN** planning was refused after the add and the user presses Enter in the dialog
- **THEN** the factory is asked only to plan the task already added, never to add it again

#### Scenario: Start planning is busy
- **WHEN** the user clicks "Start planning" in the added state
- **THEN** "Start planning" is disabled until the factory answers, so a double click asks once
