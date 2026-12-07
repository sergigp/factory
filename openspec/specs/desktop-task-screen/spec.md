# desktop-task-screen Specification

## Purpose
The task screen of the factory's front end (desktop window and web board alike): one task with the human's move in the middle, its details and history beside it, and the plan viewer, questions, findings and checks panels, the agent session log dialog and the cancel dialog. Which moves the factory accepts is in `task-lifecycle`, `questions`, `findings` and `phase-gates`; this spec covers how the screen presents and invokes them. The waiting/need classification is the one in `desktop-board`.

## Requirements

### Requirement: Task screen frame
The task screen SHALL show a "Board" button back to the board, the project name, and the task's "#<number>" (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";" (the full description as its tooltip either way). The top bar SHALL NOT say where the task stands: the phase beside the task and the side's box say it. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on task number 12 titled "Due dates for todos" and described "Add due dates to todos and a filter for overdue ones"
- **THEN** the header reads "#12 Due dates for todos" with "Add due dates to todos and a filter for overdue ones" as its tooltip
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
For a task with no form in the Overview, it SHALL say where the task stands in one sentence, as the board's status line says it (see `desktop-board`), in a paragraph and not as a heading; then its latest 5 activity entries (see `desktop-task-activity`); then the findings table "Findings of verification · <n>" when the task has findings; then, for a task that has a pull request, "Comments on the pull request · <n>" (see "Comments panel"). It SHALL NOT show the plan or the questions, which have their tabs.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the overview has no "Agent is building" heading; it says "Agent is building · <time>" and lists the latest activity, and the side's box says "Agent is building"

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the Overview's sentence starts with "Closed" and the latest activity starts with "You closed the task."

#### Scenario: Task with comments
- **WHEN** a task in revise has 2 comments
- **THEN** the overview shows "Comments on the pull request · 2" with both comments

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

### Requirement: History sentences
The app SHALL say each history event as a sentence, appending ": <note>" where shown as [note], and SHALL show an unknown event as "<event>[: note].".

#### Scenario: Human events
- **WHEN** the events are created, edited, started, approved, feedback, answered, decided, closed, cancelled
- **THEN** they read "Task added to the backlog.", "You edited the description.", "You started planning.", "You approved the plan[note].", "You sent the plan back[note].", "You answered[note].", "You decided[note].", "You closed the task.", "You cancelled the task."

#### Scenario: Agent and factory events
- **WHEN** the events are agent started, agent stalled, reported done, reported plan-gap, needs-human, gate failed, done, plan-gap
- **THEN** they read "An agent started <phase>.", "The agent ended with nothing to act on[note].", "The agent said it is done[note].", "The agent found a gap in the plan[note].", "Stopped for you[note].", "Checks failed[note].", "Moved to <Phase>[note].", "Back to <Phase> for a gap in the plan[note]."

#### Scenario: Review events
- **WHEN** the events are revise, rebased, round cap reached, route auto, route human, comment r12 done, ready to merge, merge postponed, merge failed, merged, merged outside, pull request closed
- **THEN** they read "Sent to revise[note].", "The factory rebased the branch[note].", "Too many revise rounds: stopped for you[note].", "Route: merges alone[note].", "Route: needs a person[note].", "Comment r12: done[note].", "Ready to merge[note].", "Merge put off[note].", "The merge failed[note].", "Merged[note].", "Merged outside the factory.", "The pull request was closed."

### Requirement: Moves beside the task
The side SHALL say, under the phase, what the task waits for in a box, amber only when the next move is the human's:
- in the backlog, "Your move" with "Start planning" (staying on the task), disabled with the project's missing items listed under it while the project is not ready;
- with no agent running and a ready project, "No agent is running", the task's `problem` when it has one, and "Start agent", which asks the factory to run the task now;
- with no agent running in a project that is not ready, "The project is not ready", the project's missing items, and no "Start agent";
- in review, "In review", the status line's sentence, and "Open pull request" and "Check now", which asks the factory to run the task (watching its pull request at once), neutral; waiting for approval, "Your move", "The pull request is green and needs a person's approval.", "Approve" and "Open pull request", amber;
- in merging, "Merging", neutral; blocked in merging, "Your move", the blocked reason and "Close if merged", which asks the factory to close the task, a refusal coded `pull-request-not-merged` shown as a passing notice and any other in the banner;
- queued, "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.", neutral;
- paused, "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.", neutral;
- limited, "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it), neutral;
- with an agent at work, "Agent is planning|building|verifying|opening the pull request|revising the pull request" (by phase) and "This page updates when the agent is done.", in the agent's blue.

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the side shows "No agent is running", that problem, and "Start agent", in the amber box

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the side shows "The project is not ready" and the 5 missing playbooks, and no "Start agent" button

#### Scenario: Start planning while not ready
- **WHEN** a backlog task is opened in a project that is not ready
- **THEN** "Start planning" is disabled and the missing items are listed under it

#### Scenario: Queued
- **WHEN** a building task second of two in the scheduler's queue is opened
- **THEN** the side's box reads "Waiting for an agent" and "2 of 2 in the queue. An agent starts on it when one is free." in the neutral style, not amber

