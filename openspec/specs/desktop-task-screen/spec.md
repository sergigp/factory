# desktop-task-screen Specification

## Purpose
The task screen of the factory's front end (desktop window and web board alike): one task with the human's move in the middle, its details and history beside it, and the plan viewer, questions, findings and checks panels, the agent session log dialog and the cancel dialog. Which moves the factory accepts is in `task-lifecycle`, `questions`, `findings` and `phase-gates`; this spec covers how the screen presents and invokes them. The waiting/need classification is the one in `desktop-board`.

## Requirements

### Requirement: Task screen frame
The task screen SHALL show a "Board" button back to the board, the project name, and the task's title, or its description while it has none, without a trailing ",", ":" or ";" (the full description as its tooltip either way). The top bar SHALL NOT say where the task stands: the phase beside the task and the side's box say it. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on a task titled "Due dates for todos" and described "Add due dates to todos and a filter for overdue ones"
- **THEN** the header reads "Due dates for todos" with "Add due dates to todos and a filter for overdue ones" as its tooltip
- **AND** the side still reads the full description

#### Scenario: Status said once
- **WHEN** a task queued "2 of 2" for an agent, or one an agent is building, is opened
- **THEN** the top bar shows neither "Waiting for an agent: 2 of 2 in the queue", "Agent is building" nor "Waiting on you"

### Requirement: Walking through what waits
The screen SHALL show "<i> of <n> waiting on you" when the task waits on the human, counting the project's waiting tasks in board order. A "Next waiting" button SHALL open the next waiting task after this one, wrapping to the first; from a task that does not wait it SHALL open the first waiting task. "Next waiting" SHALL be shown only when another task than this one waits on the human.

#### Scenario: Wrap around
- **WHEN** the user presses "Next waiting" from "4 of 4 waiting on you"
- **THEN** the first waiting task opens with "1 of 4 waiting on you"

#### Scenario: Only this task waits
- **WHEN** the task on screen is the only one of the project that waits on the human
- **THEN** no "Next waiting" button is shown

#### Scenario: Nothing waits
- **WHEN** no task of the project waits on the human
- **THEN** no "Next waiting" button is shown

### Requirement: Main panel by need
The middle of the screen SHALL show, by the task's need: questions → the questions panel; findings → the findings panel; plan-gap → the plan-gap panel; blocked → the checks panel; plan → the plan viewer; anything else → an overview. Below every panel but the plan viewer, the screen SHALL show the task's change (see "Change under every panel"). The panel SHALL start fresh (its inputs reset) whenever the task's need changes.

#### Scenario: Plan ready
- **WHEN** a task in ready-to-build is opened
- **THEN** the plan viewer is shown in the middle and the verdict beside it

#### Scenario: Findings with the change
- **WHEN** a task in verification waits on findings and has plan files
- **THEN** the findings panel is shown, and the "Change" section with the plan viewer below it

#### Scenario: Plan gap
- **WHEN** a task whose need is plan-gap is opened
- **THEN** the plan-gap panel is shown in the middle, with no Checks section, and the decision for the planner beside it

