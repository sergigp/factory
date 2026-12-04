## ADDED Requirements

### Requirement: Editing the description of a backlog task
Beside a task in `backlog`, the side SHALL offer "Edit description" under the description. It SHALL replace the description with a text box labelled "Description" holding the current description, a "Save description" button, disabled while the text is blank or unchanged, and a "Discard changes" button that restores the description untouched. Saving SHALL ask the factory to edit the task, stay on the task, show the new description and say "Description saved." in the status line; a refusal SHALL go to the banner and keep the text box with what was typed. No other phase SHALL offer "Edit description".

#### Scenario: Edit and save
- **WHEN** the user opens a backlog task, clicks "Edit description", types a new description and clicks "Save description"
- **THEN** the factory is asked to edit the task with the new description, the side shows the new description, the status line says "Description saved." and the history's latest line reads "You edited the description."

#### Scenario: Nothing to save
- **WHEN** the text box is blank or holds the current description
- **THEN** "Save description" is disabled

#### Scenario: Discard
- **WHEN** the user clicks "Discard changes" after typing
- **THEN** the side shows the description as it was and nothing is sent

#### Scenario: Task past the backlog
- **WHEN** a planning task is opened
- **THEN** "Edit description" is not offered

## MODIFIED Requirements

### Requirement: History sentences
The app SHALL say each history event as a sentence, appending ": <note>" where shown as [note], and SHALL show an unknown event as "<event>[: note].".

#### Scenario: Human events
- **WHEN** the events are created, edited, started, approved, feedback, answered, decided, closed, cancelled
- **THEN** they read "Task added to the backlog.", "You edited the description.", "You started planning.", "You approved the plan[note].", "You sent the plan back[note].", "You answered[note].", "You decided[note].", "You closed the task.", "You cancelled the task."

#### Scenario: Agent and factory events
- **WHEN** the events are agent started, agent stalled, reported done, reported plan-gap, needs-human, gate failed, done, plan-gap
- **THEN** they read "An agent started <phase>.", "The agent ended with nothing to act on[note].", "The agent said it is done[note].", "The agent found a gap in the plan[note].", "Stopped for you[note].", "Checks failed[note].", "Moved to <Phase>[note].", "Back to <Phase> for a gap in the plan[note]."
