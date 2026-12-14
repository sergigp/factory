# desktop-task-screen Specification

## Purpose
The task screen of the factory's front end (desktop window and web board alike): one task with the human's move in the middle, its details and history beside it, and the plan viewer, questions, findings and checks panels, the agent session log dialog and the cancel dialog. Which moves the factory accepts is in `task-lifecycle`, `questions`, `findings` and `phase-gates`; this spec covers how the screen presents and invokes them. The waiting/need classification is the one in `desktop-board`.

## Requirements

### Requirement: Task screen frame
The task screen SHALL show the board's top bar (project menu, Board and Archive tabs with the Board tab current and its needs-you badge, Settings, New task; see `desktop-board`); the Board tab SHALL go back to the board. The screen SHALL show no breadcrumb. Neither the top bar nor the main column SHALL show the task's title or where it stands outside the state card. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on task number 12 titled "Due dates for todos"
- **THEN** the top bar's "Board" tab is current, there is no breadcrumb, and the side reads "#12" and the title "Due dates for todos"

#### Scenario: Back to the board
- **WHEN** the user clicks the "Board" tab on a task
- **THEN** the board is shown

#### Scenario: Status said once
- **WHEN** a task queued "2 of 2" for an agent, or one an agent is building, is opened
- **THEN** the top bar shows neither "Waiting for an agent: 2 of 2 in the queue", "Agent is building", "Waiting on you" nor "Next ›"

### Requirement: After a move, back to the board
After a successful verdict, answer or decisions sent from the task screen, the app SHALL go back to the board and show a passing notice. A refused move SHALL stay on the task with the input kept and the refusal in the banner.

#### Scenario: Refused approval
- **WHEN** approving the plan is refused
- **THEN** the task screen stays and the refusal banner shows the factory's words

### Requirement: Verdict on a plan
For a task whose plan waits for approval, the Needs you card SHALL offer "Your verdict": the primary "Approve plan, start building" and a feedback box "Or send it back" with "Send feedback, plan again", disabled while the feedback is blank. Both SHALL be disabled while a move is in flight. Notices: "Plan approved. An agent started building." and "Feedback sent. The task is back in Planning.".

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
The Needs you card for questions SHALL say on its right "asked <elapsed> ago · question <n>" ("questions <first>–<last>" with several open), from the task's `updated_at` and the open questions' ids. Each open question SHALL be shown with its text as the title, "Agent's full context" collapsed when it has a context, its options as radio rows labelled with their text and the recommended one marked "· recommended" and preselected, and "Own answer" with a text field that selects it on focus. An open-ended question SHALL show a text box prefilled with the recommendation. "Add a note or image" SHALL show an optional comment that takes images. "<n> earlier answer(s)" SHALL select the Questions document, shown only when some question was answered.

#### Scenario: Recommendations preselected
- **WHEN** a task with open question Q7 is opened
- **THEN** the card reads "question 7" and Q7's recommendation is selected

#### Scenario: Earlier answers
- **WHEN** 6 questions were answered before and the user clicks "6 earlier answers"
- **THEN** the Questions document is selected

