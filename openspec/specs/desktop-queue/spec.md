# desktop-queue Specification

## Purpose
The desktop app's Queue dialog, opened from the board's Queue section: it shows the scheduler's queue across every project, in the order the scheduler starts tasks, and lets a human reorder it by drag and drop or with Move up / Move down.

## Requirements

### Requirement: Queue dialog
The Queue dialog SHALL be titled "Queue" with the subtitle "Agents take these tasks in this order, across every project". It SHALL list, under "At work", each task the scheduler runs, then, under "Waiting", every task of the scheduler's queue in its order, each row numbered from 1 and showing the task's project and its title (its slug when the board does not know the task). A paused row SHALL add "Paused", and a row with a problem SHALL add "Not started: <problem>". With nothing at work the "At work" list SHALL be left out; with an empty queue the dialog SHALL say "No task waits for an agent." It SHALL show "Loading…" until the scheduler's status is read, and "Could not read the queue: <message>" when it cannot be. It SHALL follow the scheduler as the factory changes.

#### Scenario: Running and queued tasks
- **WHEN** `add-due-dates` of `todo-cli` is at work and `json-output` of `todo-cli`, then `fix-login` of `api` (paused), wait in the queue
- **THEN** the dialog lists "At work: todo-cli · <title of add-due-dates>", then "1 todo-cli · <title of json-output>" and "2 api · fix-login · Paused"

#### Scenario: Empty queue
- **WHEN** no task waits for an agent
- **THEN** the dialog says "No task waits for an agent."

#### Scenario: Scheduler unreadable
- **WHEN** the scheduler's status cannot be read
- **THEN** the dialog says "Could not read the queue: <message>"

### Requirement: Reorder the queue
Each queued row SHALL be draggable onto another queued row: dropping it there SHALL ask the factory to move the task to that row's position. Each row SHALL also offer "Move up" and "Move down" buttons, named "Move <task> up" and "Move <task> down", that move it one place; the first row's "Move up" and the last row's "Move down" SHALL be disabled. Rows at work SHALL NOT be draggable. The dialog SHALL show the order the factory answers; a refused move SHALL be shown in the refusal banner in the factory's words and leave the order as it was.

#### Scenario: Drag a row up
- **WHEN** the queue is `a-first`, `b-second`, `c-third` and the user drags `c-third` onto `a-first`
- **THEN** the app asks the factory to move `c-third` to position 0 and the dialog lists `c-third`, `a-first`, `b-second`

#### Scenario: Move down with the button
- **WHEN** the user clicks "Move a-first down"
- **THEN** the app asks the factory to move `a-first` to position 1

#### Scenario: Move refused
- **WHEN** the user moves a task an agent took meanwhile
- **THEN** the refusal banner shows the factory's message and the order is unchanged

### Requirement: Queue dialog focus on open
The Queue dialog SHALL open with the keyboard focus on the dialog itself, not on a row or a button, and SHALL show no focus ring around the dialog. Moving the focus with the keyboard (Tab) SHALL still show the focus ring on the control that gets it.

#### Scenario: Opened with the mouse
- **WHEN** the user clicks "Whole queue" in the board's Queue section and the queue has two waiting rows
- **THEN** the Queue dialog has the focus, no row's "Move … up" or "Move … down" button has it, and no focus ring is drawn

#### Scenario: Tab after opening
- **WHEN** the Queue dialog is open and the user presses Tab
- **THEN** the first focusable control of the dialog gets the focus and shows the focus ring

### Requirement: Queue dialog opens from the board
The Queue dialog SHALL open from "Whole queue" in the header of the board's Queue section (see `desktop-board-sections`); the top bar SHALL offer no way to open it.

#### Scenario: Whole queue
- **WHEN** the project on screen has a queued task and the user clicks "Whole queue"
- **THEN** the Queue dialog opens, listing the whole queue across every project