### Requirement: Overview
The overview SHALL show the agent sessions, the answered questions ("Questions · <n>", each with the chosen option's text or the answer as written) and the findings table "Findings of verification · <n>"; the change follows it as below every panel. It SHALL NOT repeat the task's status line as a heading.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the overview has no "Agent is building" heading, and the side's box says it

### Requirement: After a move, back to the board
After a successful verdict, answer or decisions sent from the task screen, the app SHALL go back to the board and show a passing notice. A refused move SHALL stay on the task with the input kept and the refusal in the banner.

#### Scenario: Refused approval
- **WHEN** approving the plan is refused
- **THEN** the task screen stays and the refusal banner shows the factory's words

### Requirement: Plan viewer
The plan viewer SHALL show one tab per plan file, labelled by its path with the plan folder prefix removed, in this order: `proposal.md`, `design.md`, `tasks.md`, then every other file by path; the first in that order selected. A `tasks.md` with checkbox lines SHALL be labelled "tasks.md · <done>/<total>". It SHALL show the selected file's full path and its content rendered as GitHub-flavoured markdown, with mermaid diagrams drawn (see "Diagrams in a plan"). The file chosen SHALL stay chosen while the task is read again, as long as it still exists. "Open in VS Code" SHALL open the shown file on the server's machine (path under the task's worktree unless the factory gave an absolute path; see `desktop-shell`), saying a failure as a passing notice. With no plan files it SHALL say "This task has no plan files yet.".

#### Scenario: Switch file
- **WHEN** the user clicks the tab of another plan file
- **THEN** that file is rendered as markdown

#### Scenario: Files in reading order
- **WHEN** the factory lists a plan's files as `design.md`, `proposal.md`, `specs/b/spec.md`, `specs/a/spec.md`, `tasks.md`
- **THEN** the tabs read `proposal.md`, `design.md`, `tasks.md`, `specs/a/spec.md`, `specs/b/spec.md`, with `proposal.md` selected

#### Scenario: Plan without a proposal
- **WHEN** a plan has only `tasks.md` and `notes.md`
- **THEN** the tabs read `tasks.md`, `notes.md`, with `tasks.md` selected

#### Scenario: Task list progress in its tab
- **WHEN** the plan's `tasks.md` holds 8 checkbox lines, 3 of them ticked
- **THEN** its tab reads "tasks.md · 3/8"

#### Scenario: Choice kept on a new read
- **WHEN** the user shows `tasks.md` and the task is read again
- **THEN** `tasks.md` is still the file shown

### Requirement: Verdict on a plan
For a task whose plan waits for approval, the side SHALL offer "Your verdict": "Approve plan, start building" and a feedback box "Or send it back" with "Send feedback, plan again", disabled while the feedback is blank. Both SHALL be disabled while a move is in flight. Notices: "Plan approved. An agent started building." and "Feedback sent. The task is back in Planning.".

#### Scenario: Feedback required
- **WHEN** the feedback box is blank
- **THEN** "Send feedback, plan again" is disabled

#### Scenario: Approve
- **WHEN** the user clicks "Approve plan, start building" and the factory accepts
- **THEN** the board is shown with the notice "Plan approved. An agent started building."

#### Scenario: Send back
- **WHEN** the user sends feedback and the factory accepts
- **THEN** the board is shown with the notice "Feedback sent. The task is back in Planning."

### Requirement: Questions panel
The questions panel SHALL be headed "The agent has <n> question(s)" and show each open question with its id, text and context, its options as choices labelled "<key>) <text>" with the recommended one marked "· recommended" and preselected, and an "Own answer" choice whose text field selects it on focus. An open-ended question SHALL show a text box prefilled with the recommendation. An optional comment SHALL be offered. Answered questions SHALL be listed under "Answered earlier · <n>".

#### Scenario: Recommendations preselected
- **WHEN** the questions panel opens
- **THEN** each question's recommendation is selected or written in

#### Scenario: Earlier answers
- **WHEN** a question was answered before with option key `b`
- **THEN** it is listed under "Answered earlier" with option `b`'s text

### Requirement: Sending answers
"Send answers, resume <phase>" SHALL send an answer for every open question (the chosen option's key or the words written) and the comment. It SHALL be disabled while sending or while any chosen own answer is blank. On success the notice SHALL be "Answers sent. An agent resumed <phase>.".

#### Scenario: Accept recommendations
- **WHEN** the user sends without changing anything
- **THEN** each question is answered with its recommendation

#### Scenario: Empty own answer
- **WHEN** "Own answer" is chosen and left blank for Q2
- **THEN** sending is disabled and the panel says "Write your own answer for Q2, or pick an option."

### Requirement: Findings panel
The findings panel SHALL be headed "<n> finding(s) need(s) your decision" and show each finding awaiting decision with id, summary, severity, category, location and "At stake: <risk>" when given, offering "Fix it", "Leave it" and "The code is right, change the plan", the recommendation marked "· recommended" and preselected ("Fix it" without one). An optional comment SHALL be offered. Other findings SHALL be listed in a table "Already settled · <n>".

#### Scenario: Settled table
- **WHEN** a task has fixed and left findings
- **THEN** they are listed with columns Id, Severity, Category, Where, Finding, Status and statuses such as "Fixed" and "Left"

### Requirement: Sending decisions
The send button SHALL read "Send decisions, plan again" when any decision is a plan change and "Send decisions, resume verification" otherwise, and SHALL send every decision with the comment.

#### Scenario: Plan change chosen
- **WHEN** one finding is set to "The code is right, change the plan" and the decisions are accepted
- **THEN** the board is shown with "Decisions sent. The task is back in Planning."

#### Scenario: Resume verification
- **WHEN** all findings are fix or leave and the decisions are accepted
- **THEN** the board is shown with "Decisions sent. An agent resumed verification."

### Requirement: Checks panel
For a task whose need is blocked (blocked without questions, findings or a plan gap), the middle SHALL be headed "<Phase> stopped: <reason>", add "The last attempt failed: <checks>." when known, and offer a Checks section that never runs by itself. "Run the checks now" SHALL ask the factory for the phase's gate checks, reading "Running the checks in the worktree…" while disabled; a failure SHALL be shown as a danger notice in the section.

#### Scenario: Run the checks
- **WHEN** the user clicks "Run the checks now"
- **THEN** each check is listed as Pass or Fail, the output of each failed check is shown, and the button becomes "Run checks again"

### Requirement: Answering a blocked task
For a task whose need is blocked (blocked without questions, findings or a plan gap), the side SHALL offer "Your answer" with an optional comment and "Answer and resume <phase>", which sends the comment as the answer.

#### Scenario: Resume
- **WHEN** the user answers a task blocked in building and the factory accepts
- **THEN** the board is shown with "Answer sent. An agent resumed building."

### Requirement: Agent sessions and log dialog
Where shown, "Agent sessions" SHALL list the task's sessions from its timeline latest first with their time as the Logs tab says times, each with "Open log", and be hidden when there are none. A row SHALL read "<Phase> · running" for the newest session with no end while an agent works on the task, "<Phase> · <outcome>" as the Logs tab says outcomes when its agent reported one, "<Phase> · stopped at the Claude usage limit" when it reported nothing and ended at the usage limit, and otherwise "<Phase> · Failed: <reason>" in the danger colour, the reason being how it ended without "the agent " ("exited with status 1", "was killed", "ran out of time and was stopped"), "ended without reporting an outcome" for an agent that ended by itself, or "no end recorded". The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the session as a transcript (see `agent-transcript`), "The session wrote nothing." when its log is empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

#### Scenario: Second session in the same second
- **WHEN** a task's sessions log to `20260101T000000Z-building.jsonl` and `20260101T000000Z-building-2.jsonl`
- **THEN** both sessions show the phase "Building", the `-2` one listed first

#### Scenario: Outcome shown
- **WHEN** a planning session's agent reported `done`
- **THEN** its row reads "Planning · reported done", not in the danger colour

#### Scenario: Failed session
- **WHEN** a building session ended "the agent exited with status 1" and its agent reported nothing
- **THEN** its row reads "Building · Failed: exited with status 1" in the danger colour

#### Scenario: Session at the usage limit
- **WHEN** a building session ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z" and its agent reported nothing
- **THEN** its row reads "Building · stopped at the Claude usage limit", not in the danger colour

### Requirement: Task details beside the task
The side SHALL show the task's description, its slug, followed by " · branch <branch>" only when the branch is named differently from the slug, the pull request URL when any, "Open worktree in VS Code" when the task has a worktree, and its history latest first, each entry with its time ("11:42" today, "3 Dec 11:42" on another day this year, "28 Nov 2025 09:15" before), shown whole, and a sentence for its event.

#### Scenario: Details
- **WHEN** a task with slug `add-due-dates` on branch `add-due-dates` is opened
- **THEN** the side reads its description and "add-due-dates", with no "· branch add-due-dates"

#### Scenario: Branch named otherwise
- **WHEN** a task with slug `add-due-dates` on branch `feature/due-dates` is opened
- **THEN** the side reads "add-due-dates · branch feature/due-dates"

#### Scenario: Entry from another day
- **WHEN** a history entry is from 3 December at 14:50 and today is 4 December
- **THEN** its time reads "3 Dec 14:50"

### Requirement: History sentences
The app SHALL say each history event as a sentence, appending ": <note>" where shown as [note], and SHALL show an unknown event as "<event>[: note].".

#### Scenario: Human events
- **WHEN** the events are created, edited, started, approved, feedback, answered, decided, closed, cancelled
- **THEN** they read "Task added to the backlog.", "You edited the description.", "You started planning.", "You approved the plan[note].", "You sent the plan back[note].", "You answered[note].", "You decided[note].", "You closed the task.", "You cancelled the task."

#### Scenario: Agent and factory events
- **WHEN** the events are agent started, agent stalled, reported done, reported plan-gap, needs-human, gate failed, done, plan-gap
- **THEN** they read "An agent started <phase>.", "The agent ended with nothing to act on[note].", "The agent said it is done[note].", "The agent found a gap in the plan[note].", "Stopped for you[note].", "Checks failed[note].", "Moved to <Phase>[note].", "Back to <Phase> for a gap in the plan[note]."

### Requirement: Moves beside the task
The side SHALL say, under the phase, what the task waits for in a box, amber only when the next move is the human's:
- in the backlog, "Your move" with "Start planning" (staying on the task), disabled with the project's missing items listed under it while the project is not ready;
- with no agent running and a ready project, "No agent is running", the task's `problem` when it has one, and "Start agent", which asks the factory to run the task now;
- with no agent running in a project that is not ready, "The project is not ready", the project's missing items, and no "Start agent";
- when published, "Your move", "Open pull request" and "Close if merged", as on the board (see `desktop-board`);
- queued, "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.", neutral;
- paused, "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.", neutral;
- limited, "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it), neutral;
- with an agent at work, "Agent is planning|building|verifying|opening the pull request" (by phase) and "This page updates when the agent is done.", in the agent's blue.

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the side shows "No agent is running", that problem, and "Start agent", in the amber box

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the side shows "The project is not ready" and the 4 missing playbooks, and no "Start agent" button

#### Scenario: Start planning while not ready
- **WHEN** a backlog task is opened in a project that is not ready
- **THEN** "Start planning" is disabled and the missing items are listed under it

#### Scenario: Queued
- **WHEN** a building task second of two in the scheduler's queue is opened
- **THEN** the side's box reads "Waiting for an agent" and "2 of 2 in the queue. An agent starts on it when one is free." in the neutral style, not amber

#### Scenario: Agent at work
- **WHEN** a task an agent is building is opened
- **THEN** the side's box reads "Agent is building" and "This page updates when the agent is done." in the agent's blue style

### Requirement: Cancel and remove
The side SHALL offer "Cancel task" for any task not closed or cancelled, and "Remove record" only for tasks in backlog, closed or cancelled. Removing SHALL need no confirmation, go back to the board on success and stay on the task with the refusal otherwise.

#### Scenario: Task in progress
- **WHEN** a building task is opened
- **THEN** "Cancel task" is offered and "Remove record" is not

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** only "Remove record" is offered

### Requirement: Cancel dialog
"Cancel task" SHALL open a confirmation dialog "Cancel this task?" (subtitle "<title, or description while it has none> · in <Phase>") saying what happens to the agent at work, the worktree, branch and pull request, offering "Open worktree" when there is one, "Keep the task" and "Cancel task". While an agent is at work on the task, the dialog SHALL first say "The agent at work on it is stopped.". On success it SHALL close, go to the board and say "Cancelled. The branch <branch> is kept." when the task had a branch, or just "Cancelled." when it had none. A refusal other than `work-would-be-lost` SHALL close the dialog and show in the banner over the task screen.

#### Scenario: What it says
- **WHEN** the task has a worktree, branch `b` and no pull request, and no agent is at work on it
- **THEN** the dialog lists "Its worktree is removed.", "Its branch b is kept, so committed work can be recovered." and "It has no pull request to close."

#### Scenario: Agent at work
- **WHEN** an agent is at work on the task, which has a worktree, branch `b` and no pull request
- **THEN** the dialog lists "The agent at work on it is stopped.", "Its worktree is removed.", "Its branch b is kept, so committed work can be recovered." and "It has no pull request to close."

#### Scenario: Cancelled with a branch
- **WHEN** a task with branch `b` is cancelled
- **THEN** the app goes to the board and says "Cancelled. The branch b is kept."

#### Scenario: Cancelled from the backlog
- **WHEN** a backlog task, which has no branch, is cancelled
- **THEN** the app goes to the board and says "Cancelled." without naming a branch

#### Scenario: Other refusal
- **WHEN** cancelling is refused for another reason
- **THEN** the dialog closes and the refusal banner shows it over the task screen

#### Scenario: Titled task
- **WHEN** the task titled "Due dates for todos" is in Building
- **THEN** the dialog's subtitle reads "Due dates for todos · in Building"

### Requirement: Discarding uncommitted work
When cancelling is refused with `work-would-be-lost`, the cancel dialog SHALL stay open saying "The worktree has uncommitted work. Cancelling deletes it." with a "Discard the uncommitted work" checkbox, and "Cancel task" SHALL stay disabled until it is ticked, then cancel with force.

#### Scenario: Uncommitted work
- **WHEN** cancelling is refused because work would be lost and the user ticks the box and cancels again
- **THEN** the task is cancelled with its uncommitted work discarded

### Requirement: Task and Logs tabs
The middle of the task screen SHALL offer two tabs, "Task" and "Logs", on every task. "Task" SHALL show the panel chosen by the task's need (see "Main panel by need") and be selected when the screen opens; "Logs" SHALL show the task's logs. The tab chosen SHALL stay while the task is read again.

#### Scenario: Logs of a task with no agent run
- **WHEN** the user opens a task in planning that no agent has run and clicks "Logs"
- **THEN** the Logs tab is shown instead of the task's panel, and "Task" brings the panel back

#### Scenario: Task read again
- **WHEN** the Logs tab is shown and the factory changes the task
- **THEN** the Logs tab stays shown with the task's logs read again

### Requirement: What the factory does with the task now
The Logs tab SHALL start with a line saying where the task stands with the scheduler, from its status (see `scheduler`): "An agent has been at work for <elapsed>." while a run holds it and the task's `agent_started_at` is known, "An agent is at work." while a run holds it otherwise; "Waiting for an agent: <i> of <n> in the queue." when queued; "Waiting: the scheduler is paused." when its queue entry is paused; "Waiting: the Claude usage limit resets at <time>." when it is queued, not paused, and the scheduler's `usage_limit_resets_at` is set (the time as the app's clock times say it); "No agent started: <problem>" in danger tone when it has a problem. A task in none of these SHALL get no line.

#### Scenario: Preflight refused
- **WHEN** a task in planning is queued with problem "cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** the Logs tab starts with "No agent started: cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"

#### Scenario: Status cannot be read
- **WHEN** the scheduler's status cannot be read
- **THEN** the Logs tab shows no such line and still lists the timeline

#### Scenario: Agent at work for a while
- **WHEN** a run holds a task whose `agent_started_at` is 23 minutes ago
- **THEN** the Logs tab starts with "An agent has been at work for 23 min."

#### Scenario: Waiting for the usage limit
- **WHEN** a task is queued, not paused, with no problem, and the scheduler's `usage_limit_resets_at` is today at 19:30 local time
- **THEN** the Logs tab starts with "Waiting: the Claude usage limit resets at 19:30."

### Requirement: Timeline in the Logs tab
The Logs tab SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as the agent sessions show it and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in danger tone; a gate as "Checks passed" or "Checks failed: <failed names>". A failure to read it as a danger notice.

#### Scenario: Session that reported nothing
- **WHEN** a building session exited with status 1 after 75 seconds without reporting
- **THEN** its row reads "Building agent: the agent exited with status 1, 1m 15s, reported nothing" with "Open log"

#### Scenario: Task just added
- **WHEN** a task just added is opened on the Logs tab
- **THEN** it lists one row, "Task added to the backlog."

### Requirement: Gate rounds in the Logs tab
A gate row SHALL open to list its checks as Pass or Fail and the detail of each failed one, as the checks panel shows checks run by hand. It SHALL be closed when shown.

#### Scenario: Open a failed round
- **WHEN** the user opens a "Checks failed: lint" row
- **THEN** build, test and lint are listed with lint as Fail, and lint's detail is shown

### Requirement: Session state in sentences
A session with no end recorded SHALL read "running for <elapsed>" when it is the newest session and an agent runs the task, and "no end recorded" otherwise. Its outcome SHALL read "reported done", "reported a gap in the plan", "stopped for you" or "reported nothing", and its duration as "<m>m <s>s" or nothing when unknown.

#### Scenario: Session at work
- **WHEN** the newest session started 5 minutes ago, has no end recorded and an agent runs the task
- **THEN** its row reads "<Phase> agent: running for 5 min"

#### Scenario: Server restarted during a session
- **WHEN** an older session has no end recorded
- **THEN** its row reads "<Phase> agent: no end recorded, reported nothing"

### Requirement: Times in the Logs tab
The Logs tab and the agent sessions list SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

#### Scenario: Yesterday
- **WHEN** today is 4 December 2026 and an entry is at 3 December 2026, 18:02
- **THEN** its time reads "3 Dec 18:02"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** its time reads "28 Nov 2025 09:15"

### Requirement: GitHub-flavoured markdown in a plan
The plan viewer SHALL render GitHub-flavoured markdown: tables as tables (a table wider than the column scrolls on its own), task list items with a checkbox that cannot be changed, strikethrough, and bare URLs as links.

#### Scenario: Table
- **WHEN** a plan file has a GFM table with a header row and two rows
- **THEN** the plan viewer shows a table with those column headers and two rows of cells

#### Scenario: Task list
- **WHEN** a plan file has `- [x] done` and `- [ ] to do`
- **THEN** each item shows a disabled checkbox, the first checked and the second not

### Requirement: Diagrams in a plan
A fenced code block whose language is `mermaid` SHALL be shown as the diagram it describes, labelled by its title when the block gives one ("Diagram" otherwise) and scaled down to fit the column. Until it is drawn, its source SHALL be shown as a code block. Code blocks in any other language SHALL stay code blocks.

#### Scenario: Diagram drawn
- **WHEN** a plan file has a ```` ```mermaid ```` block with a flowchart titled "Modules touched"
- **THEN** the plan viewer shows a figure "Modules touched" with the drawn diagram in place of the code block

#### Scenario: Other code stays code
- **WHEN** a plan file has a ```` ```rust ```` block
- **THEN** it is shown as a code block

### Requirement: Diagram that cannot be drawn
A mermaid block that cannot be drawn SHALL be shown as its source in a code block, under the line "This diagram could not be drawn: <reason>", the reason being the diagram library's message. The other diagrams and the rest of the file SHALL still be shown.

#### Scenario: Invalid diagram
- **WHEN** a plan file has a mermaid block with a syntax error and, after it, a valid one
- **THEN** the first shows "This diagram could not be drawn:" with the reason and its source, and the second is drawn

### Requirement: Diagram source
Each drawn diagram SHALL offer "Show source", which shows the block's text in place of the diagram, and then "Show diagram", which shows the diagram again.

#### Scenario: Toggle source
- **WHEN** the user clicks "Show source" on a drawn diagram
- **THEN** its source is shown in place of the diagram and the button reads "Show diagram"

### Requirement: Diagram at full size
Each drawn diagram SHALL offer "Full size", which opens a dialog titled by the diagram's label showing it at its natural size, scrolling when larger than the dialog, with "Zoom out" and "Zoom in" (from 25% to 400%, starting at 100%) and the zoom shown as a percentage. Escape or a click outside SHALL close it.

#### Scenario: Open full size
- **WHEN** the user clicks "Full size" on the diagram "Modules touched"
- **THEN** a dialog "Modules touched" shows the diagram at 100%

#### Scenario: Zoom in
- **WHEN** the user clicks "Zoom in" in the full-size dialog
- **THEN** the zoom reads 125% and the diagram is drawn larger

### Requirement: Diagrams are untrusted
A diagram SHALL be drawn as inert content: no script, event handler or markup from its text SHALL run or reach the page as an element, and its click directives (`click`, `call`, `href`) SHALL do nothing. Markup in a label SHALL be shown as text, with what makes it unsafe (such as event handler attributes) removed.

#### Scenario: Script in a label
- **WHEN** a diagram's node label is `<img src=x onerror=alert(1)>`
- **THEN** the diagram is drawn, no script runs, the page gains no `img` element from it and the label reads `<img src="x">`

#### Scenario: Click directive
- **WHEN** a flowchart has `click A "https://example.com"` and the user clicks node A
- **THEN** nothing opens and the page does not navigate

### Requirement: Diagram library loaded on demand
The code that draws diagrams SHALL be loaded only when a shown plan file has a mermaid block, once per page, so the board and a task without diagrams load nothing more than before.

#### Scenario: Board without diagrams
- **WHEN** the board and a plan file without mermaid blocks are opened
- **THEN** the page does not download the diagram library

### Requirement: Phase beside the task
The side of the task screen SHALL start, above the human's move, with a "Phase" section showing the task's phase as a label ("Backlog", "Planning", "Ready to build", …, "Closed", "Cancelled"), coloured by the tone of where the task stands (waiting on the human, an agent at work, or neither; see `desktop-board`).

#### Scenario: Plan waiting for approval
- **WHEN** a task in ready-to-build is opened
- **THEN** the side's "Phase" section reads "Ready to build" in the tone of a task waiting on the human

#### Scenario: Cancelled task
- **WHEN** a cancelled task is opened
- **THEN** the side's "Phase" section reads "Cancelled"

### Requirement: Time in the phase
The "Phase" section SHALL show "In this phase: <time>", the time since the task entered its current phase: the latest history entry that moved it into that phase, or the entry that created it for a task in the backlog. The time SHALL read "just now" under a minute, then whole days, hours and minutes as "<d>d <h>h <m>m" with the zero parts left out ("1m", "1h", "1h 5m", "2d 3h"). It SHALL stay current while the screen is open. With no such history entry, only the label SHALL be shown.

#### Scenario: Entered a while ago
- **WHEN** a task that moved to ready-to-build 25 minutes ago is opened
- **THEN** the "Phase" section reads "In this phase: 25m"

#### Scenario: Just entered
- **WHEN** a task that moved to planning 30 seconds ago is opened
- **THEN** the "Phase" section reads "In this phase: just now"

#### Scenario: Back in a phase
- **WHEN** a task went planning → ready-to-build 50 minutes ago and was sent back to planning 10 minutes ago
- **THEN** the "Phase" section reads "In this phase: 10m"

#### Scenario: Phase entry unknown
- **WHEN** a task in publishing has no history entry that moved it into publishing
- **THEN** the "Phase" section shows "Publishing" and no "In this phase" line

### Requirement: Usage beside the task
The side SHALL show a "Usage" section just above "History", with one row per phase that has an agent session, in pipeline order (Planning, Building, Verification, Publishing), then a "Total" row. Each row SHALL show the phase label, the summed run time of its sessions said as the agent sessions list says a duration, the summed cost, and the summed output and cache-write tokens. The section SHALL be hidden when the task has no session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** "Usage" lists "Planning" with "12 min" and "$4.23", "Building" with "1 h 05 min" and "$7.40", then "Total" with "1 h 17 min" and "$11.63"

#### Scenario: No session
- **WHEN** a task in the backlog is opened
- **THEN** the side has no "Usage" section

### Requirement: Tokens in the usage
Each usage row SHALL say its tokens as "<output> output · <cache write> cache write", each count under 1,000 as is, under a million in thousands with one decimal and "k", and above in millions with one decimal and "M".

#### Scenario: Building tokens
- **WHEN** the building sessions used 60,323 output tokens and 224,848 cache-write tokens
- **THEN** the Building row reads "60.3k output · 224.8k cache write"

#### Scenario: Large and small counts
- **WHEN** a phase used 512 output tokens and 1,250,000 cache-write tokens
- **THEN** its row reads "512 output · 1.3M cache write"

### Requirement: Usage not yet known
A session whose `usage` is null SHALL add nothing to a row's cost and tokens. A row with such a session SHALL show its cost followed by "+", with the title "<n> run(s) without a cost yet", and so SHALL the "Total" row. A session with no recorded duration SHALL add nothing to the run time.

#### Scenario: Killed run
- **WHEN** a task had a building session costing $7.40 and a second building session that was killed and left no usage
- **THEN** the Building row's cost reads "$7.40+" with the title "1 run without a cost yet", and the "Total" row's cost ends with "+"

#### Scenario: Agent at work
- **WHEN** a verification agent is at work and its session has no usage yet
- **THEN** the Verification row's cost reads "$0.00+"

### Requirement: Editing the description of a backlog task
Beside a task in `backlog`, the side SHALL offer "Edit description" under the description. It SHALL replace the description with a text box labelled "Description" holding the current description, a "Save description" button, disabled while the text is blank or unchanged, and a "Discard changes" button that restores the description untouched. Saving SHALL ask the factory to edit the task, stay on the task, show the new description and say "Description saved." in the status line; a refusal SHALL go to the banner and keep the text box with what was typed. No other phase SHALL offer "Edit description".

#### Scenario: Edit and save
- **WHEN** the user opens a backlog task, clicks "Edit description", types a new description and clicks "Save description"
- **THEN** the factory is asked to edit the task with the new description, the side shows the new description, the status line says "Description saved." and the history's latest line reads "You edited the description."

#### Scenario: Nothing to save
- **WHEN** the text box is blank or holds the current description
- **THEN** "Save description" is disabled

#### Scenario: Discard
- **WHEN** the user clicks "Discard changes" after typing
- **THEN** the side shows the description as it was and nothing is sent

#### Scenario: Task past the backlog
- **WHEN** a planning task is opened
- **THEN** "Edit description" is not offered

### Requirement: Change under every panel
Below every panel but the plan viewer, the task screen SHALL show a section headed "Change" holding the plan viewer of the task's plan files, in every phase and for every need; with no plan files it SHALL say "This task has no plan files yet.". The section SHALL keep the file chosen when the task's need changes.

#### Scenario: Questions with the change
- **WHEN** a planning task waits on questions and already has plan files
- **THEN** the questions panel is shown, and below it the "Change" section with the plan's files

#### Scenario: Blocked with the change
- **WHEN** a building task is blocked on failed checks
- **THEN** the checks panel is shown, and below it the "Change" section

#### Scenario: Backlog task
- **WHEN** a backlog task is opened
- **THEN** the "Change" section says "This task has no plan files yet."

### Requirement: Task screen follows the agent
While an agent runs the task on screen, the screen SHALL read the task again every 5 seconds, on top of reading it whenever the factory changes, so its change shows what the agent writes as it writes it. When no agent runs it, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building the task on screen ticks a checkbox in `tasks.md`
- **THEN** within about 5 seconds the "tasks.md" tab and the rendered task list show it ticked

### Requirement: Readable task list
In a rendered plan file, a ticked checklist item SHALL be shown muted and struck through, so the open ones stand out; headings SHALL decrease in size from level 1 to level 4, and a level 2 heading SHALL be set apart from what precedes it by a rule above it.

#### Scenario: Ticked and open tasks
- **WHEN** `tasks.md` holds `- [x] Walking skeleton` and `- [ ] Behaviour`
- **THEN** "Walking skeleton" is shown muted and struck through, and "Behaviour" in normal text

### Requirement: Log of a history entry
A history entry whose note ends with "; its log is <path>" SHALL be said without that part, followed by an "Open log" link that opens the log dialog on the log named like the path's last part. The absolute path SHALL NOT be shown.

#### Scenario: Agent that stalled
- **WHEN** a history entry `agent stalled` has the note "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/add-due-dates/logs/agents/20261204T145054Z-building.jsonl"
- **THEN** it reads "The agent ended with nothing to act on: the agent exited with status 1 without reporting an outcome." followed by "Open log"
- **AND** clicking "Open log" opens the log dialog on `20261204T145054Z-building.jsonl`

#### Scenario: Entry without a log
- **WHEN** a history entry's note names no log
- **THEN** it reads as its sentence, with no "Open log"

### Requirement: Images with an answer or with feedback
The comment of "Your answer", the comment of the questions panel and the feedback box of "Your verdict" SHALL take images (see `desktop-board` "Picking images"). Sending SHALL attach each image in order first, then send the answer or the feedback; when an image is refused, the refusal SHALL be shown, nothing else is sent, and the form keeps what was written and the images. The findings panel takes no images.

#### Scenario: Feedback with a mockup
- **WHEN** the person writes feedback, adds `mockup.png` and clicks "Send feedback, plan again"
- **THEN** `mockup.png` is attached, the feedback is sent and the board is shown with "Feedback sent. The task is back in Planning."

#### Scenario: Answers with a screenshot
- **WHEN** the person answers the questions, adds `bug.png` to the comment and sends
- **THEN** `bug.png` is attached before the answers and the notice is "Answers sent. An agent resumed <phase>."

#### Scenario: Image refused
- **WHEN** the factory refuses an image of an answer
- **THEN** the refusal is shown, the task is not answered, and the comment and the images stay in the form

### Requirement: Images beside the task
The side SHALL show, under the task's description, the task's images as a list named "Images", each a thumbnail button "Open <name>", in the order attached, and nothing when the task has none. Opening one SHALL show the image at full size in a dialog titled with its name.

#### Scenario: Task with a screenshot
- **WHEN** a task with `01-bug.png` and `02-mockup.jpg` is opened
- **THEN** the side shows "Open 01-bug.png" and "Open 02-mockup.jpg" with their images

#### Scenario: Open an image
- **WHEN** the person clicks "Open 01-bug.png"
- **THEN** a dialog titled "01-bug.png" shows the image at full size

### Requirement: Plan-gap panel
For a task whose need is plan-gap, the middle SHALL be headed "Sent back from <Phase>: the plan must change", <Phase> being the phase its `plan_gap` names. Under "To decide" it SHALL show the agent's reason, or "The agent gave no reason." without one, then say "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.", then the agent sessions.

#### Scenario: Sent back from building
- **WHEN** a task sent back from building with reason "the plan must say what an overdue todo is" is opened
- **THEN** the middle is headed "Sent back from Building: the plan must change", shows "the plan must say what an overdue todo is" under "To decide", says the code built so far stays, and offers no "Run the checks now"

### Requirement: Deciding a plan gap
For a task whose need is plan-gap, the side SHALL offer "Your decision" with a required field labelled "Your decision for the planner" and "Send decision, plan again", disabled while the field is empty or blank. Sending SHALL answer the task with the decision as its comment; once accepted, the board SHALL be shown with "Decision sent. An agent resumed planning.".

#### Scenario: Decision sent
- **WHEN** the user writes "Overdue means past its due date at midnight" and clicks "Send decision, plan again"
- **THEN** the factory is asked to answer the task with that text as its comment, and the board is shown with "Decision sent. An agent resumed planning."

#### Scenario: No decision written
- **WHEN** the field is empty or holds only spaces
- **THEN** "Send decision, plan again" is disabled and nothing is sent

### Requirement: Phase path
The "Phase" section SHALL show, under the phase label, the list "Phase path" of the phases the task went through, oldest first, from the backlog to its current phase, one step per phase move in its history. A phase the task entered for the n-th time (n > 1) SHALL read "<Phase> · <n-th> pass" ("2nd", "3rd", "4th"…). The current phase SHALL be the last step. A task that never left the backlog SHALL show no path.

#### Scenario: Back in planning after building
- **WHEN** a task went backlog → planning → ready-to-build → building → planning
- **THEN** the path reads "Backlog", "Planning", "Ready to build", "Building", "Planning · 2nd pass", the last as the current step

#### Scenario: Third pass
- **WHEN** a task's plan was sent back twice by feedback
- **THEN** its last step reads "Planning · 3rd pass"

#### Scenario: Still in the backlog
- **WHEN** a task in the backlog is opened
- **THEN** the "Phase" section shows no phase path

### Requirement: History notes shown once
In the history beside the task, a `done` or `plan-gap` entry whose note is the same as the note of the latest `reported <outcome>` entry before it SHALL be said without its note. Any other entry keeps its note.

#### Scenario: Plan gap reason once
- **WHEN** a task's history has "reported plan-gap" with note R followed by "plan-gap" into planning with note R
- **THEN** the history reads "The agent found a gap in the plan: R." and "Back to Planning for a gap in the plan."

#### Scenario: Different notes
- **WHEN** a "done" entry's note differs from the report's before it
- **THEN** both entries keep their notes

### Requirement: Long history notes
In the history beside the task, a note longer than 140 characters SHALL be cut to its first 140 characters followed by "…", with a "more" button that shows the whole sentence and becomes "less", which cuts it again.

#### Scenario: Long feedback
- **WHEN** the history holds feedback of 300 characters
- **THEN** its entry shows the first 140 characters, "…" and "more"; clicking "more" shows the whole feedback and "less"

#### Scenario: Short note
- **WHEN** a note has 140 characters or fewer
- **THEN** it is shown whole, with no "more"

### Requirement: Session log from the history
In the history beside the task, an "An agent started <phase>." entry SHALL offer "Open log" when the task has the session that agent started: the latest session of that phase that started at or before the entry and after the task's previous agent start. "Open log" SHALL open the log dialog on that session (see "Agent sessions and log dialog"). An entry with no such session SHALL offer nothing.

#### Scenario: Open the log of an agent start
- **WHEN** an agent started building at 10:00:03 and the task has the session `20260101T100003Z-building.jsonl`
- **THEN** the entry "An agent started building." offers "Open log", which opens the log dialog with that log's name as subtitle

#### Scenario: No session for an agent start
- **WHEN** an agent start has no session in its phase since the previous agent start
- **THEN** its entry offers no "Open log"
