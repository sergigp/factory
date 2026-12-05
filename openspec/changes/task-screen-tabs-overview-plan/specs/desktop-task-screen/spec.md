## ADDED Requirements

### Requirement: Task screen tabs
The middle of the task screen SHALL offer these tabs, in this order: "Overview", "Plan", "Questions", "Activity", "Logs". "Plan" SHALL be shown only when the task has plan files, "Questions" only when it asked any question, "Activity" only when it has an activity entry; "Overview" and "Logs" SHALL always be shown. Only the selected tab's panel SHALL be in the page.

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
The tabs SHALL be a tab list named "Task views": each tab a `tab` with `aria-selected` and controlling its `tabpanel`, which is named by its tab's name without its count ("Questions" for "Questions · 2 open"). Only the selected tab SHALL be in the Tab order. Left and Right arrows SHALL move to and select the previous and next tab, wrapping; Home and End the first and last.

#### Scenario: Arrow keys
- **WHEN** the Overview tab has focus and the user presses Right arrow
- **THEN** the next tab shown has focus and is selected, and its panel is shown

#### Scenario: Wrap and ends
- **WHEN** the last tab has focus and the user presses Right arrow, then End, then Home
- **THEN** focus goes to the first tab, then the last, then the first, each one selected

### Requirement: Plan tab
The "Plan" tab SHALL show the plan viewer at the full width of the middle, in every phase. While the plan waits for approval, the verdict SHALL stay beside it. The file chosen SHALL stay chosen while the task is read again and when its need changes.

#### Scenario: Plan of a task at work
- **WHEN** the user selects "Plan" on a task an agent is building
- **THEN** the plan viewer is shown with its first file selected

#### Scenario: Choice kept when the need changes
- **WHEN** the user shows `tasks.md` in the Plan tab of a task at work and the task stops for questions
- **THEN** the Overview tab is selected, and selecting "Plan" again shows `tasks.md`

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
The side SHALL show an "Activity" section, just below "Usage" (or where it would be), with the latest 3 activity entries in their short form (see `desktop-task-activity`) and "See all activity", which selects the Activity tab. The side SHALL have no "History" section.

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
The Overview tab SHALL show, by the task's need: questions → the questions panel; findings → the findings panel; plan-gap → the plan-gap panel with "Your decision"; blocked → the checks panel with "Your answer"; anything else → the overview of where it stands. Its content SHALL start fresh (its inputs reset) whenever the task's need changes. The plan SHALL be in the Plan tab only.

#### Scenario: Plan ready
- **WHEN** a task in ready-to-build is opened and the user selects "Overview"
- **THEN** the overview says "Waiting on you: approve the plan" and the verdict is beside it

#### Scenario: Findings with the change
- **WHEN** a task in verification waits on findings and has plan files
- **THEN** the Overview shows the findings panel and no plan files, and the "Plan" tab shows them

#### Scenario: Plan gap
- **WHEN** a task whose need is plan-gap is opened
- **THEN** the Overview shows the plan-gap panel with no Checks section, and "Your decision" under it

### Requirement: Overview
For a task with no form in the Overview, it SHALL say where the task stands in one sentence, as the board's status line says it (see `desktop-board`), in a paragraph and not as a heading; then its latest 5 activity entries (see `desktop-task-activity`); then the findings table "Findings of verification · <n>" when the task has findings. It SHALL NOT show the plan or the questions, which have their tabs.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the overview has no "Agent is building" heading; it says "Agent is building · <time>" and lists the latest activity, and the side's box says "Agent is building"

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the Overview's sentence starts with "Closed" and the latest activity starts with "You closed the task."

### Requirement: Answering a blocked task
For a task whose need is blocked (blocked without questions, findings or a plan gap), the Overview SHALL offer "Your answer", under the checks panel, with an optional comment and "Answer and resume <phase>", which sends the comment as the answer. The side SHALL NOT offer it.

#### Scenario: Resume
- **WHEN** the user answers a task blocked in building and the factory accepts
- **THEN** the board is shown with "Answer sent. An agent resumed building."

### Requirement: Task details beside the task
The side SHALL show the task's description, its slug, followed by " · branch <branch>" only when the branch is named differently from the slug, the pull request URL when any, and "Open worktree in VS Code" when the task has a worktree. It SHALL NOT show the task's history: the Activity section and tab stand for it.

#### Scenario: Details
- **WHEN** a task with slug `add-due-dates` on branch `add-due-dates` is opened
- **THEN** the side reads its description and "add-due-dates", with no "· branch add-due-dates" and no "History" section

#### Scenario: Branch named otherwise
- **WHEN** a task with slug `add-due-dates` on branch `feature/due-dates` is opened
- **THEN** the side reads "add-due-dates · branch feature/due-dates"

#### Scenario: Entry from another day
- **WHEN** the latest activity entry is from 3 December at 14:50 and today is 4 December
- **THEN** its time in the side's Activity section reads "3 Dec 14:50"

### Requirement: Times in the Logs tab
The Logs tab and the side's Activity section SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

#### Scenario: Yesterday
- **WHEN** today is 4 December 2026 and an entry is at 3 December 2026, 18:02
- **THEN** its time reads "3 Dec 18:02"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** its time reads "28 Nov 2025 09:15"

### Requirement: Timeline in the Logs tab
The Logs tab SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as "Times in the Logs tab" says it and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in danger tone; a gate as "Checks passed" or "Checks failed: <failed names>". A failure to read it as a danger notice.

