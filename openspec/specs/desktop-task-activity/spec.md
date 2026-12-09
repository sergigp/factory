# desktop-task-activity Specification

## Purpose
The activity of a task as the task screen shows it: the task's timeline in the board's Activity rows, in the side's Activity section and the Activity document.

## Requirements

### Requirement: Open a session's log
A session's row SHALL be a button that opens that session's log dialog over the document shown, without changing the document selected. Other rows SHALL open nothing and SHALL NOT light up on hover.

#### Scenario: Open log
- **WHEN** the user clicks the row "Agent started Building" in the Activity document
- **THEN** the "Agent session" dialog shows that session's log, and Activity stays selected

### Requirement: Activity in the board's rows
The task's activity SHALL be its timeline (see `task-timeline`) newest first, shown in the board's Activity rows (see `desktop-board-activity`, "Activity column" and "What an activity row says"): one line per entry with its day and time ("9 Dec 10:14") and what happened, phases as badges, without the task's number. The side's Activity section SHALL show the latest 4 rows and the Activity document all of them.

#### Scenario: Task at work
- **WHEN** on 4 December at 11:00 the human started planning, at 11:35 the factory moved the task to ready to build, and at 12:00 the human approved the plan and a building agent started
- **THEN** the Activity document lists "4 Dec 12:00" "Ready to build → Building by you", "4 Dec 12:00" "Agent started Building", "4 Dec 11:35" "Planning → Ready to build waits for you", and "4 Dec 11:00" "Backlog → Planning by you"

### Requirement: What a row leaves out
A row's tooltip SHALL be what it leaves out: a history entry's note, how a session ended, a failed run's message, or "Failed: <check names>" for a failed gate round; none when there is nothing left out.

#### Scenario: Note as tooltip
- **WHEN** the human sent the plan back with a 300-character feedback
- **THEN** its row shows no part of the feedback, and its tooltip is the whole feedback
