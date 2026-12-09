## MODIFIED Requirements

### Requirement: Empty and failed archive
With no archived task and no search, the screen SHALL say "No archived tasks yet. Tasks closed or cancelled more than 7 days ago show here." A failed read SHALL show "Could not read the archive: <message>" and keep the top bar and the aside.

#### Scenario: Empty
- **WHEN** the project has no archived task
- **THEN** the screen says "No archived tasks yet. Tasks closed or cancelled more than 7 days ago show here."

#### Scenario: Failed read
- **WHEN** the factory refuses the archived list with "boom"
- **THEN** the screen says "Could not read the archive: boom" and the aside is still shown