### Requirement: Sending answers
"Send answer, resume <phase>" ("Send answers, resume <phase>" with several open questions) SHALL send an answer for every open question (the chosen option's key or the words written) and the comment. It SHALL be disabled while sending or while any chosen own answer is blank. On success the notice SHALL be "Answers sent. An agent resumed <phase>.".

#### Scenario: Accept recommendations
- **WHEN** the user sends without changing anything
- **THEN** each question is answered with its recommendation

#### Scenario: Empty own answer
- **WHEN** "Own answer" is chosen and left blank for Q2
- **THEN** sending is disabled and the card says "Write your own answer for Q2, or pick an option."

### Requirement: Findings panel
The findings panel SHALL be headed "<n> finding(s) need(s) your decision" and show each finding awaiting decision with id, summary, severity, category, its location as a line of code and "At stake: <risk>" when given, offering "Fix it", "Leave it", "Amend plan" (the code is right: the plan is corrected in place and the task stays in verification) and a plan-again choice (the scope must change: the task goes back to planning), the recommendation marked "· recommended" and preselected ("Fix it" without one). An optional comment SHALL be offered. Other findings SHALL be listed under "Already settled · <n>" as the Findings document lists them.

#### Scenario: Settled table
- **WHEN** a task has fixed and left findings
- **THEN** they are listed under "Already settled" each with its id, its severity and status chips ("Fixed", "Left"), its category, its summary and its location as code

#### Scenario: Amend recommended
- **WHEN** a finding awaiting decision recommends `amend`
- **THEN** "Amend plan" is preselected and marked "· recommended"

### Requirement: Sending decisions
The send button SHALL read "Send decisions, plan again" when any decision is the plan-again choice and "Send decisions, resume verification" otherwise (an amend included), and SHALL send every decision with the comment.

#### Scenario: Plan change chosen
- **WHEN** one finding is set to the plan-again choice and the decisions are accepted
- **THEN** the board is shown with "Decisions sent. The task is back in Planning."

#### Scenario: Resume verification
- **WHEN** all findings are fix or leave and the decisions are accepted
- **THEN** the board is shown with "Decisions sent. An agent resumed verification."

#### Scenario: Amend chosen
- **WHEN** one finding is set to "Amend plan" and the decisions are accepted
- **THEN** the decision `amend` is sent for it
- **AND** the board is shown with "Decisions sent. An agent resumed verification."

### Requirement: Checks panel
For a task whose need is blocked (blocked without questions, findings or a plan gap), the Needs you card SHALL be titled "<Phase> stopped: <reason>", add "The last attempt failed: <checks>." when known, and offer a Checks section that never runs by itself. "Run the checks now" SHALL ask the factory for the phase's gate checks, reading "Running the checks in the worktree…" while disabled; a failure SHALL be shown as a danger notice in the section. Checks SHALL be listed one per line, a green tick in a circle before a passed one and a red cross before a failed one, the failed one's name in red, then the output of each failed check.

#### Scenario: Run the checks
- **WHEN** the user clicks "Run the checks now"
- **THEN** each check is listed with a tick or a cross, the output of each failed check is shown, and the button becomes "Run checks again"

### Requirement: Answering a blocked task
For a task whose need is blocked (blocked without questions, findings or a plan gap), the Needs you card SHALL offer "Your answer", under the checks, with an optional comment and the primary "Answer and resume <phase>", which sends the comment as the answer.

#### Scenario: Resume
- **WHEN** the user answers a task blocked in building and the factory accepts
- **THEN** the board is shown with "Answer sent. An agent resumed building."

### Requirement: Task details beside the task
The side SHALL start with the task's "#<number>" in muted text on its own line (left out while it has none), then its title, or its description while it has none, without a trailing ",", ":" or ";", as a level 1 heading (18px, line height 1.3) with the full description as its tooltip. The side SHALL NOT show the task's slug, its branch nor its description: Your request shows the description.

#### Scenario: Details
- **WHEN** a task number 32 with slug `add-due-dates` titled "Due dates" is opened
- **THEN** the side reads "#32" then the heading "Due dates", and nowhere "add-due-dates"

#### Scenario: Branch named otherwise
- **WHEN** a task with slug `add-due-dates` on branch `feature/due-dates` is opened
- **THEN** the side reads neither "add-due-dates" nor "feature/due-dates"

#### Scenario: Untitled task
- **WHEN** a task with no title, described "Add due dates to todos, and a filter:", is opened
- **THEN** the side's heading reads "Add due dates to todos, and a filter"

#### Scenario: Entry from another day
- **WHEN** the latest activity entry is from 3 December at 14:50 and today is 4 December
- **THEN** its row in the side's Activity section reads "3 Dec 14:50"

### Requirement: History sentences
The app SHALL say each history event as a sentence, appending ": <note>" where shown as [note], and SHALL show an unknown event as "<event>[: note].".

#### Scenario: Human events
- **WHEN** the events are created, edited, started, approved, feedback, answered, decided, closed, cancelled
- **THEN** they read "Task added to the backlog.", "You edited the description.", "You started planning.", "You approved the plan[note].", "You sent the plan back[note].", "You answered[note].", "You decided[note].", "You closed the task.", "You cancelled the task."

#### Scenario: Agent and factory events
- **WHEN** the events are agent started, agent stalled, reported done, reported plan-gap, needs-human, gate failed, done, plan-gap
- **THEN** they read "An agent started <phase>.", "The agent ended with nothing to act on[note].", "The agent said it is done[note].", "The agent found a gap in the plan[note].", "Stopped for you[note].", "Checks failed[note].", "Moved to <Phase>[note].", "Back to <Phase> for a gap in the plan[note]."

#### Scenario: Auto build event
- **WHEN** the event is auto build, from planning to building
- **THEN** it reads "The plan went to building without approval (auto build)[note]."

#### Scenario: Review events
- **WHEN** the events are revise, rebased, round cap reached, route auto, route human, comment r12 done, ready to merge, merge postponed, merge failed, merged, merged outside, pull request closed
- **THEN** they read "Sent to revise[note].", "The factory rebased the branch[note].", "Too many revise rounds: stopped for you[note].", "Route: merges alone[note].", "Route: needs a person[note].", "Comment r12: done[note].", "Ready to merge[note].", "Merge put off[note].", "The merge failed[note].", "Merged[note].", "Merged outside the factory.", "The pull request was closed."

### Requirement: Approve feedback
The Needs you card's "Approve" SHALL be disabled and read "Approving…" while the factory is asked to approve the task, then stay disabled and read "Approved, merging soon" once the factory accepts, with the notice "Approved. The factory merges it at its next check of the pull request, within a minute.". A refused approval SHALL leave it enabled. It SHALL share what was approved with the board's "Approve and merge" (see `desktop-board-sections`).

#### Scenario: Approved on the board
- **WHEN** a task was approved with "Approve and merge" on the board and its task screen is opened before it merges
- **THEN** the card's button reads "Approved, merging soon" and is disabled

#### Scenario: Approve from the task screen
- **WHEN** the user clicks "Approve" on a task in review waiting for approval
- **THEN** the factory is asked to approve the task (`POST …/approve`); a refusal goes to the banner

### Requirement: Cancel and remove
The side's Actions SHALL offer "Cancel task" for any task not in the backlog, closed or cancelled, which opens the cancel dialog, and "Delete task" for a task in the backlog, which removes it. Neither SHALL be offered for a closed or cancelled task, nor for an archived one. Deleting SHALL need no confirmation, go back to the board on success and stay on the task with the refusal otherwise.

#### Scenario: Task in progress
- **WHEN** a building task is opened
- **THEN** "Cancel task" is offered, and not "Delete task"

#### Scenario: Backlog task
- **WHEN** a backlog task is opened and the user clicks "Delete task"
- **THEN** the factory is asked to remove the task (`DELETE …/tasks/<slug>`) and the board is shown

#### Scenario: Closed task
- **WHEN** a task closed today is opened
- **THEN** neither "Cancel task", "Delete task" nor "Remove record" is offered

#### Scenario: Archived task
- **WHEN** a task cancelled last week is opened
- **THEN** neither "Cancel task", "Delete task" nor "Remove record" is offered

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
The Sessions and logs document SHALL start with a line saying where the task stands with the scheduler, from its status (see `scheduler`): "An agent has been at work for <elapsed>." while a run holds it and the task's `agent_started_at` is known, "An agent is at work." while a run holds it otherwise; "Waiting for an agent: <i> of <n> in the queue." when queued; "Waiting: the scheduler is paused." when its queue entry is paused; "Waiting: the Claude usage limit resets at <time>." when it is queued, not paused, and the scheduler's `usage_limit_resets_at` is set (the time as the app's clock times say it); "No agent started: <problem>" in danger tone when it has a problem. A task in none of these SHALL get no line.

#### Scenario: Preflight refused
- **WHEN** a task in planning is queued with problem "cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** Sessions and logs starts with "No agent started: cannot run 'add-due-dates': no playbook declared for planning; set `playbook` under [planning] in the config"

#### Scenario: Status cannot be read
- **WHEN** the scheduler's status cannot be read
- **THEN** Sessions and logs shows no such line and still lists the timeline

#### Scenario: Agent at work for a while
- **WHEN** a run holds a task whose `agent_started_at` is 23 minutes ago
- **THEN** Sessions and logs starts with "An agent has been at work for 23 m."

#### Scenario: Waiting for the usage limit
- **WHEN** a task is queued, not paused, with no problem, and the scheduler's `usage_limit_resets_at` is today at 19:30 local time
- **THEN** Sessions and logs starts with "Waiting: the Claude usage limit resets at 19:30."

### Requirement: Timeline in the Logs tab
The Sessions and logs document SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as "Times in the Logs tab" says it, its phase as a badge in a column of its own so the sentences line up, and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in the failure red; a gate as "Checks passed" or "Checks failed: <failed names>", in the failure red when failed. A failure to read it as a danger notice.

#### Scenario: Session that reported nothing
- **WHEN** a building session exited with status 1 after 75 seconds without reporting
- **THEN** its row shows the "Building" badge and reads "Building agent: the agent exited with status 1, 1m 15s, reported nothing" with "Open log"

#### Scenario: Task just added
- **WHEN** a task just added is opened on Sessions and logs
- **THEN** it lists one row, with the "Backlog" badge, "Task added to the backlog."

### Requirement: Gate rounds in the Logs tab
A gate round SHALL be one line of Sessions and logs, its phase's badge and "Checks passed" or "Checks failed: <failed names>"; its checks SHALL be in the Checks document.

#### Scenario: Open a failed round
- **WHEN** a building round failed on lint
- **THEN** Sessions and logs shows the "Building" badge and "Checks failed: lint" in red, and no list of checks

### Requirement: Session state in sentences
A session with no end recorded SHALL read "running for <elapsed>" when it is the newest session and an agent runs the task, and "no end recorded" otherwise. Its outcome SHALL read "reported done", "reported a gap in the plan", "stopped for you" or "reported nothing", and its duration as "<m>m <s>s" or nothing when unknown.

#### Scenario: Session at work
- **WHEN** the newest session started 5 minutes ago, has no end recorded and an agent runs the task
- **THEN** its row reads "<Phase> agent: running for 5 m"

#### Scenario: Server restarted during a session
- **WHEN** an older session has no end recorded
- **THEN** its row reads "<Phase> agent: no end recorded, reported nothing"

### Requirement: Times in the Logs tab
Sessions and logs and the Checks document SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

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

### Requirement: Tokens in the usage
Each usage row SHALL say its output tokens and its cache-write tokens in columns of their own, each count under 1,000 as is, under a million in thousands with one decimal and "k", and above in millions with one decimal and "M".

#### Scenario: Building tokens
- **WHEN** the building sessions used 60,323 output tokens and 224,848 cache-write tokens
- **THEN** the Building row reads "60.3k" output tokens and "224.8k" cache write

#### Scenario: Large and small counts
- **WHEN** a phase used 512 output tokens and 1,250,000 cache-write tokens
- **THEN** its row reads "512" and "1.3M"

### Requirement: Usage not yet known
A session whose `usage` is null SHALL add nothing to a row's cost and tokens. A row with such a session SHALL show its cost followed by "+", with the title "<n> run(s) without a cost yet", and so SHALL the "Total" row. A session with no recorded duration SHALL add nothing to the run time.

#### Scenario: Killed run
- **WHEN** a task had a building session costing $7.40 and a second building session that was killed and left no usage
- **THEN** the Building row's cost reads "$7.40+" with the title "1 run without a cost yet", and the "Total" row's cost ends with "+"

#### Scenario: Agent at work
- **WHEN** a verification agent is at work and its session has no usage yet
- **THEN** the Verification row's cost reads "$0.00+"

### Requirement: Task screen follows the agent
While an agent runs the task on screen, the screen SHALL read the task again every 5 seconds, on top of reading it whenever the factory changes, so its plan documents show what the agent writes as it writes it. When no agent runs it, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building the task on screen ticks a checkbox in `tasks.md`
- **THEN** within about 5 seconds the Tasks row's count and the Tasks document show it ticked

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

### Requirement: Plan-gap panel
For a task whose need is plan-gap, the Needs you card SHALL be titled "Sent back from <Phase>: the plan must change", <Phase> being the phase its `plan_gap` names. Under "To decide" it SHALL show the agent's reason, or "The agent gave no reason." without one, then say "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.", then "Your decision".

#### Scenario: Sent back from building
- **WHEN** a task sent back from building with reason "the plan must say what an overdue todo is" is opened
- **THEN** the card is titled "Sent back from Building: the plan must change", shows "the plan must say what an overdue todo is" under "To decide", says the code built so far stays, and offers no "Run the checks now"

### Requirement: Deciding a plan gap
For a task whose need is plan-gap, the Needs you card SHALL offer "Your decision", under the plan-gap panel, with a required field labelled "Your decision for the planner" and the primary "Send decision, plan again", disabled while the field is empty or blank. Sending SHALL answer the task with the decision as its comment; once accepted, the board SHALL be shown with "Decision sent. An agent resumed planning.".

#### Scenario: Decision sent
- **WHEN** the user writes "Overdue means past its due date at midnight" and clicks "Send decision, plan again"
- **THEN** the factory is asked to answer the task with that text as its comment, and the board is shown with "Decision sent. An agent resumed planning."

#### Scenario: No decision written
- **WHEN** the field is empty or holds only spaces
- **THEN** "Send decision, plan again" is disabled and nothing is sent

### Requirement: Agent session log dialog
The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the session as a transcript (see `agent-transcript`), "The session wrote nothing." when its log is empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

### Requirement: Route beside the task
For a task with a `route`, the Route document SHALL show, under its title, "Merge" with a chip "Merges alone" (green) or "Needs a person" (amber), "set by you" when a person set it, "Complexity" with a chip of its level when reported, and "Why" with the route's reasons as a list. Except on a closed, cancelled, archived or unknown-phase task, it SHALL offer, beside its title, "Needs a person" when the route is `auto` and "Can merge alone" when it is `human`, each asking the factory to set the route (`POST …/route` with `{route}`), disabled while it asks; a refusal coded `human-route-required` SHALL be shown as a passing notice with its message, any other in the banner. The route SHALL NOT be shown under Actions.

#### Scenario: Human route with reasons
- **WHEN** the user selects Route on a task in review with route `human` for `touches migrations/0003_due.sql (migrations/**)` and complexity `medium`
- **THEN** the document reads "Needs a person", that reason, the complexity "medium", and offers "Can merge alone"

#### Scenario: Force a person
- **WHEN** the user clicks "Needs a person" in the Route document of a task whose route is `auto`
- **THEN** the app posts `{"route": "human"}` to the task's `route`, and the route reads "Needs a person" "set by you" once the task updates

#### Scenario: Auto refused
- **WHEN** the user clicks "Can merge alone" and the factory refuses with `human-route-required` "the route stays human: touches migrations/0003_due.sql (migrations/**)"
- **THEN** that message is shown as a passing notice and no refusal banner appears

#### Scenario: No route yet
- **WHEN** a task in building is opened
- **THEN** the list has no Route row and the side shows no route

### Requirement: Archived task is read-only
A task whose view says `archived` SHALL open in the normal task screen with every document and detail, and without any control that moves or changes it: no button in the state card but "Open PR", no Actions, no route switch, no request editing, no image attach or removal. Links that only open something (the pull request, a log, a diagram, a plan file on GitHub) SHALL stay.

#### Scenario: Merged last week
- **WHEN** a task merged last week with a human route is opened from the Archive
- **THEN** its documents and the closed card with "Open PR" are shown, and no button switches its route or removes it

#### Scenario: Closed today
- **WHEN** a task closed today is opened from Done recently
- **THEN** it has no Actions and no "Remove record", as any closed task

### Requirement: Back to the Archive
A task opened from the Archive SHALL show the top bar with the Archive tab current, going back to the Archive; the Board tab SHALL still go to the board.

#### Scenario: Back
- **WHEN** the user opens an archived task from the Archive and clicks the "Archive" tab
- **THEN** the Archive screen is shown again

### Requirement: Task screen layout
The task screen SHALL show, under its top bar, the state card and the documents in the main column, and the fact side on the right, in every state, the backlog included. The main column SHALL have 20px padding on top, 32px on the sides and 48px at the bottom, with 16px between state card and documents. The documents SHALL be a 208px list, a 24px gap, then the document card. The side SHALL be 340px wide with 24px padding and 24px between its sections. The screen SHALL draw only with the design library's colours and blocks: amber only for a human's move, green only for a live agent or something done, red only for failures and for "Cancel task" and "Delete task", a phase's colours for where the task is, greys for the rest, and an ink primary button.

#### Scenario: Task at work
- **WHEN** a task an agent is building is opened
- **THEN** the screen shows the state card, the document list with the selected document beside it, and the fact side

#### Scenario: Backlog task
- **WHEN** a backlog task is opened
- **THEN** the screen shows the "Not started" card, the document list with Your request selected, and the request beside it

#### Scenario: Same spacing in every state
- **WHEN** a running, a needs-you, a closed and a backlog task are opened in turn at the same window size
- **THEN** the document list starts at the same x and is 208px wide in each, and the side is 340px wide in each

### Requirement: State card by need
The state card SHALL be chosen by the task's need (see `desktop-board`): questions, findings, plan-gap, blocked, plan and approve → the Needs you card; agent → the Agent running card; start → the Not started card; every other need → the card for every other need. A task whose view says `archived` SHALL get the card for every other need. The card's inputs SHALL start fresh whenever the task's need changes.

#### Scenario: Question waiting
- **WHEN** a task blocked with an open question is opened
- **THEN** the state card is the amber Needs you card with the question

#### Scenario: Need changes
- **WHEN** the user has typed an own answer and the task's need changes from questions to agent
- **THEN** the Agent running card is shown, and the typed answer is gone

### Requirement: Needs you card
The Needs you card SHALL be amber, headed "Needs you · <phase> is paused" (the phase in lower case), or "Needs you · the plan waits for your verdict" for need plan and "Needs you · the pull request waits for your approval" for need approve, with "waiting <elapsed>" on the right (elapsed since the task's `updated_at`). Under it SHALL be the need's form: the questions (see "Questions panel"), the findings panel, the plan-gap panel with "Your decision", the checks panel with "Your answer", "Your verdict", or "Approve" with "Open pull request" after the route line "Route · <route> · <reasons>" when the task has a route. A task blocked in merging SHALL show its blocked reason and "Close if merged" in this card.

#### Scenario: Blocked in publishing
- **WHEN** a task blocked in publishing on a check, with no question, finding or plan gap, waiting for 18 minutes, is opened
- **THEN** the card reads "Needs you · publishing is paused" and "waiting 18 m", with the checks panel and "Your answer"

#### Scenario: Plan to judge
- **WHEN** a task in ready-to-build is opened
- **THEN** the card reads "Needs you · the plan waits for your verdict" and offers "Approve plan, start building"

#### Scenario: Pull request to approve
- **WHEN** a task in review waiting for approval, with route `human` for "above your auto-merge level", is opened
- **THEN** the card reads "Needs you · the pull request waits for your approval", "Route · Needs a person · above your auto-merge level", with "Approve" and "Open pull request"

### Requirement: Agent running card
The Agent running card SHALL be white with a top edge in the phase's colour, and read "<Phase> agent running" after a green live dot, then "· <elapsed since agent_started_at>" (left out when unknown) and "· <progress>" ("plan task <n> of <total>" while building with plan progress, "round <failed gates + 1>" otherwise). It SHALL offer "Full log", which opens the log dialog on the task's `current_log` (left out without one), show the latest lines of that log in the dark log box with a cursor after the last, as the board's Running card does, and end with the sentence of "When you will be asked". It SHALL NOT offer "Stop agent".

#### Scenario: Building
- **WHEN** a task an agent has been building for 4 minutes, plan task 3 of 12, is opened
- **THEN** the card reads "Building agent running · 4 m · plan task 3 of 12", offers "Full log", and its log box shows the log's latest lines

#### Scenario: Live tail stops
- **WHEN** the task's agent ends and the card is replaced
- **THEN** the app stops following its log

### Requirement: When you will be asked
Under the Agent running card's log box the screen SHALL say, by phase: planning "You'll be asked if the planner has questions, then to approve the plan.", or, for a task with `auto_build`, "You'll be asked only if the planner has questions: building starts by itself."; building "You'll be asked only if the build gets stuck."; verification "You'll be asked only if a finding needs your call." followed by " So far: <n> finding(s)." when the task has findings; publishing "You'll be asked to approve the pull request if it needs a person."; revise "You'll be asked only if a review comment needs your answer.".

#### Scenario: Verification with findings
- **WHEN** a verification agent runs on a task with 3 findings
- **THEN** the card ends with "You'll be asked only if a finding needs your call. So far: 3 findings."

#### Scenario: Planning an auto-build task
- **WHEN** a planning agent runs on a task with `auto_build` true
- **THEN** the card ends with "You'll be asked only if the planner has questions: building starts by itself."

#### Scenario: Planning a task without auto build
- **WHEN** a planning agent runs on a task with `auto_build` false
- **THEN** the card ends with "You'll be asked if the planner has questions, then to approve the plan."

### Requirement: Not started card
The Not started card SHALL have a grey top edge, read "Not started" and "Shape the request as much as you like. Nothing runs until you start planning.", and offer the primary "Start planning", which asks the factory to start planning and stays on the task. While the project is not ready, "Start planning" SHALL be disabled with the project's missing items listed under it. While the request has changes not yet saved, "Start planning" SHALL save them first and start planning only once they are saved.

#### Scenario: Start planning
- **WHEN** the user clicks "Start planning" on a backlog task of a ready project
- **THEN** the factory is asked to start planning the task, and the task screen stays

#### Scenario: Project not ready
- **WHEN** a backlog task is opened in a project that is not ready
- **THEN** "Start planning" is disabled and the missing items are listed under it

#### Scenario: Unsaved request
- **WHEN** the user types in the request and clicks "Start planning" before 2 seconds have passed
- **THEN** the factory is asked to edit the task with the new request, then to start planning it

### Requirement: Card for every other need
For needs agent-idle, not-ready, review, merging, queued, paused, limited and nothing, the state card SHALL be neutral, with a title and a sentence:
- agent-idle: "No agent is running", the task's `problem` or "The task is ready for an agent, and none was started.", and "Start agent", which asks the factory to run the task;
- not-ready: "The project is not ready", "No agent starts in it until it has:" and the missing items, no "Start agent";
- review: "In review", the review status sentence, the route line when the task has a route, "Open pull request" and "Check now", which asks the factory to run the task;
- merging: "Merging", the route line when the task has a route, and "Open pull request";
- queued: "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.";
- paused: "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.";
- limited: "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it);
- nothing: where the task stands, as the board's status line says it.
The route line SHALL read "Route · <Merges alone|Needs a person>", " (set by you)" when a person set it, then " · <reasons>" joined by "; ". A closed or cancelled task SHALL show the closed card instead (see "Closed state card"). An archived task's card SHALL offer no button but "Open PR".

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the card shows "No agent is running", that problem and "Start agent", neutral

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the card shows "The project is not ready" and the 5 missing playbooks, and no "Start agent"

#### Scenario: Queued
- **WHEN** a building task second of two in the scheduler's queue is opened
- **THEN** the card reads "Waiting for an agent" and "2 of 2 in the queue. An agent starts on it when one is free."

#### Scenario: Check now
- **WHEN** the user clicks "Check now" on a task in review
- **THEN** the factory is asked to run the task

#### Scenario: Route in review
- **WHEN** a task in review with route `auto` and no reason is opened
- **THEN** the card reads "Route · Merges alone"

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the card is the closed card and the word "Closed" appears in it at most once

### Requirement: Documents
Beside the selected document the screen SHALL show the list "Documents", its rows under the headings Request, Plan, Decisions, Proof, Usage and Agents (11px, uppercase, weight 700, grey `#8a8a92`), in this order: Your request; Proposal, Design, Specs, Tasks; Questions, Findings, Route; Checks, Changes; Cost and tokens; Sessions and logs, Activity. A row SHALL be left out while its document has nothing and no placeholder applies (see "Document counts"), and a heading with no row left SHALL be left out. Rows SHALL be 32px tall with radius 6, the name on the left, lined up with the headings, and the count on the right in tabular figures; a row's ground SHALL reach 8px left of its name. Clicking a row SHALL select it (`aria-current`) and show its document in a white card beside the list; the selected row SHALL be a white card with a 1px border, a light shadow and weight 600. A placeholder row ("after planning", "not found") SHALL be greyed and not selectable. There SHALL be no Pull request document: the state card and the side link to the pull request.

#### Scenario: Task at work
- **WHEN** a building task with proposal, design, two spec files and tasks, two answered questions, no finding, a worktree with changes, a pull request, sessions and activity is opened
- **THEN** the list reads Your request, Proposal, Design, Specs, Tasks, Questions, Findings, Checks, Changes, Cost and tokens, Sessions and logs, Activity under their headings, with no Route and no Pull request

#### Scenario: Backlog task
- **WHEN** a backlog task with two images is opened
- **THEN** the list reads Your request "2 images" (selected), Proposal "after planning" greyed, and Activity

#### Scenario: Select a document
- **WHEN** the user clicks "Tasks"
- **THEN** "Tasks" is the current row and the Tasks document is shown

### Requirement: Document counts
Each row SHALL say on its right, muted unless said otherwise: Your request "<n> image(s)" (nothing without images); Proposal "after planning" grey before the task has a plan, in the backlog and in planning; Specs the number of its files; Tasks "<done> of <total>", green and bold when all are done; Questions "<k> open · <n>" amber while any is open, "<n> answered", or "none" once the task left the backlog without a question; Findings "<n> · <k> to decide" amber while any awaits a decision, "<n> · live" while the task is in verification, "<n> · all decided", or "none yet" without a finding before the task is closed or cancelled, "none" after; Route "needs a person" or "merges alone"; Checks "<k> failing" red, "passed" green and bold, or "not run yet" grey; Changes "<n> file(s)"; Cost and tokens the total cost; Sessions and logs the number of sessions; Activity nothing.

#### Scenario: Open question
- **WHEN** a task asked 10 questions, one of them open
- **THEN** the Questions row reads "1 open · 10" in amber

#### Scenario: Build done
- **WHEN** the plan's `tasks.md` has 12 checkbox lines, all ticked
- **THEN** the Tasks row reads "12 of 12" in bold green

#### Scenario: Last round failed
- **WHEN** the task's latest gate round failed on one check
- **THEN** the Checks row reads "1 failing" in red

#### Scenario: Nothing decided yet
- **WHEN** a building task with no question and no finding is opened
- **THEN** the Questions row reads "none" and the Findings row "none yet", both muted

#### Scenario: Merged pull request
- **WHEN** a closed task whose pull request merged is opened
- **THEN** the list has no Pull request row, and the closed card offers "Open PR"

### Requirement: Document that opens
When the task screen opens, Proposal SHALL be selected when the task's plan waits for approval and the plan has a proposal (else its first plan document), and Your request otherwise.

#### Scenario: Plan waiting for approval
- **WHEN** a task in ready-to-build with a proposal is opened
- **THEN** Proposal is selected, with the verdict in the state card above it

#### Scenario: Open questions
- **WHEN** a task blocked with open questions is opened
- **THEN** Your request is selected, with the questions in the state card

### Requirement: Document kept while the task updates
The selected document SHALL stay selected while the task is read again. It SHALL change by itself only when the task's need changes to one that waits on the human other than agent-idle (see `desktop-board`), to the document that would open then, and to Your request when the selected document is no longer listed.

#### Scenario: Activity kept while an agent works
- **WHEN** Activity is selected and the factory changes the task while its agent keeps working
- **THEN** Activity stays selected

#### Scenario: Plan written while on Sessions and logs
- **WHEN** Sessions and logs is selected and the planning agent moves the task to ready-to-build
- **THEN** Proposal is selected

### Requirement: Your request document
The Your request document SHALL be headed "Your request" with "written <day> <short month>" (the task's `created` entry), show the task's description rendered as GitHub-flavoured markdown, as untrusted as a plan file, then the task's images as thumbnail buttons "Open <name>", in the order attached, each opening the image at full size in a dialog titled with its name. "Copy" SHALL copy the description's text and say "Request copied." as a passing notice.

#### Scenario: Request with images
- **WHEN** a task described "## Why\nIt is slow." with `01-bug.png` and `02-mockup.jpg` is opened on Your request
- **THEN** it shows a heading "Why", the paragraph "It is slow." and "Open 01-bug.png" and "Open 02-mockup.jpg"

#### Scenario: Open an image
- **WHEN** the person clicks "Open 01-bug.png"
- **THEN** a dialog titled "01-bug.png" shows the image at full size

### Requirement: Editing the request in the backlog
For a task in the backlog that is not archived, the request SHALL offer "Read" and "Edit" (pressed buttons). "Edit" SHALL show, side by side, a text box labelled "Markdown" holding the description and a region "Preview" rendering what is typed as it is typed. No other phase SHALL offer "Edit".

#### Scenario: Live preview
- **WHEN** the user clicks "Edit" and types "## Not now"
- **THEN** the Preview shows a heading "Not now"

#### Scenario: Task past the backlog
- **WHEN** a planning task is opened
- **THEN** its request offers no "Edit"

### Requirement: Request saved by itself
The request being edited SHALL be saved, by asking the factory to edit the task, 2 seconds after the last keystroke, and at once when the user clicks "Read", leaves the task screen or clicks "Start planning". Text that is blank or equal to the saved description SHALL NOT be sent. Beside the heading the request SHALL read "● Saved", "Saving…" or "Unsaved changes", in grey. A refusal SHALL go to the banner and keep the text typed, reading "Unsaved changes".

#### Scenario: Pause in typing
- **WHEN** the user types a new request and stops for 2 seconds
- **THEN** the factory is asked to edit the task once with the new request, and the request reads "● Saved"

#### Scenario: Back to Read
- **WHEN** the user types and clicks "Read" within 2 seconds
- **THEN** the factory is asked to edit the task with the new request at once

#### Scenario: Blank request
- **WHEN** the user clears the text box
- **THEN** nothing is sent and the request reads "Unsaved changes"

### Requirement: Images of a backlog request
While editing the request of a backlog task, each image SHALL offer "Remove <name>", which asks the factory to remove that image (see `task-attachments`), and an "Add images" tile SHALL attach the images picked or dropped, in order. A refusal SHALL go to the banner.

#### Scenario: Remove an image
- **WHEN** the user clicks "Remove 01-bug.png" while editing a backlog request
- **THEN** the factory is asked to remove `01-bug.png` (`DELETE …/attachments/01-bug.png`) and the image is gone once the task updates

#### Scenario: Add an image
- **WHEN** the user picks `sketch.png` with "Add images"
- **THEN** `sketch.png` is attached to the task

### Requirement: Plan documents
Proposal, Design and Specs SHALL render, as GitHub-flavoured markdown with diagrams, the plan's `proposal.md`, `design.md`, and every other plan file but `tasks.md` (the files under `specs/` and any other, by path), each headed by its file name. While the task has a worktree they SHALL offer "Open in VS Code" on the shown file (path under the task's worktree unless the factory gave an absolute path; a failure said as a passing notice); a plan read from a branch of a task with a pull request SHALL offer "Open on GitHub" on the file instead. A plan read from elsewhere than the task's worktree plan folder SHALL say where in one muted line (see "Plan of an ended task"). Specs with more than one file SHALL offer one button per file, labelled by its path without the plan folder, the first selected; the file chosen SHALL stay chosen while the task is read again.

#### Scenario: Two spec files
- **WHEN** the plan has `specs/a/spec.md` and `specs/b/spec.md` and the user selects Specs
- **THEN** the Specs row reads "2", and buttons `specs/a/spec.md` (selected) and `specs/b/spec.md` are shown with `specs/a/spec.md` rendered

#### Scenario: Choice kept on a new read
- **WHEN** the user shows `specs/b/spec.md` and the task is read again
- **THEN** `specs/b/spec.md` is still the file shown

#### Scenario: Archived proposal on GitHub
- **WHEN** a merged task with pull request `https://github.com/acme/todo/pull/31` has its plan read from `openspec/changes/archive/2026-12-07-board-polish` on `main`, and the user clicks "Open on GitHub" on Proposal
- **THEN** `https://github.com/acme/todo/blob/main/openspec/changes/archive/2026-12-07-board-polish/proposal.md` is opened

### Requirement: Tasks document
The Tasks document SHALL be headed "Tasks" with muted "tasks.md · <done> of <total> done", show a grey progress bar of the ticked checkbox lines of the plan's `tasks.md`, then its checklist grouped under its level 2 headings (15px, bold), each item a box that cannot be changed, ticked (a white tick on grey) when done and empty when open, the item's text in the text colour either way, and offer "Open in VS Code" or "Open on GitHub" as the plan documents do. Nothing in it SHALL be green.

#### Scenario: Grouped checklist
- **WHEN** `tasks.md` has "## Walking skeleton" with one ticked item and "## Behaviour" with one ticked and one open item
- **THEN** the document reads "tasks.md · 2 of 3 done", lists the group "Walking skeleton" with its item ticked, and "Behaviour" with one ticked and one empty box, and the progress bar is at 2 of 3

### Requirement: Questions document
The Questions document SHALL list every question the task asked, open and answered, in the order asked, each with its id as a chip and its text (15px, weight 600), then under it, indented on a light ground with a grey left edge, "Answer" and the chosen option's text or the answer as written, or "Not answered yet" muted when open, with 20px above and below each question and a rule between them. When a question was answered SHALL NOT be shown: the app does not receive it.

#### Scenario: Some open
- **WHEN** a task asked 4 questions and 3 are open
- **THEN** the Questions row reads "3 open · 4" and the document lists Q1 with its answer and Q2 to Q4 as "Not answered yet"

### Requirement: Findings document
The Findings document SHALL list every finding of the task under "Findings of verification · <n>", one block each: its id, a chip of its severity (red for critical and high, orange for medium, grey otherwise), a chip of its status ("Fixed" green, "Needs your decision" amber, "To fix" blue, a to-amend chip blue (for example "Plan to amend"), "Plan must change" red, "Left" and "Unknown" grey) and its category; then its summary (15px); then its location as a line of code.

#### Scenario: Decided findings
- **WHEN** a task has 4 findings, all fixed or left, and the user selects Findings
- **THEN** the row reads "4 · all decided" and the document lists the 4, each with its severity and status chips and its location as code

#### Scenario: A finding to amend
- **WHEN** a task has a `to-amend` finding
- **THEN** the document lists it with its to-amend status chip, not as "Unknown"

### Requirement: Checks document
The Checks document SHALL be titled "Checks" and list the task's gate rounds, latest first, each open in a bordered block: its phase's badge, "Checks passed" in green or "Checks failed" in red, its time on the right, then its checks as the checks panel lists them, with the output of each failed one. Under them it SHALL offer "Run them now" with "Run the checks now", as the checks panel does. It SHALL be listed once the task has a worktree, reading "not run yet" while it has no gate round.

#### Scenario: Not run yet
- **WHEN** a building task with a worktree and no gate round is opened
- **THEN** the Checks row reads "not run yet" and its document says "The checks have not run yet." with "Run the checks now"

#### Scenario: Failed round
- **WHEN** a building round failed on lint and passed build and test
- **THEN** the document shows the "Building" badge, "Checks failed", ticks before build and test, a cross before lint, and lint's output, without a click

### Requirement: Changes document
The Changes document SHALL say "<files> file(s) changed, +<insertions> −<deletions>" from the task's `changes`, and offer "Open worktree in VS Code". It SHALL be listed only while the task's `changes` is known.

#### Scenario: Changes
- **WHEN** a task's branch changes 14 files with 220 insertions and 31 deletions
- **THEN** the Changes row reads "14 files" and the document "14 files changed, +220 −31"

### Requirement: Cost and tokens document
The Cost and tokens document SHALL show a table with the columns Phase, Agent time, Cost, Output tokens and Cache write: one row per phase that has an agent session, in pipeline order, its phase as a badge, then a bold "Total" row; each with the summed run time of its sessions ("<1 m", "23 m", "1 h 5 m"), the summed cost and its tokens (see "Tokens in the usage" and "Usage not yet known"), the figures right-aligned in tabular figures. Its row in the list SHALL read the total cost, ending with "+" when a session has no cost yet. It SHALL be listed only while the task has a session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** the table lists "Planning" with "12 m" and "$4.23", "Building" with "1 h 5 m" and "$7.40", then "Total" with "1 h 17 m" and "$11.63", and the row reads "$11.63"

### Requirement: Sessions and logs document
The Sessions and logs document SHALL show what the factory does with the task now, the timeline, its gate rounds and "Open log" on each session, as the requirements below say. It SHALL always be listed.

#### Scenario: Task just added
- **WHEN** a task just added is opened on Sessions and logs
- **THEN** it lists one row, "Task added to the backlog."

### Requirement: Activity document
The Activity document SHALL list the task's whole activity in the board's rows (see `desktop-task-activity`). It SHALL be listed while the task has an activity entry.

#### Scenario: Failed attempts
- **WHEN** the user selects Activity on a task whose last three building sessions exited with status 1
- **THEN** it shows three rows "Agent started Building", each with its day and time, and no group

### Requirement: Phase and status beside the task
Under the title, the side SHALL show the task's phase badge, 26px tall with 13px text, and its status: "● waiting on you · <elapsed since updated_at>" in amber when its need waits on the human; "● agent running · <elapsed since agent_started_at>" in green when an agent runs it (the time left out when unknown); "not started · added <when>" in the backlog ("added yesterday", "added 3 d ago"); nothing for a closed or cancelled task, whose card says how it ended; and where the task stands, as the board's status line says it, in grey otherwise.

#### Scenario: Waiting on you
- **WHEN** a task blocked with a question for 18 minutes is opened
- **THEN** the side reads the phase badge and "● waiting on you · 18 m" in amber

#### Scenario: Backlog
- **WHEN** a backlog task added yesterday is opened
- **THEN** the side reads "Backlog" and "not started · added yesterday"

#### Scenario: Merged
- **WHEN** a task whose pull request merged on 7 December is opened
- **THEN** the side reads "Closed" under the title and nothing after it

#### Scenario: Cancelled
- **WHEN** a task cancelled on 6 December is opened
- **THEN** the side reads "Cancelled" under the title and nothing after it

### Requirement: Pull request beside the task
For a task with a pull request that is neither closed nor cancelled, the side SHALL show, right under its header, a card "Pull request #<number>" with a badge "Open", "Merged" or "Closed" from its `pull_request_status`, each CI check as "✓ <name>", "✕ <name>" or "○ <name>" (passed, failed, pending or skipped), the review ("No review yet", "Approved", "Changes requested"), "branch up to date" or "branch behind its base", and "Open on GitHub ↗". Without a known status it SHALL show only the title and "Open on GitHub ↗". Without a pull request, and on a closed or cancelled task (whose closed card has "Open PR"), there SHALL be no card.

#### Scenario: Open with a failing check
- **WHEN** a task's pull request #48 is open, its checks `tests` passed and `ci green` failed, with no review and its branch up to date
- **THEN** the card reads "Pull request #48", "Open", "✓ tests", "✕ ci green", "No review yet" and "branch up to date"

#### Scenario: Closed task
- **WHEN** a closed task with a merged pull request is opened
- **THEN** the side has no pull request card

### Requirement: Phases beside the task
The side SHALL show the list "Phases": backlog, planning, ready-to-build, building, verification and publishing, then review, revise and merging once the task entered them, then closed or cancelled when it is there; each with a dot in its phase's colour and its label, in rows 30px tall with 4px between them. Each phase the task was in SHALL show the time it spent there, summed over each stay from the history (the current stay up to now), as whole days, hours and minutes with the zero parts left out ("1 d", "26 m", "1 h 12 m"), "<1 m" under a minute. The current phase of a live task SHALL be bold, with a halo, and `aria-current="step"`; phases not reached SHALL be greyed with no time. On a closed or cancelled task, only the phases it was in SHALL be listed, all as done, with no current phase; its Closed or Cancelled row SHALL show the date and time it got there ("7 Dec 16:30") instead of a duration, not bold.

#### Scenario: Back in planning
- **WHEN** a task spent 1 day in the backlog, 20 minutes in planning, 10 minutes in ready-to-build, was sent back and has been in planning again for 6 minutes
- **THEN** "Phases" reads Backlog "1 d", Planning "26 m" (current), Ready to build "10 m", then Building, Verification and Publishing greyed

#### Scenario: Merged
- **WHEN** a task closed on 7 December at 16:30 went through review and merging
- **THEN** "Phases" lists every phase through Merging with its time, then Closed with "7 Dec 16:30", none bold nor `aria-current`, and no Revise

#### Scenario: Cancelled while building
- **WHEN** a task cancelled on 6 December at 10:05 while building is opened
- **THEN** "Phases" lists Backlog, Planning, Ready to build and Building with their times, then Cancelled with "6 Dec 10:05", and no Verification nor Publishing

### Requirement: Actions beside the task
At the bottom of the side, under a top border, "Actions" SHALL hold 34px buttons of one style in a two-column grid: "Open in VS Code" (opening the task's worktree) when the task has a worktree, then "Cancel task", for any task neither in the backlog, closed nor cancelled; "Delete task" alone for a task in the backlog. A single button SHALL take the full width. "Cancel task" and "Delete task" SHALL be outlined in red. A closed, cancelled, archived or unknown-phase task SHALL have no Actions.

#### Scenario: Task at work
- **WHEN** a building task with a worktree is opened
- **THEN** Actions offers "Open in VS Code" and "Cancel task" side by side at equal width

#### Scenario: Backlog
- **WHEN** a backlog task is opened
- **THEN** Actions offers only "Delete task", at full width

#### Scenario: No worktree
- **WHEN** a task queued for planning without a worktree is opened
- **THEN** Actions offers only "Cancel task", at full width

#### Scenario: Closed or cancelled
- **WHEN** a closed or a cancelled task is opened
- **THEN** the side has no Actions section

### Requirement: Latest activity beside the task
The side SHALL show an "Activity" section with the latest 4 rows of the task's activity, as the board's rows say them (see `desktop-task-activity`), and "All activity ▸", which selects the Activity document. It SHALL be left out while the task has no activity entry. The side SHALL NOT show the task's cost: the closed card and Cost and tokens do.

#### Scenario: All activity
- **WHEN** the user clicks "All activity ▸" beside a task
- **THEN** the Activity document is selected

#### Scenario: Latest four
- **WHEN** a task has 6 activity entries
- **THEN** the side's Activity section lists the 4 newest

#### Scenario: Phase move
- **WHEN** the latest entry moved the task from planning to ready-to-build
- **THEN** its row shows the "Planning" and "Ready to build" badges with "→" between them, and "waits for you"

### Requirement: Closed state card
A closed or cancelled task SHALL show the closed card, with a 4px top border in its phase's colour, its outcome line on top and, under a divider, its figures: agent time (the sum of its sessions), cost, its route ("Merges alone" or "Needs a person", labelled "route", or "route, set by you" when a person set it; left out without a route), and "<n> findings" with "all decided" (left out without a finding).

#### Scenario: Merged task
- **WHEN** a task merged on 7 December at 16:30, with 1 h 16 m of sessions costing $11.45 and 9 decided findings, is opened
- **THEN** the card reads "✓ Merged", "7 Dec 16:30", "Open PR", then "1 h 16 m" agent time, "$11.45" cost and "9 findings" "all decided"

#### Scenario: Merged alone
- **WHEN** a merged task whose route was `auto` is opened
- **THEN** its figures include "Merges alone" "route"

### Requirement: Outcome line of a closed task
The closed card's first line SHALL read "✓ Merged" (15px, 700, green) when the pull request merged, else "Closed"; then muted "<day month> <time>" of the move that closed it; then "Open PR" on the right when there is a pull request. It SHALL NOT say how the pull request merged nor what happened to the worktree and branch. A cancelled task's SHALL read "✕ Cancelled" muted, then "by you · <day month>", plus " · branch kept" when the task says its cancel kept its branch (`kept_branch`, see `http-api`).

#### Scenario: Merge base unknown
- **WHEN** a task merged with `squash` on 7 December at 16:30 whose plan was not found is opened
- **THEN** the line reads "7 Dec 16:30", without "squashed" nor "worktree and branch removed"

#### Scenario: Cancelled task
- **WHEN** a task cancelled from building on 6 December (`kept_branch` set), with no pull request, is opened
- **THEN** the card reads "✕ Cancelled", "by you · 6 Dec · branch kept", no "Open PR", and its agent time and cost

#### Scenario: Cancelled in the backlog
- **WHEN** a task cancelled in the backlog on 6 December (no `kept_branch`) is opened
- **THEN** the card reads "by you · 6 Dec", without "branch kept"

#### Scenario: Open PR
- **WHEN** the user clicks "Open PR" on the closed card
- **THEN** the pull request's URL is opened outside the app

### Requirement: Route document
A task with a `route` SHALL list "Route" under Decisions, opening the Route document (see "Route beside the task").

#### Scenario: Route row
- **WHEN** a task in review with route `auto` is opened
- **THEN** the list has "Route" reading "merges alone" under Decisions, and selecting it shows the route with "Needs a person"

### Requirement: Plan of an ended task
A plan read from elsewhere than the task's worktree plan folder (the plan's `source`, see `http-api`) SHALL be said at the top of Proposal, Design, Specs and Tasks in one muted line: "Read from <folder>/ on <branch>." or "Read from <folder>/ in the worktree." A closed or cancelled task that had been planned (its history left planning) and whose plan has no file SHALL list Proposal, Design, Specs and Tasks greyed with "not found", not selectable.

#### Scenario: Merged task read from the archive
- **WHEN** a merged task's plan comes with source folder `openspec/changes/archive/2026-12-07-board-polish` on branch `main`, and the user selects Tasks
- **THEN** the Tasks document says "Read from openspec/changes/archive/2026-12-07-board-polish/ on main." and lists its checklist

#### Scenario: Plan not found
- **WHEN** a merged task whose plan has no file is opened
- **THEN** Proposal, Design, Specs and Tasks are listed greyed with "not found", and clicking one changes nothing

#### Scenario: Never planned
- **WHEN** a task cancelled in the backlog is opened
- **THEN** the list has no Plan heading

### Requirement: Readable documents
The documents SHALL be set for reading: a plan document's markdown at 15px with line height 1.7, 16px between blocks, its section headings at 18px; the lines of Tasks, Questions, Findings and Route at 15px. Text between backquotes in a task, a question, an answer, a finding's summary or a route's reason SHALL be shown as code (monospace on a light ground), the backquotes left out; a backquote left open SHALL be shown as it is. Every document SHALL be titled at 15px over a rule.

#### Scenario: Code in a task
- **WHEN** a line of `tasks.md` reads "Add `--json` to `list`"
- **THEN** the Tasks document shows "--json" and "list" as code, and no backquote

### Requirement: Auto build beside the task
For a task with `auto_build` true in backlog or planning, the side SHALL show, under the phase badge and status, "Auto build · builds once the plan is ready, without your approval". In any other phase, or with `auto_build` false, it SHALL show nothing of it.

#### Scenario: Backlog task with auto build
- **WHEN** a backlog task with `auto_build` true is opened
- **THEN** the side reads "Auto build · builds once the plan is ready, without your approval" under its status

#### Scenario: Building
- **WHEN** that task is in building
- **THEN** the side has no "Auto build" line

#### Scenario: Without auto build
- **WHEN** a planning task with `auto_build` false is opened
- **THEN** the side has no "Auto build" line
