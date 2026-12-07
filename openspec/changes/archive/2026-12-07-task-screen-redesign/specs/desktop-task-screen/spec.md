## ADDED Requirements

### Requirement: Task screen layout
The task screen SHALL show, under its top bar, the state card on top of the middle, the documents under it, and the fact side, 340 px wide, on the right. A task in the backlog SHALL show its request in place of the documents, at their full width, with no document list. The screen SHALL draw only with the design library's colours and blocks: amber only for a human's move, green only for a live agent, red only for failures and for "Cancel task", "Delete task" and "Remove record", a phase's colours for where the task is, greys for the rest, and an ink primary button.

#### Scenario: Task at work
- **WHEN** a task an agent is building is opened
- **THEN** the screen shows the state card, the document list with the selected document beside it, and the fact side

#### Scenario: Backlog task
- **WHEN** a backlog task is opened
- **THEN** the screen shows the "Not started" card and the request under it, with no document list

### Requirement: State card by need
The state card SHALL be chosen by the task's need (see `desktop-board`): questions, findings, plan-gap, blocked, plan and approve → the Needs you card; agent → the Agent running card; start → the Not started card; every other need → the card for every other need. A task whose view says `archived` SHALL get the card for every other need. The card's inputs SHALL start fresh whenever the task's need changes.

#### Scenario: Question waiting
- **WHEN** a task blocked with an open question is opened
- **THEN** the state card is the amber Needs you card with the question

#### Scenario: Need changes
- **WHEN** the user has typed an own answer and the task's need changes from questions to agent
- **THEN** the Agent running card is shown, and the typed answer is gone

