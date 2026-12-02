## MODIFIED Requirements

### Requirement: Notification permission and clicks
The desktop app SHALL ask the system for permission once, before its first notification, and show nothing if refused or if permission cannot be determined; a failure to show SHALL be silent. A click on a notification SHALL bring the window forward (unminimise, show, focus) and open that task: select its project, clear any refusal, close any dialog and show the task screen. When the board is loaded and does not list the notification's project, a click SHALL instead leave the screen, any dialog and any refusal as they are and say "<project> is no longer on the board.". Actions other than a click, or notifications about no task, SHALL be ignored.

#### Scenario: Click
- **WHEN** the user clicks a notification about `yarrtube`/`fix-dates` while a dialog is open on `todo-cli`
- **THEN** the window comes forward, the dialog closes and the task screen of `fix-dates` in `yarrtube` is shown

#### Scenario: Click about a project no longer listed
- **WHEN** the user clicks a notification about `gone`/`fix-dates` while the board of `todo-cli` is shown and `gone` is not on the board
- **THEN** the board of `todo-cli` stays on screen and the app says "gone is no longer on the board."
