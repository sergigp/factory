# desktop-task-activity Specification

## Purpose
The activity of a task as the task screen shows it: one timeline the app builds from the task's history entries and its agent sessions, used by the Activity tab, the Overview and the side of the task screen.

## Requirements

### Requirement: Activity from history and sessions
The activity SHALL be built from the task's `history` and `sessions` as the task screen already reads them, newest first, with nothing else asked of the factory. Gate rounds and run failures SHALL NOT be part of it (they stay in Sessions and logs and the Checks document).

#### Scenario: Task just added
- **WHEN** a task whose only history entry is `created` is opened on the Activity document
- **THEN** the activity lists one entry, "Task added to the backlog."

#### Scenario: Newest first
- **WHEN** a task was created, then its planning was started, then its plan approved
- **THEN** the activity lists "You approved the plan.", "You started planning.", "Task added to the backlog.", in that order

### Requirement: One entry per agent session
Each agent session SHALL be one entry, at the session's start, saying the phase, how long it ran and how it ended. A session SHALL stand for the `agent started` entry that started it (the first `agent started` of its phase at or after the session's start, to the second, that no earlier session stands for) and for the `agent stalled` and `reported <outcome>` entries after that `agent started` and before the next one; those SHALL NOT be listed on their own. An `agent started`, `agent stalled` or `reported <outcome>` entry no session stands for SHALL be listed as its history sentence. `needs-human` and every move SHALL stay entries of their own.

#### Scenario: Started and ended
- **WHEN** a building session started at 15:31, the history has `agent started` at 15:31 and `agent stalled` at 15:32, and the session exited with status 1 after 75 seconds
- **THEN** the activity has one entry at 15:31, "Building agent · 1m 15s · exited with status 1", and no entry for `agent started` or `agent stalled`

#### Scenario: Agent reported done
- **WHEN** a planning session ended after 28 minutes, its agent reported done and the task moved to ready-to-build
- **THEN** the activity has "Planning agent · 28m 0s · reported done" and "Moved to Ready to build.", and no "The agent said it is done."

#### Scenario: Agent at work
- **WHEN** the newest session has no end recorded, started 5 minutes ago, and an agent runs the task
- **THEN** its entry reads "Building agent · running for 5 m"

#### Scenario: History without its session
- **WHEN** the history has `agent started` in building and the task has no session
- **THEN** the activity lists "An agent started building."

#### Scenario: Two sessions in the same second
- **WHEN** two building sessions and two `agent started` entries share the same second
- **THEN** each session stands for one of them, in order, and neither is listed on its own

### Requirement: How a session ended
A session's ending SHALL read: "running for <elapsed>" for the newest session with no end while an agent runs the task; the agent's report when it made one ("reported done", "reported a gap in the plan", "stopped for you"); "stopped at the Claude usage limit" when it ended at the usage limit; otherwise how it ended without its leading "the agent " ("exited with status 1", "was killed", "ran out of time and was stopped"), "ended without reporting an outcome" for "the agent ended", or "no end recorded". The duration SHALL be "<m>m <s>s", left out when unknown or while running.

#### Scenario: Ran out of time
- **WHEN** a verification session ended with "the agent ran out of time and was stopped" after 3600 seconds without reporting
- **THEN** its entry reads "Verification agent · 60m 0s · ran out of time and was stopped"

#### Scenario: No end recorded
- **WHEN** an older session has no end recorded and its agent reported nothing
- **THEN** its entry reads "Building agent · no end recorded"

### Requirement: Failed sessions
A session SHALL be failed when it is not the session at work, its agent reported nothing, and it did not stop at the Claude usage limit. A failed entry or group SHALL be shown in the danger colour; every other entry SHALL be neutral.

#### Scenario: Exited without reporting
- **WHEN** a session exited with status 1 and reported nothing
- **THEN** its entry is shown in the danger colour

#### Scenario: Reported done
- **WHEN** a session ended and its agent reported done
- **THEN** its entry is neutral