### Requirement: Needs you card
The Needs you card SHALL be amber, headed "Needs you · <phase> is paused" (the phase in lower case), or "Needs you · the plan waits for your verdict" for need plan and "Needs you · the pull request waits for your approval" for need approve, with "waiting <elapsed>" on the right (elapsed since the task's `updated_at`). Under it SHALL be the need's form: the questions (see "Questions panel"), the findings panel, the plan-gap panel with "Your decision", the checks panel with "Your answer", "Your verdict", or "Approve" with "Open pull request". A task blocked in merging SHALL show its blocked reason and "Close if merged" in this card.

#### Scenario: Blocked in publishing
- **WHEN** a task blocked in publishing on a check, with no question, finding or plan gap, waiting for 18 minutes, is opened
- **THEN** the card reads "Needs you · publishing is paused" and "waiting 18 m", with the checks panel and "Your answer"

#### Scenario: Plan to judge
- **WHEN** a task in ready-to-build is opened
- **THEN** the card reads "Needs you · the plan waits for your verdict" and offers "Approve plan, start building"

#### Scenario: Pull request to approve
- **WHEN** a task in review waiting for approval is opened
- **THEN** the card reads "Needs you · the pull request waits for your approval" with "Approve" and "Open pull request"

### Requirement: Agent running card
The Agent running card SHALL be white with a top edge in the phase's colour, and read "<Phase> agent running" after a green live dot, then "· <elapsed since agent_started_at>" (left out when unknown) and "· <progress>" ("plan task <n> of <total>" while building with plan progress, "round <failed gates + 1>" otherwise). It SHALL offer "Full log", which opens the log dialog on the task's `current_log` (left out without one), show the latest lines of that log in the dark log box with a cursor after the last, as the board's Running card does, and end with the sentence of "When you will be asked". It SHALL NOT offer "Stop agent".

#### Scenario: Building
- **WHEN** a task an agent has been building for 4 minutes, plan task 3 of 12, is opened
- **THEN** the card reads "Building agent running · 4 m · plan task 3 of 12", offers "Full log", and its log box shows the log's latest lines

#### Scenario: Live tail stops
- **WHEN** the task's agent ends and the card is replaced
- **THEN** the app stops following its log

### Requirement: When you will be asked
Under the Agent running card's log box the screen SHALL say, by phase: planning "You'll be asked if the planner has questions, then to approve the plan."; building "You'll be asked only if the build gets stuck."; verification "You'll be asked only if a finding needs your call." followed by " So far: <n> finding(s)." when the task has findings; publishing "You'll be asked to approve the pull request if it needs a person."; revise "You'll be asked only if a review comment needs your answer.".

#### Scenario: Verification with findings
- **WHEN** a verification agent runs on a task with 3 findings
- **THEN** the card ends with "You'll be asked only if a finding needs your call. So far: 3 findings."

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
- review: "In review", the review status sentence, "Open pull request" and "Check now", which asks the factory to run the task;
- merging: "Merging" and "Open pull request";
- queued: "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.";
- paused: "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.";
- limited: "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it);
- nothing: where the task stands, as the board's status line says it.
An archived task's card SHALL offer no button.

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

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the card's sentence starts with "Closed"

### Requirement: Documents
Beside the selected document the screen SHALL show the list "Documents", 220 px wide, its rows under the headings Request, Plan, Decisions, Proof, Usage and Agents, in this order: Your request; Proposal, Design, Specs, Tasks; Questions, Findings; Checks, Changes, Pull request; Cost and tokens; Sessions and logs, Activity. A row SHALL be left out while its document has nothing (see "Document counts"), and a heading with no row left SHALL be left out. Clicking a row SHALL select it (`aria-current`) and show its document in a white card beside the list.

#### Scenario: Task at work
- **WHEN** a building task with proposal, design, two spec files and tasks, two answered questions, a worktree with changes, no pull request, sessions and activity is opened
- **THEN** the list reads Your request, Proposal, Design, Specs, Tasks, Questions, Checks, Changes, Cost and tokens, Sessions and logs, Activity under their headings, with no Findings and no Pull request

#### Scenario: Select a document
- **WHEN** the user clicks "Tasks"
- **THEN** "Tasks" is the current row and the Tasks document is shown

### Requirement: Document counts
Each row SHALL say on its right: Your request "<n> image(s)" (nothing without images); Specs the number of its files; Tasks "<done> of <total>", green when all are done; Questions "<k> open · <n>" amber while any is open, else "<n> answered"; Findings "<n> · <k> to decide" amber while any awaits a decision, "<n> · live" while the task is in verification, else "<n> · all decided"; Checks "<k> failing" red, "passed", or "not run yet" grey; Changes "<n> file(s)"; Pull request "#<number>"; Cost and tokens the total cost (see "Cost and tokens document"); Sessions and logs the number of sessions; Activity nothing.

#### Scenario: Open question
- **WHEN** a task asked 7 questions, one of them open
- **THEN** the Questions row reads "1 open · 7" in amber

#### Scenario: Build done
- **WHEN** the plan's `tasks.md` has 12 checkbox lines, all ticked
- **THEN** the Tasks row reads "12 of 12" in green

#### Scenario: Last round failed
- **WHEN** the task's latest gate round failed on one check
- **THEN** the Checks row reads "1 failing" in red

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
Proposal, Design and Specs SHALL render, as GitHub-flavoured markdown with diagrams, the plan's `proposal.md`, `design.md`, and every other plan file but `tasks.md` (the files under `specs/` and any other, by path), each headed by its file name and offering "Open in VS Code" on the shown file (path under the task's worktree unless the factory gave an absolute path; a failure said as a passing notice). Specs with more than one file SHALL offer one button per file, labelled by its path without the plan folder, the first selected; the file chosen SHALL stay chosen while the task is read again.

#### Scenario: Two spec files
- **WHEN** the plan has `specs/a/spec.md` and `specs/b/spec.md` and the user selects Specs
- **THEN** the Specs row reads "2", and buttons `specs/a/spec.md` (selected) and `specs/b/spec.md` are shown with `specs/a/spec.md` rendered

#### Scenario: Choice kept on a new read
- **WHEN** the user shows `specs/b/spec.md` and the task is read again
- **THEN** `specs/b/spec.md` is still the file shown

### Requirement: Tasks document
The Tasks document SHALL be headed "Tasks" with "tasks.md", show a progress bar of the ticked checkbox lines of the plan's `tasks.md`, then its checklist grouped under its level 2 headings, each item a checkbox that cannot be changed, ticked ones in green, and offer "Open in VS Code".

