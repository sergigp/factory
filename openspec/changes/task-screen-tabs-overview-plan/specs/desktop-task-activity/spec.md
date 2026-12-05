## Purpose

The activity of a task as the task screen shows it: one timeline the app builds from the task's history entries and its agent sessions, used by the Activity tab, the Overview and the side of the task screen.

## ADDED Requirements

### Requirement: Activity from history and sessions
The activity SHALL be built from the task's `history` and `sessions` as the task screen already reads them, newest first, with nothing else asked of the factory. Gate rounds and run failures SHALL NOT be part of it (they stay in the Logs tab).

#### Scenario: Task just added
- **WHEN** a task whose only history entry is `created` is opened on the Activity tab
- **THEN** the activity lists one entry, "Task added to the backlog."

#### Scenario: Newest first
- **WHEN** a task was created, then its planning was started, then its plan approved
- **THEN** the activity lists "You approved the plan.", "You started planning.", "Task added to the backlog.", in that order

### Requirement: One entry per agent session
Each agent session SHALL be one entry, at the session's start, saying the phase, how long it ran and how it ended. The history entries an agent session stands for, `agent started`, `agent stalled`, `reported done`, `reported plan-gap` and `reported needs-human` of the session's phase, at or after its start and before the next session started, SHALL NOT be listed on their own. Such an entry with no session to stand for it SHALL be listed as its history sentence.

#### Scenario: Started and ended
- **WHEN** a building session started at 15:31, the history has `agent started` at 15:31 and `agent stalled` at 15:32, and the session exited with status 1 after 75 seconds
- **THEN** the activity has one entry at 15:31, "Building agent · 1m 15s · exited with status 1", and no entry for `agent started` or `agent stalled`

#### Scenario: Agent reported done
- **WHEN** a planning session ended after 28 minutes and its agent reported done
- **THEN** its entry reads "Planning agent · 28m 0s · reported done"

#### Scenario: Agent at work
- **WHEN** the newest session has no end recorded, started 5 minutes ago, and an agent runs the task
- **THEN** its entry reads "Building agent · running for 5 min"

#### Scenario: No end recorded
- **WHEN** an older session has no end recorded and its agent reported nothing
- **THEN** its entry reads "Building agent · no end recorded"

#### Scenario: History without its session
- **WHEN** the history has `agent started` in building and the task has no session
- **THEN** the activity lists "An agent started building."

### Requirement: How a session ended
A session's ending SHALL read: "running for <elapsed>" for the session at work; the agent's report when it made one ("reported done", "reported a gap in the plan", "stopped for you"); otherwise how it ended without its leading "the agent " ("exited with status 1", "was killed", "ran out of time and was stopped"), "ended without reporting" for "the agent ended", or "no end recorded". The duration SHALL be "<m>m <s>s", left out when unknown.

#### Scenario: Ran out of time
- **WHEN** a verification session ended with "the agent ran out of time and was stopped" after 3600 seconds without reporting
- **THEN** its entry reads "Verification agent · 60m 0s · ran out of time and was stopped"

### Requirement: Failed sessions
A session SHALL be failed when it is over (an end recorded, or none recorded and it is not the session at work) and its agent reported nothing. A failed entry or group SHALL be shown in the danger colour; every other entry SHALL be neutral.

#### Scenario: Exited without reporting
- **WHEN** a session exited with status 1 and reported nothing
- **THEN** its entry is shown in the danger colour

#### Scenario: Reported done
- **WHEN** a session ended and its agent reported done
- **THEN** its entry is neutral

### Requirement: Failed attempts grouped
Two or more failed sessions next to each other in the activity, of the same phase and ended the same way, SHALL be one group reading "<n> failed attempts in <Phase> · <first start> to <last end> · <how they ended>", the last end being the last session's start plus its duration (its start when unknown). A group SHALL be collapsed when shown and SHALL expand to its sessions' entries. A session of another phase, another ending, or any other entry between them SHALL end the group.

#### Scenario: Three failures in a row
- **WHEN** three building sessions started at 15:31, 15:40 and 15:49 each exited with status 1, the last after 60 seconds, with nothing else between them
- **THEN** the activity shows one collapsed entry "3 failed attempts in Building · 15:31 to 15:50 · exited with status 1"
- **AND** expanding it shows the three session entries

#### Scenario: A different ending
- **WHEN** two building sessions exited with status 1 and a third, between them in time, ran out of time and was stopped
- **THEN** no group is made: the three sessions are three entries

#### Scenario: A different phase
- **WHEN** a planning session and then a building session both exited with status 1
- **THEN** no group is made

#### Scenario: A human move between them
- **WHEN** two building sessions exited with status 1 and the human answered between them
- **THEN** no group is made

### Requirement: Who acted
Each entry SHALL say who acted: an agent (sessions and groups), you (`created`, `edited`, `started`, `approved`, `feedback`, `answered`, `decided`, `closed`, `cancelled`) or the factory (every other history event, unknown ones included). Moves by you and by the factory SHALL be shown lighter than agent entries, each with its history sentence and a label naming who acted, so the three are told apart at a glance.

#### Scenario: Approved and moved
- **WHEN** the human approved the plan and the factory moved the task to Ready to build earlier
- **THEN** "You approved the plan." is labelled as yours and "Moved to Ready to build." as the factory's, both lighter than an agent session's entry

### Requirement: Day headings and times
The activity SHALL be split under a heading per local day: "Today", "Yesterday", "<day> <short month>" earlier this year ("3 Dec"), "<day> <short month> <year>" before ("28 Nov 2025"). Each entry SHALL show its time as "HH:MM" (24-hour), with the full date and time to the second as its title.

#### Scenario: Three days
- **WHEN** today is 4 December 2026 and entries are at 4 Dec 09:10, 3 Dec 18:02 and 1 Dec 11:00
- **THEN** they are under "Today", "Yesterday" and "1 Dec", reading "09:10", "18:02" and "11:00"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** it is under "28 Nov 2025"

### Requirement: No absolute paths
No entry's text SHALL show an absolute path: each one in a history note SHALL be shown as its last segment.

#### Scenario: Stopped for you with a log path
- **WHEN** the history has `needs-human` with the note "round cap reached in building; the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/p/tasks/t/logs/20261204T153100Z-building.jsonl"
- **THEN** its entry reads "Stopped for you: round cap reached in building; the agent exited with status 1 without reporting an outcome; its log is 20261204T153100Z-building.jsonl."

### Requirement: Open a session's log
Each session entry SHALL offer "Open log", which SHALL select the Logs tab and open that session's log dialog over it.

#### Scenario: Open log
- **WHEN** the user clicks "Open log" on a building session in the Activity tab
- **THEN** the Logs tab is selected and the "Agent session" dialog shows that session's log

### Requirement: Short form
The short form of an entry SHALL be its time as the Logs tab says times and, for a session, "<Phase> agent · <how it ended>" without the duration; for a group, "<n> failed attempts in <Phase>"; for a move, its sentence.

#### Scenario: Short session
- **WHEN** a building session exited with status 1 after 75 seconds
- **THEN** its short form reads "Building agent · exited with status 1"