#### Scenario: Agent at work
- **WHEN** a task an agent is building is opened
- **THEN** the side's box reads "Agent is building" and "This page updates when the agent is done." in the agent's blue style

#### Scenario: Approve from the task screen
- **WHEN** the user clicks "Approve" on a task in review waiting for approval
- **THEN** the factory is asked to approve the task (`POST …/approve`); a refusal goes to the banner

#### Scenario: Check now
- **WHEN** the user clicks "Check now" on a task in review
- **THEN** the factory is asked to run the task

### Requirement: Approve feedback
The side's "Approve" SHALL be disabled and read "Approving…" while the factory is asked to approve the task, then stay disabled and read "Approved, merging soon" once the factory accepts, with the notice "Approved. The factory merges it at its next check of the pull request, within a minute.". A refused approval SHALL leave it enabled. It SHALL share what was approved with the board's "Approve and merge" (see `desktop-board-sections`).

#### Scenario: Approved on the board
- **WHEN** a task was approved with "Approve and merge" on the board and its task screen is opened before it merges
- **THEN** the side's button reads "Approved, merging soon" and is disabled

### Requirement: Cancel and remove
The side SHALL offer "Cancel task" for any task not closed or cancelled, and "Remove record" only for tasks in backlog, closed or cancelled that are not archived. Removing SHALL need no confirmation, go back to the board on success and stay on the task with the refusal otherwise.

#### Scenario: Task in progress
- **WHEN** a building task is opened
- **THEN** "Cancel task" is offered and "Remove record" is not

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** only "Remove record" is offered

#### Scenario: Archived task
- **WHEN** a task cancelled last week is opened
- **THEN** neither "Cancel task" nor "Remove record" is offered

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
- **THEN** the Logs tab starts with "An agent has been at work for 23 m."

#### Scenario: Waiting for the usage limit
- **WHEN** a task is queued, not paused, with no problem, and the scheduler's `usage_limit_resets_at` is today at 19:30 local time
- **THEN** the Logs tab starts with "Waiting: the Claude usage limit resets at 19:30."

### Requirement: Timeline in the Logs tab
The Logs tab SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as "Times in the Logs tab" says it and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in danger tone; a gate as "Checks passed" or "Checks failed: <failed names>". A failure to read it as a danger notice.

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
- **THEN** its row reads "<Phase> agent: running for 5 m"

#### Scenario: Server restarted during a session
- **WHEN** an older session has no end recorded
- **THEN** its row reads "<Phase> agent: no end recorded, reported nothing"

### Requirement: Times in the Logs tab
The Logs tab and the side's Activity section SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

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
The "Phase" section SHALL show "In this phase: <time>", the time since the task entered its current phase: the latest history entry that moved it into that phase, or the entry that created it for a task in the backlog. The time SHALL read "just now" under a minute, then whole days, hours and minutes as "<d> d <h> h <m> m" with the zero parts left out ("1 m", "1 h", "1 h 5 m", "2 d 3 h"). It SHALL stay current while the screen is open. With no such history entry, only the label SHALL be shown.

#### Scenario: Entered a while ago
- **WHEN** a task that moved to ready-to-build 25 minutes ago is opened
- **THEN** the "Phase" section reads "In this phase: 25 m"

#### Scenario: Just entered
- **WHEN** a task that moved to planning 30 seconds ago is opened
- **THEN** the "Phase" section reads "In this phase: just now"

#### Scenario: Back in a phase
- **WHEN** a task went planning → ready-to-build 50 minutes ago and was sent back to planning 10 minutes ago
- **THEN** the "Phase" section reads "In this phase: 10 m"

#### Scenario: Phase entry unknown
- **WHEN** a task in publishing has no history entry that moved it into publishing
- **THEN** the "Phase" section shows "Publishing" and no "In this phase" line

### Requirement: Usage beside the task
The side SHALL show a "Usage" section just above "Activity", with one row per phase that has an agent session, in pipeline order (Planning, Building, Verification, Publishing), then a "Total" row. Each row SHALL show the phase label, the summed run time of its sessions ("<1 m", "23 m", "1 h 5 m"), the summed cost, and the summed output and cache-write tokens. The section SHALL be hidden when the task has no session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** "Usage" lists "Planning" with "12 m" and "$4.23", "Building" with "1 h 5 m" and "$7.40", then "Total" with "1 h 17 m" and "$11.63"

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

### Requirement: Route beside the task
For a task with a `route`, the side SHALL show a "Route" section under the phase: "Merges alone" or "Needs a person", "(set by you)" when a person set it, the route's reasons as a list, and its complexity when reported ("Complexity: <level>"). It SHALL offer "Needs a person" when the route is `auto` and "Can merge alone" when it is `human`, each asking the factory to set the route (`POST …/route` with `{route}`), disabled while it asks; a refusal coded `human-route-required` SHALL be shown as a passing notice with its message, any other in the banner.

#### Scenario: Human route with reasons
- **WHEN** a task in review has route `human` for `touches migrations/0003_due.sql (migrations/**)` and complexity `medium`
- **THEN** the side's "Route" section reads "Needs a person", that reason, "Complexity: medium", and offers "Can merge alone"