#### Scenario: Grouped checklist
- **WHEN** `tasks.md` has "## Walking skeleton" with one ticked item and "## Behaviour" with one ticked and one open item
- **THEN** the document lists the group "Walking skeleton" with its item checked, and "Behaviour" with one checked and one unchecked item, and the progress bar is at 2 of 3

### Requirement: Questions document
The Questions document SHALL list every question the task asked, open and answered, in the order asked, each with its id, its text, and the chosen option's text or the answer as written, or "Not answered yet" when open. When a question was answered SHALL NOT be shown: the app does not receive it.

#### Scenario: Some open
- **WHEN** a task asked 4 questions and 3 are open
- **THEN** the Questions row reads "3 open · 4" and the document lists Q1 with its answer and Q2 to Q4 as "Not answered yet"

### Requirement: Findings document
The Findings document SHALL show the table "Findings of verification · <n>" of every finding of the task, as the findings panel's settled table shows them.

#### Scenario: Decided findings
- **WHEN** a task has 4 findings, all fixed or left, and the user selects Findings
- **THEN** the row reads "4 · all decided" and the table lists the 4 with their statuses

### Requirement: Checks document
The Checks document SHALL list the task's gate rounds, latest first, each as "Checks passed" or "Checks failed: <failed names>" with its time, opening to its checks as the gate rounds of Sessions and logs do, and offer "Run the checks now" as the checks panel does. It SHALL be listed once the task has a worktree, reading "not run yet" while it has no gate round.

#### Scenario: Not run yet
- **WHEN** a building task with a worktree and no gate round is opened
- **THEN** the Checks row reads "not run yet" and its document says "The checks have not run yet." with "Run the checks now"

### Requirement: Changes document
The Changes document SHALL say "<files> file(s) changed, +<insertions> −<deletions>" from the task's `changes`, and offer "Open worktree in VS Code". It SHALL be listed only while the task's `changes` is known.

#### Scenario: Changes
- **WHEN** a task's branch changes 14 files with 220 insertions and 31 deletions
- **THEN** the Changes row reads "14 files" and the document "14 files changed, +220 −31"

### Requirement: Pull request document
For a task with a pull request, the Pull request document SHALL show the facts of the pull request card (see "Pull request beside the task") and then the comments of the pull request (see "Comments panel") headed "Comments on the pull request · <n>".

#### Scenario: Task with comments
- **WHEN** a task in revise with pull request #48 and 2 comments is opened on Pull request
- **THEN** the row reads "#48" and the document shows "Comments on the pull request · 2" with both comments

### Requirement: Cost and tokens document
The Cost and tokens document SHALL show one row per phase that has an agent session, in pipeline order, then a "Total" row, each with the phase label, the summed run time of its sessions ("<1 m", "23 m", "1 h 5 m"), the summed cost and its tokens (see "Tokens in the usage" and "Usage not yet known"). Its row in the list SHALL read the total cost, ending with "+" when a session has no cost yet. It SHALL be listed only while the task has a session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** the document lists "Planning" with "12 m" and "$4.23", "Building" with "1 h 5 m" and "$7.40", then "Total" with "1 h 17 m" and "$11.63", and the row reads "$11.63"

### Requirement: Sessions and logs document
The Sessions and logs document SHALL show what the factory does with the task now, the timeline, its gate rounds and "Open log" on each session, as the requirements below say. It SHALL always be listed.

#### Scenario: Task just added
- **WHEN** a task just added is opened on Sessions and logs
- **THEN** it lists one row, "Task added to the backlog."

### Requirement: Activity document
The Activity document SHALL list the task's whole activity (see `desktop-task-activity`) under its day headings, groups collapsed. It SHALL be listed while the task has an activity entry.

#### Scenario: Failed attempts
- **WHEN** the user selects Activity on a task whose last three building sessions exited with status 1
- **THEN** it shows the group "3 failed attempts in Building · …" collapsed, in the danger colour

