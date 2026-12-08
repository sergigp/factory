## MODIFIED Requirements

### Requirement: Archived task is read-only
A task whose view says `archived` SHALL open in the normal task screen with every document and detail, and without any control that moves or changes it: no button in the state card, no "Cancel task", "Delete task" or "Remove record", no route switch, no request editing, no image attach or removal. Links that only open something (the pull request, a log, a diagram, a file in VS Code) SHALL stay.

#### Scenario: Merged last week
- **WHEN** a task merged last week with a human route is opened from the Archive
- **THEN** its documents and its pull request card with "Open on GitHub ↗" are shown, and no button switches its route or removes it

#### Scenario: Closed today
- **WHEN** a task closed today is opened from Done recently
- **THEN** "Remove record" is offered as before
