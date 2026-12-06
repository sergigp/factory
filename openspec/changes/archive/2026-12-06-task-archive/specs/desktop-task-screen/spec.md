## ADDED Requirements

### Requirement: Archived task is read-only
A task whose view says `archived` SHALL open in the normal task screen with every tab and detail, and without any control that moves or changes it: no move box, no "Cancel task", no "Remove record", no route switch, no description edit, no image attach. Links that only open something (the pull request, a log, a diagram) SHALL stay.

#### Scenario: Merged last week
- **WHEN** a task merged last week with a human route is opened from the Archive
- **THEN** its Overview, Plan, Activity and Logs tabs and its "PR #<n> ↗" link are shown, and no button switches its route or removes it

#### Scenario: Closed today
- **WHEN** a task closed today is opened from Done today
- **THEN** "Remove record" is offered as before

### Requirement: Back to the Archive
A task opened from the Archive SHALL have "‹ Archive" in place of "‹ Board" in its top bar, going back to the Archive.

#### Scenario: Back
- **WHEN** the user opens an archived task from the Archive and clicks "‹ Archive"
- **THEN** the Archive screen is shown again

### Requirement: Copy a cancelled task
The side of a cancelled task, archived or not, SHALL offer "Copy into a new task". It SHALL open the New task dialog with "What do you want?" filled with the task's description and the task's images picked; the dialog then works as for any new task. An image that cannot be read SHALL be left out, with the notice "Not every image could be copied.".

#### Scenario: Copy with images
- **WHEN** the user clicks "Copy into a new task" on a cancelled task described "Sync todos with a remote server." with one image `sketch.png`
- **THEN** the New task dialog opens with that description and `sketch.png` picked, and "Add to backlog" adds a new task with both

#### Scenario: Image gone
- **WHEN** one of the task's images cannot be read
- **THEN** the dialog opens with the description and the other images, and "Not every image could be copied." is shown

#### Scenario: Not offered elsewhere
- **WHEN** a closed or a building task is opened
- **THEN** "Copy into a new task" is not offered

## MODIFIED Requirements

### Requirement: Cancel and remove
The side SHALL offer "Cancel task" for any task not closed or cancelled, and "Remove record" only for tasks in backlog, closed or cancelled that are not archived. Removing SHALL need no confirmation, go back to the board on success and stay on the task with the refusal otherwise.

#### Scenario: Task in progress
- **WHEN** a building task is opened
- **THEN** "Cancel task" is offered and "Remove record" is not

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** only "Remove record" is offered

#### Scenario: Archived task
- **WHEN** a task cancelled last week is opened
- **THEN** neither "Cancel task" nor "Remove record" is offered