### Requirement: Phase and status beside the task
Under the title, the side SHALL show the task's phase badge and its status: "● waiting on you · <elapsed since updated_at>" in amber when its need waits on the human; "● agent running · <elapsed since agent_started_at>" in green when an agent runs it (the time left out when unknown); "not started · added <when>" in the backlog ("added yesterday", "added 3 d ago"); and where the task stands, as the board's status line says it, in grey otherwise.

#### Scenario: Waiting on you
- **WHEN** a task blocked with a question for 18 minutes is opened
- **THEN** the side reads the phase badge and "● waiting on you · 18 m" in amber

#### Scenario: Backlog
- **WHEN** a backlog task added yesterday is opened
- **THEN** the side reads "Backlog" and "not started · added yesterday"

### Requirement: Pull request beside the task
For a task with a pull request, the side SHALL show a card "Pull request #<number>" with a badge "Open", "Merged" or "Closed" from its `pull_request_status`, each CI check as "✓ <name>", "✕ <name>" or "○ <name>" (passed, failed, pending or skipped), the review ("No review yet", "Approved", "Changes requested"), "branch up to date" or "branch behind its base", and "Open on GitHub ↗". Without a known status it SHALL show only the title and "Open on GitHub ↗". Without a pull request there SHALL be no card.

#### Scenario: Open with a failing check
- **WHEN** a task's pull request #48 is open, its checks `tests` passed and `ci green` failed, with no review and its branch up to date
- **THEN** the card reads "Pull request #48", "Open", "✓ tests", "✕ ci green", "No review yet" and "branch up to date"

### Requirement: Phases beside the task
The side SHALL show the list "Phases": backlog, planning, ready-to-build, building, verification and publishing, then review, revise and merging once the task entered them, then closed or cancelled when it is there; each with a dot in its phase's colour and its label. Each phase the task was in SHALL show the time it spent there, summed over each stay from the history (the current stay up to now), as whole days, hours and minutes with the zero parts left out ("1 d", "26 m", "1 h 12 m"), "<1 m" under a minute. The current phase SHALL be bold, with a halo, and `aria-current="step"`; phases not reached SHALL be greyed with no time.

#### Scenario: Back in planning
- **WHEN** a task spent 1 day in the backlog, 20 minutes in planning, 10 minutes in ready-to-build, was sent back and has been in planning again for 6 minutes
- **THEN** "Phases" reads Backlog "1 d", Planning "26 m" (current), Ready to build "10 m", then Building, Verification and Publishing greyed

#### Scenario: Merged
- **WHEN** a closed task went through review and merging
- **THEN** "Phases" lists Review and Merging with their times, then Closed as current, and no Revise

### Requirement: Cost beside the task
While the task has a session, the side SHALL show "Cost" with the total cost and "so far", ending with "+" when a session has no cost yet, and "Detail ▸", which selects Cost and tokens.

#### Scenario: Detail
- **WHEN** the user clicks "Detail ▸" beside a task that cost $38.32
- **THEN** the Cost and tokens document is selected

### Requirement: Actions beside the task
At the bottom of the side, "Actions" SHALL hold, in order: the route (see "Route beside the task"); "Open worktree in VS Code" when the task has a worktree; "Copy into a new task" on a cancelled task; then "Delete task" for a task in the backlog, "Cancel task" for any other task not closed or cancelled, or "Remove record" for a task closed or cancelled today (see "Cancel and remove").

#### Scenario: Task at work
- **WHEN** a building task with a worktree is opened
- **THEN** Actions offers "Open worktree in VS Code" and "Cancel task"

#### Scenario: Backlog
- **WHEN** a backlog task is opened
- **THEN** Actions offers only "Delete task"

### Requirement: Latest activity beside the task
The side SHALL show an "Activity" section with the latest 4 activity entries in their short form (see `desktop-task-activity`), each with its time, and "All activity ▸", which selects the Activity document. It SHALL be left out while the task has no activity entry.

#### Scenario: All activity
- **WHEN** the user clicks "All activity ▸" beside a task
- **THEN** the Activity document is selected

#### Scenario: Latest four
- **WHEN** a task has 6 activity entries
- **THEN** the side's Activity section lists the 4 newest

