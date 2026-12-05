## ADDED Requirements

### Requirement: Task screen tabs
The middle of the task screen SHALL offer these tabs, in this order: "Overview", "Plan", "Questions", "Activity", "Logs". "Plan" SHALL be shown only when the task has plan files, "Questions" only when it asked any question, "Activity" only when it has an activity entry; "Overview" and "Logs" SHALL always be shown.

#### Scenario: Backlog task
- **WHEN** a backlog task with no plan files and no questions is opened
- **THEN** the tabs are "Overview", "Activity" and "Logs"

#### Scenario: Plan waiting for approval
- **WHEN** a task in ready-to-build with plan files and one answered question is opened
- **THEN** the tabs are "Overview", "Plan", "Questions · 1", "Activity" and "Logs"

### Requirement: Tab that opens
When the task screen opens, the "Plan" tab SHALL be selected when the task's plan waits for approval and has plan files, and "Overview" otherwise.

#### Scenario: Plan waiting for approval
- **WHEN** a task in ready-to-build is opened
- **THEN** the "Plan" tab is selected, the plan viewer is shown and the verdict is beside it

#### Scenario: Open questions
- **WHEN** a task blocked with open questions is opened
- **THEN** the "Overview" tab is selected with the questions panel

#### Scenario: Agent at work
- **WHEN** a task an agent is building is opened
- **THEN** the "Overview" tab is selected

### Requirement: Tab kept while the task updates
The selected tab SHALL stay selected while the task is read again. It SHALL change by itself only when the task's need changes to one that waits on the human (see `desktop-board`), to the tab that would open then; and to "Overview" when the selected tab is no longer shown.

#### Scenario: Activity kept while an agent works
- **WHEN** the Activity tab is selected and the factory changes the task while its agent keeps working
- **THEN** the Activity tab stays selected

#### Scenario: Plan written while on Logs
- **WHEN** the Logs tab is selected and the planning agent moves the task to ready-to-build
- **THEN** the Plan tab is selected

#### Scenario: Questions asked while on Activity
- **WHEN** the Activity tab is selected and the planning agent stops with open questions
- **THEN** the Overview tab is selected with the questions panel

### Requirement: Tabs for keyboard and screen readers
The tabs SHALL be a tab list named "Task views": each tab a `tab` with `aria-selected` and controlling its `tabpanel`, which is named by its tab. Only the selected tab SHALL be in the Tab order. Left and Right arrows SHALL move to and select the previous and next tab, wrapping; Home and End the first and last.

#### Scenario: Arrow keys
- **WHEN** the Overview tab has focus and the user presses Right arrow
- **THEN** the next tab shown has focus and is selected, and its panel is shown

#### Scenario: Wrap and ends
- **WHEN** the last tab has focus and the user presses Right arrow, then End, then Home
- **THEN** focus goes to the first tab, then the last, then the first, each one selected

### Requirement: Plan tab
The "Plan" tab SHALL show the plan viewer at the full width of the middle. While the plan waits for approval, the verdict SHALL stay beside it.

#### Scenario: Plan of a task at work
- **WHEN** the user selects "Plan" on a task an agent is building
- **THEN** the plan viewer is shown with its first file selected

### Requirement: Questions tab
The "Questions" tab SHALL list every question the task asked, open and answered, in the order asked, each with its id, its text, and the chosen option's text or the answer as written, or "Not answered yet" when open. Its label SHALL read "Questions · <n>" with the count of questions, or "Questions · <k> open" when <k> of them are open. When a question was answered SHALL NOT be shown: the app does not receive it.

#### Scenario: Some open
- **WHEN** a task asked 4 questions and 3 are open
- **THEN** the tab reads "Questions · 3 open" and lists Q1 with its answer and Q2 to Q4 as "Not answered yet"

#### Scenario: All answered
- **WHEN** a task asked one question, answered with option `a` "ISO dates only (2026-12-24)."
- **THEN** the tab reads "Questions · 1" and lists Q1 with "ISO dates only (2026-12-24)."

