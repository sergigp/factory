## MODIFIED Requirements

### Requirement: Queue dialog focus on open
The Queue dialog SHALL open with the keyboard focus on the dialog itself, not on a row or a button, and SHALL show no focus ring around the dialog. Moving the focus with the keyboard (Tab) SHALL still show the focus ring on the control that gets it.

#### Scenario: Opened with the mouse
- **WHEN** the user clicks "Whole queue" in the board's Queue section and the queue has two waiting rows
- **THEN** the Queue dialog has the focus, no row's "Move … up" or "Move … down" button has it, and no focus ring is drawn

#### Scenario: Tab after opening
- **WHEN** the Queue dialog is open and the user presses Tab
- **THEN** the first focusable control of the dialog gets the focus and shows the focus ring

## ADDED Requirements

### Requirement: Queue dialog opens from the board
The Queue dialog SHALL open from "Whole queue" in the header of the board's Queue section (see `desktop-board-sections`); the top bar SHALL offer no way to open it.

#### Scenario: Whole queue
- **WHEN** the project on screen has a queued task and the user clicks "Whole queue"
- **THEN** the Queue dialog opens, listing the whole queue across every project