#### Scenario: Session that reported nothing
- **WHEN** a building session exited with status 1 after 75 seconds without reporting
- **THEN** its row reads "Building agent: the agent exited with status 1, 1m 15s, reported nothing" with "Open log"

#### Scenario: Task just added
- **WHEN** a task just added is opened on the Logs tab
- **THEN** it lists one row, "Task added to the backlog."

### Requirement: Usage beside the task
The side SHALL show a "Usage" section just above "Activity", with one row per phase that has an agent session, in pipeline order (Planning, Building, Verification, Publishing), then a "Total" row. Each row SHALL show the phase label, the summed run time of its sessions ("<1 min", "23 min", "1 h 05 min"), the summed cost, and the summed output and cache-write tokens. The section SHALL be hidden when the task has no session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** "Usage" lists "Planning" with "12 min" and "$4.23", "Building" with "1 h 05 min" and "$7.40", then "Total" with "1 h 17 min" and "$11.63"

#### Scenario: No session
- **WHEN** a task in the backlog is opened
- **THEN** the side has no "Usage" section

### Requirement: Editing the description of a backlog task
Beside a task in `backlog`, the side SHALL offer "Edit description" under the description. It SHALL replace the description with a text box labelled "Description" holding the current description, a "Save description" button, disabled while the text is blank or unchanged, and a "Discard changes" button that restores the description untouched. Saving SHALL ask the factory to edit the task, stay on the task, show the new description and say "Description saved." in the status line; a refusal SHALL go to the banner and keep the text box with what was typed. No other phase SHALL offer "Edit description".

#### Scenario: Edit and save
- **WHEN** the user opens a backlog task, clicks "Edit description", types a new description and clicks "Save description"
- **THEN** the factory is asked to edit the task with the new description, the side shows the new description, the status line says "Description saved." and the side's latest activity entry reads "You edited the description."

#### Scenario: Nothing to save
- **WHEN** the text box is blank or holds the current description
- **THEN** "Save description" is disabled

#### Scenario: Discard
- **WHEN** the user clicks "Discard changes" after typing
- **THEN** the side shows the description as it was and nothing is sent

#### Scenario: Task past the backlog
- **WHEN** a planning task is opened
- **THEN** "Edit description" is not offered

### Requirement: Plan-gap panel
For a task whose need is plan-gap, the Overview SHALL be headed "Sent back from <Phase>: the plan must change", <Phase> being the phase its `plan_gap` names. Under "To decide" it SHALL show the agent's reason, or "The agent gave no reason." without one, then say "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.", then "Your decision".

#### Scenario: Sent back from building
- **WHEN** a task sent back from building with reason "the plan must say what an overdue todo is" is opened
- **THEN** the Overview is headed "Sent back from Building: the plan must change", shows "the plan must say what an overdue todo is" under "To decide", says the code built so far stays, and offers no "Run the checks now"

### Requirement: Deciding a plan gap
For a task whose need is plan-gap, the Overview SHALL offer "Your decision", under the plan-gap panel, with a required field labelled "Your decision for the planner" and "Send decision, plan again", disabled while the field is empty or blank. Sending SHALL answer the task with the decision as its comment; once accepted, the board SHALL be shown with "Decision sent. An agent resumed planning.". The side SHALL NOT offer it.

#### Scenario: Decision sent
- **WHEN** the user writes "Overdue means past its due date at midnight" and clicks "Send decision, plan again"
- **THEN** the factory is asked to answer the task with that text as its comment, and the board is shown with "Decision sent. An agent resumed planning."

#### Scenario: No decision written
- **WHEN** the field is empty or holds only spaces
- **THEN** "Send decision, plan again" is disabled and nothing is sent

## REMOVED Requirements

### Requirement: Task and Logs tabs
**Reason**: Replaced by "Task screen tabs", "Tab that opens" and "Tab kept while the task updates": the "Task" tab is split into Overview, Plan, Questions and Activity.
**Migration**: What the "Task" tab showed is in the Overview (by need), the Plan tab, the Questions tab and the Activity tab; "Logs" is unchanged.

### Requirement: Agent sessions and log dialog
**Reason**: "Agent sessions" told the same story as the history; each session is now one entry of the activity (see `desktop-task-activity`).
**Migration**: Sessions, their endings and "Open log" are in the Activity tab and the Logs tab; the log dialog is specified in "Agent session log dialog".

### Requirement: Change under every panel
**Reason**: The plan has its own tab at the full width of the middle; it is no longer stacked under the Overview's panel.
**Migration**: The "Plan" tab shows the plan files whenever the task has any, and keeps the file chosen (see "Plan tab").

### Requirement: History notes shown once
**Reason**: The side's history is gone; in the activity a report is part of its session's entry, so the move that repeats its note says it once.
**Migration**: See `desktop-task-activity` "One entry per agent session" and "Notes of an entry".

### Requirement: Long history notes
**Reason**: The side's history is gone.
**Migration**: Cutting a long note behind "more" applies to activity entries (see `desktop-task-activity` "Notes of an entry").

### Requirement: Session log from the history
**Reason**: An agent start is now part of its session's entry, which offers "Open log" itself.
**Migration**: See `desktop-task-activity` "One entry per agent session" and "Open a session's log".

### Requirement: Log of a history entry
**Reason**: The side's history is gone.
**Migration**: A note naming its log is handled in the activity (see `desktop-task-activity` "Notes of an entry").
