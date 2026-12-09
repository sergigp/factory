## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Open a session's log
A session's row SHALL be a button that opens that session's log dialog over the document shown, without changing the document selected. Other rows SHALL open nothing and SHALL NOT light up on hover.

#### Scenario: Open log
- **WHEN** the user clicks the row "Agent started Building" in the Activity document
- **THEN** the "Agent session" dialog shows that session's log, and Activity stays selected

## REMOVED Requirements

### Requirement: Activity from history and sessions
**Reason**: The activity is now the task's timeline (see "Activity in the board's rows"), gate rounds and run failures included.
**Migration**: None: presentation only.

### Requirement: One entry per agent session
**Reason**: A session is one row, "Agent started [Phase]", as on the board; the history entries it stood for are rows of their own.
**Migration**: None: presentation only.

### Requirement: How a session ended
**Reason**: How a session ended is its row's tooltip and is said in Sessions and logs.
**Migration**: None: presentation only.

### Requirement: Failed sessions
**Reason**: Rows take the board's tones: failures in red, what waits on you in amber.
**Migration**: None: presentation only.

### Requirement: Failed attempts grouped
**Reason**: Each session is its own one-line row, as on the board.
**Migration**: None: presentation only.

### Requirement: Who acted
**Reason**: Rows say who acted in their words ("by you", "You answered", "Agent started"), as on the board.
**Migration**: None: presentation only.

### Requirement: Day headings and times
**Reason**: Each row says its day and time ("9 Dec 10:14"), as on the board.
**Migration**: None: presentation only.

### Requirement: Notes of an entry
**Reason**: A row never shows a note: it is the row's tooltip, and Sessions and logs says it whole.
**Migration**: None: presentation only.

### Requirement: Short form
**Reason**: The side and the Activity document show the same rows.
**Migration**: None: presentation only.
