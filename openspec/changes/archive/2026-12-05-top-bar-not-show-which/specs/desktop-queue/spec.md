## ADDED Requirements

### Requirement: Queue dialog focus on open
The Queue dialog SHALL open with the keyboard focus on the dialog itself, not on a row or a button, and SHALL show no focus ring around the dialog. Moving the focus with the keyboard (Tab) SHALL still show the focus ring on the control that gets it.

#### Scenario: Opened with the mouse
- **WHEN** the user clicks the top bar's Queue button and the queue has two waiting rows
- **THEN** the Queue dialog has the focus, no row's "Move … up" or "Move … down" button has it, and no focus ring is drawn

#### Scenario: Tab after opening
- **WHEN** the Queue dialog is open and the user presses Tab
- **THEN** the first focusable control of the dialog gets the focus and shows the focus ring
