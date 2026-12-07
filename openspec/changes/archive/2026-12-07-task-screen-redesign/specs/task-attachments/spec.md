## ADDED Requirements

### Requirement: Remove an image of a backlog task
The system SHALL remove an image of a task in `backlog` by its name: its file is deleted and the reply is the attachment as it was, `{name, media_type, bytes, path}`. Removing SHALL NOT change the task's record nor renumber the other images. A task in any other phase SHALL be refused with `illegal-move` "cannot remove images from a task in <phase>"; a name the task does not list with `attachment-not-found` "attachment '<name>' not found for task '<slug>'"; a task that does not exist with `not-found`. Nothing SHALL be removed on a refusal.

#### Scenario: Remove a screenshot
- **WHEN** a human removes `01-screenshot.png` of `add-due-dates`, in the backlog with `01-screenshot.png` and `02-mockup.jpg`
- **THEN** the reply is `01-screenshot.png`'s attachment, the file is gone, `attachments` lists only `02-mockup.jpg`, and the task's record is unchanged

#### Scenario: Next image after a removal
- **WHEN** a task has `02-mockup.jpg` left after `01-screenshot.png` was removed, and a PNG named `bug.png` is attached
- **THEN** it is named `03-bug.png`

#### Scenario: Task past the backlog
- **WHEN** a human removes an image of a task in `planning`
- **THEN** the command fails with `illegal-move` "cannot remove images from a task in planning" and the image stays

#### Scenario: Name outside the attachments
- **WHEN** a human removes `../task.json` of `add-due-dates`
- **THEN** the command fails with `attachment-not-found` "attachment '../task.json' not found for task 'add-due-dates'" and nothing is removed