#### Scenario: Force a person
- **WHEN** the user clicks "Needs a person" on a task whose route is `auto`
- **THEN** the app posts `{"route": "human"}` to the task's `route`, and the section reads "Needs a person (set by you)" once the task updates

#### Scenario: Auto refused
- **WHEN** the user clicks "Can merge alone" and the factory refuses with `human-route-required` "the route stays human: touches migrations/0003_due.sql (migrations/**)"
- **THEN** that message is shown as a passing notice and no refusal banner appears

#### Scenario: No route yet
- **WHEN** a task in building is opened
- **THEN** the side shows no "Route" section

### Requirement: Comments panel
The comments of a task's pull request (`GET …/comments`) SHALL be listed oldest first, each with its author, a "bot" tag for a bot, its file and line when inline, its text, and its outcome: "Waiting for the agent" with no outcome, or "Done", "Question <id>", "Follow-up <slug>" or "Finding <id>" with the outcome's note. A follow-up SHALL link to its backlog task's screen.

#### Scenario: Comments with outcomes
- **WHEN** a task has `r12` by alice on `src/todo.rs:42` done with note "renamed", `c7` by `coderabbit` (bot) as follow-up `export-todos-csv`, and `c8` by bob with no outcome
- **THEN** the panel lists "alice", "src/todo.rs:42", the text and "Done: renamed"; "coderabbit" with a "bot" tag and "Follow-up export-todos-csv" linking to that task; "bob" and "Waiting for the agent"

### Requirement: Archived task is read-only
A task whose view says `archived` SHALL open in the normal task screen with every tab and detail, and without any control that moves or changes it: no move box, no "Cancel task", no "Remove record", no route switch, no description edit, no image attach. Links that only open something (the pull request, a log, a diagram) SHALL stay.

#### Scenario: Merged last week
- **WHEN** a task merged last week with a human route is opened from the Archive
- **THEN** its Overview, Plan, Activity and Logs tabs and its "PR #<n> ↗" link are shown, and no button switches its route or removes it

#### Scenario: Closed today
- **WHEN** a task closed today is opened from Done today
- **THEN** "Remove record" is offered as before

### Requirement: Back to the Archive
A task opened from the Archive SHALL have "‹ Archive" in place of "‹ Board" in its top bar, going back to the Archive.

#### Scenario: Back
- **WHEN** the user opens an archived task from the Archive and clicks "‹ Archive"
- **THEN** the Archive screen is shown again

### Requirement: Copy a cancelled task
The side of a cancelled task, archived or not, SHALL offer "Copy into a new task". It SHALL open the New task dialog with "What do you want?" filled with the task's description and the task's images in the dialog. Each image SHALL enter the dialog without the number the factory put in front of its name (`01-sketch.png` enters as `sketch.png`, named uniquely like any image the dialog takes), and the description's references to it SHALL point at that name, so that the new task stores it under a single number (`01-sketch.png`, not `01-01-sketch.png`); each image the description does not reference SHALL get its reference appended to the description, on a line of its own, in the order the task's images were attached, so that it is attached with the new task. The dialog then works as for any new task: the new task's name is derived from the description's words, not its image references and not the cancelled task's name, and when that name is taken the next free one is used. An image that cannot be read SHALL be left out, with the notice "Not every image could be copied.".

#### Scenario: Copy with images
- **WHEN** the user clicks "Copy into a new task" on a cancelled task `remote-sync` described "Sync todos with a remote server." with one image `01-sketch.png` it does not reference
- **THEN** the New task dialog opens with "Sync todos with a remote server.", a blank line and `![sketch](sketch.png)`, and `sketch.png` shown as a thumbnail

#### Scenario: Copy named from its words
- **WHEN** the user copies the cancelled task `remote-sync` (named by hand) described "Sync todos with a remote server." with the image `01-sketch.png`, and clicks "Add to backlog" without changing anything
- **THEN** a new task `sync-todos-remote-server` is added, with the image attached as `01-sketch.png` and its description ending in `![sketch](01-sketch.png)`

#### Scenario: Copy of a task named from the same words
- **WHEN** the cancelled task copied is itself named `sync-todos-remote-server`, and the user adds the copy without changing anything
- **THEN** the new task is added as `sync-todos-remote-server-2`

#### Scenario: Image already referenced
- **WHEN** the cancelled task's description already references `01-sketch.png`, one of its images, as `![the sketch](01-sketch.png)`
- **THEN** the dialog opens with the description where that reference reads `![the sketch](sketch.png)`, no reference appended, and `sketch.png` shown as a thumbnail

#### Scenario: Two copied images of the same name
- **WHEN** the cancelled task has the images `01-image.png` and `02-image.png`
- **THEN** they enter the dialog as `image.png` and `image-2.png`

#### Scenario: Image gone
- **WHEN** one of the task's images cannot be read
- **THEN** the dialog opens with the description and the other images, and "Not every image could be copied." is shown

#### Scenario: Not offered elsewhere
- **WHEN** a closed or a building task is opened
- **THEN** "Copy into a new task" is not offered