### Requirement: Activity tab
The "Activity" tab SHALL list the task's whole activity (see `desktop-task-activity`) under its day headings, groups collapsed.

#### Scenario: Failed attempts
- **WHEN** the user selects "Activity" on a task whose last three building sessions exited with status 1
- **THEN** it shows the group "3 failed attempts in Building · …" collapsed, in the danger colour

### Requirement: Activity beside the task
The side SHALL show an "Activity" section, below the task's details, with the latest 3 activity entries in their short form (see `desktop-task-activity`) and "See all activity", which selects the Activity tab.

#### Scenario: See all activity
- **WHEN** the user clicks "See all activity" beside a task
- **THEN** the Activity tab is selected

#### Scenario: Latest three
- **WHEN** a task has 5 activity entries
- **THEN** the side's Activity section lists the 3 newest

### Requirement: Agent session log dialog
The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the session as a transcript (see `agent-transcript`), "The session wrote nothing." when its log is empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

## MODIFIED Requirements

### Requirement: Main panel by need
The Overview tab SHALL show, by the task's need: questions → the questions panel; findings → the findings panel; blocked → the checks panel with the answer to the blocked task; anything else → the overview of where it stands. Its content SHALL start fresh (its inputs reset) whenever the task's need changes.

#### Scenario: Plan ready
- **WHEN** a task in ready-to-build is opened and the user selects "Overview"
- **THEN** the overview reads "Waiting on you: approve the plan" and the verdict is beside it

#### Scenario: Blocked
- **WHEN** a task blocked in building without questions or findings is opened
- **THEN** the Overview shows the checks panel and "Your answer"

### Requirement: Overview
For a task with no form in the Overview, it SHALL show the task's status line as heading (see `desktop-board`), "This page updates when the agent is done." while an agent runs, its latest 5 activity entries (see `desktop-task-activity`), and the findings table "Findings of verification · <n>" when the task has findings. It SHALL NOT show the plan or the questions, which have their tabs.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the heading reads "Agent is building" with "This page updates when the agent is done." and the latest activity under it

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the Overview's heading reads "Closed" and the latest activity starts with "You closed the task."

### Requirement: Answering a blocked task
For a task blocked without questions or findings, the Overview SHALL offer "Your answer", under the checks panel, with an optional comment and "Answer and resume <phase>", which sends the comment as the answer. The side SHALL NOT offer it.

#### Scenario: Resume
- **WHEN** the user answers a task blocked in building and the factory accepts
- **THEN** the board is shown with "Answer sent. An agent resumed building."

### Requirement: Task details beside the task
The side SHALL show the task's description, "<slug> · branch <branch>", the pull request URL when any, and "Open worktree in VS Code" when the task has a worktree. It SHALL NOT show the task's history: the Activity section and tab stand for it.

#### Scenario: Details
- **WHEN** a task with slug `add-due-dates` on branch `add-due-dates` is opened
- **THEN** the side reads its description and "add-due-dates · branch add-due-dates", and has no "History" section

### Requirement: Times in the Logs tab
The Logs tab SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

#### Scenario: Yesterday
- **WHEN** today is 4 December 2026 and an entry is at 3 December 2026, 18:02
- **THEN** its time reads "3 Dec 18:02"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** its time reads "28 Nov 2025 09:15"

## REMOVED Requirements

### Requirement: Task and Logs tabs
**Reason**: Replaced by "Task screen tabs", "Tab that opens" and "Tab kept while the task updates": the "Task" tab is split into Overview, Plan, Questions and Activity.
**Migration**: What the "Task" tab showed is in the Overview (by need), the Plan tab, the Questions tab and the Activity tab; "Logs" is unchanged.

### Requirement: Agent sessions and log dialog
**Reason**: "Agent sessions" told the same story as the history; each session is now one entry of the activity (see `desktop-task-activity`).
**Migration**: Sessions and their "Open log" are in the Activity tab and the Logs tab; the log dialog is specified in "Agent session log dialog".