## MODIFIED Requirements

### Requirement: Task screen frame
The task screen's top bar SHALL show "‹ Board" back to the board, the project name, and on the right where the task stands among the ones waiting on the human (see "Walking through what waits"). The top bar SHALL NOT show the task's title: the side does. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on task number 12 titled "Due dates for todos"
- **THEN** the top bar reads "‹ Board" and the project, and the side's heading reads "#12 Due dates for todos"

#### Scenario: Status said once
- **WHEN** a task queued "2 of 2" for an agent, or one an agent is building, is opened
- **THEN** the top bar shows neither "Waiting for an agent: 2 of 2 in the queue", "Agent is building" nor "Waiting on you"

### Requirement: Walking through what waits
The top bar SHALL show "<i> of <n> waiting on you" when the task waits on the human, counting the project's waiting tasks in board order, followed by "Next ›", which opens the next waiting task after this one, wrapping to the first, shown only when another task waits. On a task that does not wait, "Next task ›" SHALL open the first waiting task, shown only when one waits.

#### Scenario: Wrap around
- **WHEN** the user presses "Next ›" from "4 of 4 waiting on you"
- **THEN** the first waiting task opens with "1 of 4 waiting on you"

#### Scenario: Only this task waits
- **WHEN** the task on screen is the only one of the project that waits on the human
- **THEN** the top bar reads "1 of 1 waiting on you" with no "Next ›"

#### Scenario: Task that does not wait
- **WHEN** a task an agent is building is opened and two tasks wait on the human
- **THEN** the top bar offers "Next task ›", which opens the first of them

#### Scenario: Nothing waits
- **WHEN** no task of the project waits on the human
- **THEN** neither "Next ›" nor "Next task ›" is shown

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

### Requirement: Checks panel
For a task whose need is blocked (blocked without questions, findings or a plan gap), the Needs you card SHALL be titled "<Phase> stopped: <reason>", add "The last attempt failed: <checks>." when known, and offer a Checks section that never runs by itself. "Run the checks now" SHALL ask the factory for the phase's gate checks, reading "Running the checks in the worktree…" while disabled; a failure SHALL be shown as a danger notice in the section.

#### Scenario: Run the checks
- **WHEN** the user clicks "Run the checks now"
- **THEN** each check is listed as Pass or Fail, the output of each failed check is shown, and the button becomes "Run checks again"

### Requirement: Answering a blocked task
For a task whose need is blocked (blocked without questions, findings or a plan gap), the Needs you card SHALL offer "Your answer", under the checks, with an optional comment and the primary "Answer and resume <phase>", which sends the comment as the answer.

#### Scenario: Resume
- **WHEN** the user answers a task blocked in building and the factory accepts
- **THEN** the board is shown with "Answer sent. An agent resumed building."

### Requirement: Task details beside the task
The side SHALL start with the task's "#<number>" (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";", as a level 1 heading with the full description as its tooltip; under it, small, its slug, followed by " · branch <branch>" only when the branch is named differently from the slug. The side SHALL NOT show the description: Your request does.

#### Scenario: Details
- **WHEN** a task with slug `add-due-dates` on branch `add-due-dates` is opened
- **THEN** the side reads its heading and "add-due-dates", with no "· branch add-due-dates"

#### Scenario: Branch named otherwise
- **WHEN** a task with slug `add-due-dates` on branch `feature/due-dates` is opened
- **THEN** the side reads "add-due-dates · branch feature/due-dates"

#### Scenario: Untitled task
- **WHEN** a task with no title, described "Add due dates to todos, and a filter:", is opened
- **THEN** the side's heading reads "Add due dates to todos, and a filter"

#### Scenario: Entry from another day
- **WHEN** the latest activity entry is from 3 December at 14:50 and today is 4 December
- **THEN** its time in the side's Activity section reads "3 Dec 14:50"

### Requirement: Approve feedback
The Needs you card's "Approve" SHALL be disabled and read "Approving…" while the factory is asked to approve the task, then stay disabled and read "Approved, merging soon" once the factory accepts, with the notice "Approved. The factory merges it at its next check of the pull request, within a minute.". A refused approval SHALL leave it enabled. It SHALL share what was approved with the board's "Approve and merge" (see `desktop-board-sections`).