#### Scenario: Usage limit
- **WHEN** a session ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z" and reported nothing
- **THEN** its entry reads "Building agent · … · stopped at the Claude usage limit" and is neutral

### Requirement: Failed attempts grouped
Two or more failed sessions next to each other in the activity, of the same phase and with the same ending, SHALL be one group reading "<n> failed attempts in <Phase> · <first start> to <last end> · <how they ended>", the times as "HH:MM", the last end being the last session's start plus its duration (its start when unknown). A group SHALL be collapsed when shown and SHALL expand to its sessions' entries. A session of another phase, another ending, or any other entry between them SHALL end the group.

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
Each entry SHALL say who acted: an agent (sessions, groups, and agent events no session stands for), you (`created`, `edited`, `started`, `approved`, `feedback`, `answered`, `decided`, `closed`, `cancelled`) or the factory (every other history event, unknown ones included). Moves by you and by the factory SHALL be shown lighter than agent entries, each with its history sentence and a label naming who acted ("You", "Agent", "Factory"), so the three are told apart at a glance.

#### Scenario: Approved and moved
- **WHEN** the human approved the plan and the factory moved the task to Ready to build earlier
- **THEN** "You approved the plan." is labelled "You" and "Moved to Ready to build." "Factory", both lighter than an agent session's entry

### Requirement: Day headings and times
The activity SHALL be split under a heading per local day: "Today", "Yesterday", "<day> <short month>" earlier this year ("3 Dec"), "<day> <short month> <year>" before ("28 Nov 2025"). Each entry SHALL show its time as "HH:MM" (24-hour), with the full date and time to the second as its title. A group SHALL sit under the day of its newest session.

#### Scenario: Three days
- **WHEN** today is 4 December 2026 and entries are at 4 Dec 09:10, 3 Dec 18:02 and 1 Dec 11:00
- **THEN** they are under "Today", "Yesterday" and "1 Dec", reading "09:10", "18:02" and "11:00"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** it is under "28 Nov 2025"

### Requirement: Notes of an entry
An entry's history note SHALL show no absolute path. A note ending with "; its log is <path>" SHALL be said without that part, and the entry SHALL offer "Open log" on the log named like the path's last part. Any other absolute path in a note SHALL be shown as its last segment. A note longer than 140 characters SHALL be cut to its first 140 characters followed by "…", with "more", which shows it whole and becomes "less".

#### Scenario: Stopped for you with a log path
- **WHEN** the history has `needs-human` with the note "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/t/logs/agents/20261204T153100Z-building.jsonl"
- **THEN** its entry reads "Stopped for you: the agent exited with status 1 without reporting an outcome." with "Open log", which opens the log dialog on `20261204T153100Z-building.jsonl`

#### Scenario: Path inside a note
- **WHEN** a note reads "cannot read /home/me/todo/plan/x.md"
- **THEN** the entry says "cannot read x.md"

#### Scenario: Long feedback
- **WHEN** the history holds feedback of 300 characters
- **THEN** its entry shows the first 140 characters, "…" and "more"; clicking "more" shows the whole feedback and "less"

#### Scenario: Plan gap reason once
- **WHEN** a verification agent reported a plan gap with reason R and the task went back to planning with note R
- **THEN** R is shown once, in "Back to Planning for a gap in the plan: R.", and the session reads "Verification agent · … · reported a gap in the plan"

### Requirement: Open a session's log
Each session entry SHALL offer "Open log", which SHALL open that session's log dialog over the document shown, without changing the document selected.

#### Scenario: Open log
- **WHEN** the user clicks "Open log" on a building session in the Activity document
- **THEN** the "Agent session" dialog shows that session's log, and Activity stays selected

### Requirement: Short form
The short form of an entry SHALL be its time as the task screen says times and, for a session, "<Phase> agent · <how it ended>" without the duration; for a group, "<n> failed attempts in <Phase>"; for any other entry, its sentence with its note cut as above.

#### Scenario: Short session
- **WHEN** a building session exited with status 1 after 75 seconds
- **THEN** its short form reads "Building agent · exited with status 1"