#### Scenario: Approved on the board
- **WHEN** a task was approved with "Approve and merge" on the board and its task screen is opened before it merges
- **THEN** the card's button reads "Approved, merging soon" and is disabled

#### Scenario: Approve from the task screen
- **WHEN** the user clicks "Approve" on a task in review waiting for approval
- **THEN** the factory is asked to approve the task (`POST …/approve`); a refusal goes to the banner

### Requirement: Cancel and remove
The side's Actions SHALL offer "Cancel task" for any task not in the backlog, closed or cancelled; "Delete task" for a task in the backlog, which removes it; and "Remove record" for tasks closed or cancelled that are not archived. Deleting and removing SHALL need no confirmation, go back to the board on success and stay on the task with the refusal otherwise.

#### Scenario: Task in progress
- **WHEN** a building task is opened
- **THEN** "Cancel task" is offered, and neither "Delete task" nor "Remove record"

#### Scenario: Backlog task
- **WHEN** a backlog task is opened and the user clicks "Delete task"
- **THEN** the factory is asked to remove the task (`DELETE …/tasks/<slug>`) and the board is shown

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** only "Remove record" is offered

#### Scenario: Archived task
- **WHEN** a task cancelled last week is opened
- **THEN** neither "Cancel task", "Delete task" nor "Remove record" is offered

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
The Sessions and logs document SHALL list the task's timeline (see `task-timeline`) latest first, each entry with its time as "Times in the Logs tab" says it and a sentence: a history entry as its history sentence; a session as "<Phase> agent: <how it ended>, <duration>, <reported outcome>" with "Open log"; a run failure as "Could not run: <message>" in danger tone; a gate as "Checks passed" or "Checks failed: <failed names>". A failure to read it as a danger notice.

#### Scenario: Session that reported nothing
- **WHEN** a building session exited with status 1 after 75 seconds without reporting
- **THEN** its row reads "Building agent: the agent exited with status 1, 1m 15s, reported nothing" with "Open log"

#### Scenario: Task just added
- **WHEN** a task just added is opened on Sessions and logs
- **THEN** it lists one row, "Task added to the backlog."

### Requirement: Times in the Logs tab
Sessions and logs, the Checks document and the side's Activity section SHALL say a time as "HH:MM" (24-hour, en-GB) when it is today, "<day> <short month> HH:MM" when it is earlier this year, and "<day> <short month> <year> HH:MM" before that, with the full date and time to the second as the time's title.

#### Scenario: Yesterday
- **WHEN** today is 4 December 2026 and an entry is at 3 December 2026, 18:02
- **THEN** its time reads "3 Dec 18:02"

#### Scenario: Last year
- **WHEN** today is 4 December 2026 and an entry is at 28 November 2025, 09:15
- **THEN** its time reads "28 Nov 2025 09:15"

### Requirement: Task screen follows the agent
While an agent runs the task on screen, the screen SHALL read the task again every 5 seconds, on top of reading it whenever the factory changes, so its plan documents show what the agent writes as it writes it. When no agent runs it, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building the task on screen ticks a checkbox in `tasks.md`
- **THEN** within about 5 seconds the Tasks row's count and the Tasks document show it ticked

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

### Requirement: Route beside the task
For a task with a `route`, the side's Actions SHALL show a "Route" part first: "Merges alone" or "Needs a person", "(set by you)" when a person set it, the route's reasons as a list, and its complexity when reported ("Complexity: <level>"). It SHALL offer "Needs a person" when the route is `auto` and "Can merge alone" when it is `human`, each asking the factory to set the route (`POST …/route` with `{route}`), disabled while it asks; a refusal coded `human-route-required` SHALL be shown as a passing notice with its message, any other in the banner.

#### Scenario: Human route with reasons
- **WHEN** a task in review has route `human` for `touches migrations/0003_due.sql (migrations/**)` and complexity `medium`
- **THEN** the side's Actions read "Needs a person", that reason, "Complexity: medium", and offer "Can merge alone"

#### Scenario: Force a person
- **WHEN** the user clicks "Needs a person" on a task whose route is `auto`
- **THEN** the app posts `{"route": "human"}` to the task's `route`, and the route reads "Needs a person (set by you)" once the task updates

#### Scenario: Auto refused
- **WHEN** the user clicks "Can merge alone" and the factory refuses with `human-route-required` "the route stays human: touches migrations/0003_due.sql (migrations/**)"
- **THEN** that message is shown as a passing notice and no refusal banner appears

#### Scenario: No route yet
- **WHEN** a task in building is opened
- **THEN** the side shows no route

### Requirement: Archived task is read-only
A task whose view says `archived` SHALL open in the normal task screen with every document and detail, and without any control that moves or changes it: no button in the state card, no "Cancel task", "Delete task" or "Remove record", no route switch, no request editing, no image attach or removal. Links that only open something (the pull request, a log, a diagram, a file in VS Code) SHALL stay.

#### Scenario: Merged last week
- **WHEN** a task merged last week with a human route is opened from the Archive
- **THEN** its documents and its pull request card with "Open on GitHub ↗" are shown, and no button switches its route or removes it

#### Scenario: Closed today
- **WHEN** a task closed today is opened from Done today
- **THEN** "Remove record" is offered as before

## REMOVED Requirements

### Requirement: Main panel by need
**Reason**: The Overview's forms move into the state card.
**Migration**: See "State card by need" and "Needs you card".

### Requirement: Overview
**Reason**: The Overview tab is gone; where the task stands is the state card, its activity the side and the Activity document, its findings and comments their documents.
**Migration**: See "Card for every other need", "Findings document" and "Pull request document".

### Requirement: Plan viewer
**Reason**: The plan's files are the Proposal, Design, Specs and Tasks documents.
**Migration**: See "Plan documents" and "Tasks document".

### Requirement: Moves beside the task
**Reason**: The side's move box is replaced by the state card.
**Migration**: See "Needs you card", "Agent running card", "Not started card" and "Card for every other need".

### Requirement: Phase beside the task
**Reason**: The side's "Phase" section is replaced by the phase badge and status under the title.
**Migration**: See "Phase and status beside the task".

### Requirement: Time in the phase
**Reason**: "In this phase" is replaced by the status's elapsed time and the time of each phase.
**Migration**: See "Phase and status beside the task" and "Phases beside the task".

### Requirement: Usage beside the task
**Reason**: The usage table moves to its document; the side keeps the total.
**Migration**: See "Cost and tokens document" and "Cost beside the task".

### Requirement: Editing the description of a backlog task
**Reason**: The request is edited in place, saved by itself.
**Migration**: See "Editing the request in the backlog" and "Request saved by itself".

### Requirement: Images beside the task
**Reason**: The images are shown with the request.
**Migration**: See "Your request document".

### Requirement: Phase path
**Reason**: Replaced by the list "Phases" with the time spent in each.
**Migration**: See "Phases beside the task".

### Requirement: Task screen tabs
**Reason**: The tabs are replaced by the documents.
**Migration**: See "Documents".

### Requirement: Tab that opens
**Reason**: The tabs are replaced by the documents.
**Migration**: See "Document that opens".

### Requirement: Tab kept while the task updates
**Reason**: The tabs are replaced by the documents.
**Migration**: See "Document kept while the task updates".

### Requirement: Tabs for keyboard and screen readers
**Reason**: There is no tab list any more; the documents are a list of buttons, each reachable with Tab.
**Migration**: See "Documents".

### Requirement: Plan tab
**Reason**: The plan's files are documents.
**Migration**: See "Plan documents".

### Requirement: Questions tab
**Reason**: Replaced by the Questions document.
**Migration**: See "Questions document".

### Requirement: Activity tab
**Reason**: Replaced by the Activity document.
**Migration**: See "Activity document".

### Requirement: Activity beside the task
**Reason**: The side lists 4 entries with "All activity ▸", which selects the Activity document.
**Migration**: See "Latest activity beside the task".
