# desktop-board Specification

## Purpose
The board view of the factory's front end (the same React app runs in the desktop window and as the web board the server serves): one project's tasks by phase, what waits on the human, the project menu, the empty project, the new task and cancelled tasks dialogs, and the moves offered from the board. The factory's own rules (which moves are legal, slug derivation) are in `task-lifecycle`; this spec covers only how the board presents and invokes them.

## Requirements

### Requirement: Project on screen
The board SHALL show one project at a time. Before any project is selected it SHALL show the first project the factory lists; a selected project that is no longer listed SHALL fall back to the first one.

#### Scenario: First project shown
- **WHEN** the board loads with projects `todo-cli`, `yarrtube`
- **THEN** the board of `todo-cli` is shown

### Requirement: No board to show
In place of the board the app SHALL show "Loading…" while loading, "Could not load the board: <message>" when the board cannot be read, and "The factory is not set up for any repository yet. Run `factory init` in one." when the factory lists no project; the last two SHALL offer a Settings button.

#### Scenario: Server unreachable
- **WHEN** the board cannot be read
- **THEN** "Could not load the board: <message>" is shown with a Settings button that opens the settings dialog

#### Scenario: No project
- **WHEN** the factory lists no project
- **THEN** the app tells the user to run `factory init` in a repository, with a Settings button

### Requirement: Top bar
The board's top bar SHALL show, from left to right: the project menu; a thin vertical divider; a navigation region (`nav`) holding "Board" and "Archive" as a segmented control (a light grey track, the current tab white with a small shadow and `aria-current="page"`; on the board "Board" is current); a spacer; a "Settings" icon button; and the "+ New task" primary button. The "Board" tab SHALL carry a small amber badge with the number of tasks in Needs you for the project on screen (see `desktop-board-sections`), and no badge when that number is 0. The "Settings" button SHALL be a 32px square bordered button showing "⚙" with the accessible name "Settings". The top bar SHALL NOT show a counts sentence ("<n> need you · <n> agents running · …"), the brand "Factory", a Queue button, the agents at work, a count or a link for cancelled tasks, nor the Claude usage (the sidebar shows it, see `desktop-claude-usage`). The project menu's list SHALL open aligned to the left edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's left edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its left edge, and lies wholly inside the viewport

#### Scenario: Needs you badge
- **WHEN** the project on screen has 3 tasks in Needs you
- **THEN** the "Board" tab shows the badge "3" and is marked as the current page

#### Scenario: Nothing needs you
- **WHEN** the project on screen has no task in Needs you
- **THEN** the "Board" tab shows no badge

#### Scenario: Counts
- **WHEN** the project has tasks in Needs you, Running, Pull requests, Queue and Done recently
- **THEN** the top bar shows no "need you", "agents running", "pull requests open", "queued" or "done recently" text

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but no agent is at work in any project
- **THEN** the top bar shows no "0 agents running" and no "No agent at work"

#### Scenario: Layout
- **WHEN** the board of a project is shown, an agent is at work and the Claude usage is known
- **THEN** the top bar has no "Factory" brand, no Queue button, no "Agents at work" list and no "Claude usage", and shows the project menu, the "Board" and "Archive" tabs, "Settings" and "+ New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue, one of them of the project on screen
- **THEN** the top bar shows no Queue button

#### Scenario: Top bar actions
- **WHEN** the user clicks "Archive", "Settings" or "+ New task"
- **THEN** the Archive screen (see `desktop-archive`), the settings dialog or the new task dialog opens

### Requirement: Project could not be read
When the factory reports an error for the project on screen, the board SHALL show "Could not read this project: <error>" above its content.

#### Scenario: Project error
- **WHEN** the project on screen carries an error
- **THEN** a danger notice "Could not read this project: <error>" is shown

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; blocked with a `plan_gap` → plan-gap; other blocked → blocked; backlog → start; ready-to-build → plan; review waiting for `approval` → approve; review → review; merging → merging; else agent if an agent is running, not-ready if its project is not ready, and otherwise from the scheduler's queue entry for the task (see `scheduler`): agent-idle if it has a problem, paused if it is paused, limited if the scheduler's `usage_limit_resets_at` is set, queued if it is there, agent-idle if it is not there or the scheduler's status cannot be read. A task SHALL count as waiting on the human when its need is questions, findings, plan-gap, blocked, plan, approve, not-ready or agent-idle. A task without `plan_gap` (as from a server older than the field) SHALL be read as having none, and one without `waiting_for` as waiting for nothing.

#### Scenario: Blocked with questions
- **WHEN** a task is blocked and has 2 open questions and findings to decide
- **THEN** its need is questions

#### Scenario: Blocked by a plan gap
- **WHEN** a planning task is blocked, has no open questions and its `plan_gap` is `{ "from": "building", "reason": R }`
- **THEN** its need is plan-gap and it waits on the human

#### Scenario: Agent's move with no agent
- **WHEN** a building task is not blocked, no agent runs for it, its project is ready and the scheduler does not list it
- **THEN** it waits on the human (agent-idle)

#### Scenario: Agent's move in a project that is not ready
- **WHEN** a planning task is not blocked, no agent runs for it and its project is not ready
- **THEN** its need is not-ready and it waits on the human

#### Scenario: Backlog is not waiting
- **WHEN** a task is in the backlog
- **THEN** it is not counted as waiting on the human

#### Scenario: Queued for an agent
- **WHEN** a building task is not blocked, no agent runs for it, and it is second of three in the scheduler's queue with no problem, not paused
- **THEN** its need is queued and it does not wait on the human

#### Scenario: Paused
- **WHEN** a building task's queue entry is paused
- **THEN** its need is paused and it does not wait on the human

#### Scenario: Waiting for the usage limit
- **WHEN** a building task is in the scheduler's queue with no problem, not paused, and the scheduler's `usage_limit_resets_at` is set
- **THEN** its need is limited and it does not wait on the human

#### Scenario: In review
- **WHEN** a task in review waits for `checks`
- **THEN** its need is review and it does not wait on the human

#### Scenario: Waiting for an approval
- **WHEN** a task in review waits for `approval`
- **THEN** its need is approve and it waits on the human

#### Scenario: Revise agent at work
- **WHEN** an agent runs a task in revise
- **THEN** its need is agent

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need. When the task's phase time is known, the line SHALL end with " · <phase time>", the phase time being the task's `phase_clock` `seconds` plus, while its `since` is set, the time since `since`. A task blocked on a human therefore shows a time that does not move until a human answers. The line SHALL be in the human's tone for a need that waits on the human, in the agent's tone (blue) only for an agent at work, and in the neutral tone otherwise, a queued task included.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, plan-gap, blocked, plan, agent, not-ready, agent-idle, queued, paused, approve, merging or start, and its phase time is not known
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: decide how the plan changes", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request|revising the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Waiting on you: approve the pull request", "Merging the pull request", "Not started"

#### Scenario: Review status lines
- **WHEN** a task's need is review and it waits for `checks`, for `mergeability`, or for nothing named
- **THEN** its status reads "In review: waiting for CI", "In review: waiting for GitHub to check for conflicts" or "In review: the factory watches the pull request", in the neutral tone

#### Scenario: Queued in the neutral tone
- **WHEN** a building task is second of two in the scheduler's queue and no agent runs for it
- **THEN** its status "Waiting for an agent: 2 of 2 in the queue" is in the neutral tone, not the agent's blue

#### Scenario: Waiting for the usage limit
- **WHEN** a task's need is limited, the scheduler's `usage_limit_resets_at` is today at 19:30 local time, and its phase time is not known
- **THEN** its status reads "Waiting: the Claude usage limit resets at 19:30" (the reset time as the app's clock times say it: "3 Dec 19:30" on another day), in neutral tone

#### Scenario: Idle with a problem
- **WHEN** a task's need is agent-idle and it has a `problem` P
- **THEN** its status reads "Waiting on you: P"

#### Scenario: Agent at work for a while
- **WHEN** an agent builds a task whose `phase_clock` is `{ "seconds": 600, "since": <55 minutes ago> }`
- **THEN** its status reads "Agent is building · 1 h 5 m"

#### Scenario: Phase time stopped while waiting on you
- **WHEN** a verification task waits on 2 findings and its `phase_clock` is `{ "seconds": 2400, "since": null }`
- **THEN** its status reads "Waiting on you: 2 findings to decide · 40 m", whatever the time

### Requirement: Relative times
The app SHALL say a past time as "just now" under a minute, "<n> m ago" under an hour, "<n> h ago" under a day, and otherwise "<day> <short month>" (en-GB), refreshing every 30 seconds.

#### Scenario: Minutes
- **WHEN** a building task gave up 20 minutes ago
- **THEN** its Needs you card says "gave up 20 m ago"

#### Scenario: Hours
- **WHEN** a backlog task was added 3 hours and 10 minutes ago
- **THEN** its card says "Added 3 h ago"

#### Scenario: Days
- **WHEN** a backlog task was added two days ago on 28 November
- **THEN** its card says "Added 28 Nov"

### Requirement: Project menu
The project menu's button SHALL show, with no border at rest, a small square mark holding the current project's first letter, the project's name and "▾"; the mark is decoration, so the button's accessible name starts with the project's name. When opened, the menu SHALL list every project as a radio item (the current one checked) with a summary: "<n> waiting on you" (emphasised) when tasks wait on the human, else "<n> open task(s)" counting tasks not closed or cancelled, else "No open tasks". Selecting a project SHALL close the menu and show its board, also from a task screen. The menu SHALL close on Escape, a click outside, or a second click of its button, and stay open on a click inside.

#### Scenario: Mark
- **WHEN** the board of project `factory` is shown
- **THEN** the project menu's button shows the mark "f", then "factory" and "▾"

#### Scenario: Summaries
- **WHEN** the menu is opened over projects with 4 waiting, 0 open and 1 open backlog task
- **THEN** they read "4 waiting on you", "No open tasks" and "1 open task"

#### Scenario: Switch from a task
- **WHEN** the user picks another project while on a task screen
- **THEN** the other project's board is shown

### Requirement: Empty project
A project with no task at all SHALL show "No tasks in <project> yet", a short explanation, an "Add the first task" button opening the new task dialog, and who moves a task in each phase, instead of the strip and columns. A project whose only tasks are cancelled SHALL show its columns.

#### Scenario: Who moves
- **WHEN** an empty project is shown
- **THEN** it lists Backlog "You", Planning "Agent, asks you", Ready to build "You approve", Building, Verification, Publishing and Revise "Agent", Review "The factory watches; you approve when it needs a person", Merging "The factory", Closed "Done"

#### Scenario: First task
- **WHEN** the user clicks "Add the first task"
- **THEN** the new task dialog opens

#### Scenario: Only cancelled tasks
- **WHEN** a project's only task is cancelled
- **THEN** the board shows the columns with that task in Closed, not "No tasks in <project> yet"

### Requirement: New task dialog
The "New task" dialog SHALL ask "What do you want?" and SHALL NOT ask for a short name: the factory always derives the task's name from the description the dialog adds it with, which leaves out the description's image references (see "Images on a new task"). "Add to backlog" and "Add and start planning" SHALL be disabled while the description is blank or while adding; the latter SHALL add, then plan the task. When the factory refuses the add because the derived name is taken (code `already-exists`, message `task '<slug>' already exists`), the dialog SHALL add the task again under `<slug>-2`, then `<slug>-3`, and so on up to `<slug>-20`, until the factory takes it, `<slug>` being the name the factory's first refusal names, shortened by whole words from its end when needed so the name with its suffix is at most 50 characters; the person SHALL NOT see those refusals. On success the dialog SHALL close; any other refusal, or the twentieth taken name, SHALL be shown in the dialog, which stays open. ⌘↵ on macOS, Ctrl+↵ elsewhere, SHALL do what "Add and start planning" does, and nothing while it is disabled; the footer SHALL say "⌘↵ adds and plans" on macOS and "Ctrl+↵ adds and plans" elsewhere. When the add succeeds but planning is refused, the dialog SHALL switch to an added state: it says "Added to the backlog as <slug>. Planning did not start.", its description can no longer be edited and takes no image, it offers "Close" and "Start planning" in place of "Cancel" and the add buttons, and "Start planning" (also what ⌘↵ or Ctrl+↵ does in the dialog then) SHALL only ask the factory to plan that task, being disabled while it asks, closing the dialog when it goes through and showing a refusal in the dialog otherwise.

#### Scenario: Description required
- **WHEN** the description is blank
- **THEN** both add buttons are disabled, and ⌘↵ or Ctrl+↵ adds nothing

#### Scenario: No short name
- **WHEN** the person opens the New task dialog
- **THEN** it has no "Short name" field, and its footer says "⌘↵ adds and plans" on macOS or "Ctrl+↵ adds and plans" elsewhere

#### Scenario: Name taken
- **WHEN** `add-due-dates` exists and the person adds a task described "Add due dates" (derived name `add-due-dates`)
- **THEN** the dialog closes and the task is in the backlog as `add-due-dates-2`, with no refusal shown

#### Scenario: Next names taken too
- **WHEN** `add-due-dates` and `add-due-dates-2` exist and the person adds a task described "Add due dates"
- **THEN** the task is added as `add-due-dates-3`

#### Scenario: Long name taken
- **WHEN** the derived name is 50 characters long and taken
- **THEN** the task is added under that name with its last word dropped (more if needed) and `-2` appended, at most 50 characters

#### Scenario: Other refusal
- **WHEN** the factory refuses the add with anything but a taken name
- **THEN** the refusal is shown in the dialog, which stays open, and the add is not tried again

#### Scenario: Add and plan from the keyboard
- **WHEN** the person types a description and presses ⌘↵ on macOS (Ctrl+↵ elsewhere)
- **THEN** the task is added and planning starts, as with "Add and start planning"

#### Scenario: Planning refused after add
- **WHEN** the add succeeds and planning is refused
- **THEN** the refusal is shown in the dialog, the dialog says "Added to the backlog as <slug>. Planning did not start." and offers "Start planning" and "Close" but no add button, and the task stays in the backlog

#### Scenario: Planning started again from the dialog
- **WHEN** planning was refused after the add and the user clicks "Start planning" once the factory accepts it
- **THEN** the factory is asked only to plan the task already added, the dialog closes and the task moves to Planning

#### Scenario: Enter after the refusal
- **WHEN** planning was refused after the add and the user presses ⌘↵ (Ctrl+↵ off macOS) in the dialog
- **THEN** the factory is asked only to plan the task already added, never to add it again

#### Scenario: Start planning is busy
- **WHEN** the user clicks "Start planning" in the added state
- **THEN** "Start planning" is disabled until the factory answers, so a double click asks once

#### Scenario: Planning refused again
- **WHEN** planning was refused after the add and "Start planning" is refused again
- **THEN** the dialog stays in its added state showing the new refusal

#### Scenario: Closed after the refusal
- **WHEN** planning was refused after the add and the user clicks "Close"
- **THEN** the dialog closes and the task stays in the backlog

### Requirement: Project not ready notice
When the project on screen is not ready (see `project-readiness`), the board SHALL show, above the sections or above the empty project, a warning "This project is not ready: nothing can start in it until it is." followed by one item per entry of its `missing`, in order. A ready project SHALL show no such notice. The notice SHALL follow the board as it is read again.

#### Scenario: Fresh project
- **WHEN** the board shows `yarrtube`, just initialised, with no tasks
- **THEN** the notice lists the 4 undeclared playbooks above "No tasks in yarrtube yet"

#### Scenario: Fixed
- **WHEN** the project becomes ready and the factory sends `changed` for it
- **THEN** the notice disappears without the user doing anything

### Requirement: Elapsed time
The app SHALL say for how long something has lasted as "<1 m" under a minute, "<n> m" under an hour and "<h> h <m> m" otherwise, minutes not padded, refreshed every 30 seconds. A time that is not known SHALL be left out of the text that would say it. A phase time is not known when `phase_clock` is null, missing from the task's JSON (a factory server older than the field) or its `since` is not a valid time; an agent's start is not known when `agent_started_at` is null, missing or not a valid time. The app SHALL never show "NaN".

#### Scenario: Over an hour
- **WHEN** an agent started 1 hour and 5 minutes ago
- **THEN** its elapsed time reads "1 h 5 m"

#### Scenario: Under a minute
- **WHEN** an agent started 20 seconds ago
- **THEN** its elapsed time reads "<1 m"

#### Scenario: Start not known
- **WHEN** an agent runs a building task whose `agent_started_at` is null
- **THEN** its Agent running card on the task screen reads "Building agent running" with no time

#### Scenario: Server older than the phase clock
- **WHEN** an agent runs a building task and the factory's task JSON has neither `phase_clock` nor `agent_started_at`
- **THEN** its Running card shows no time and Sessions and logs starts with "An agent is at work."

#### Scenario: Not a valid time
- **WHEN** an agent runs a building task whose `phase_clock.since` and `agent_started_at` are "not a time"
- **THEN** its Running card shows no time and the scheduler line of Sessions and logs reads "An agent is at work."

### Requirement: Board follows a build
While any task of the board is in building with an agent running, the app SHALL read the board again every 5 seconds, on top of reading it whenever the factory changes, so build progress moves without the factory sending an event. When no agent builds, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building a task with plan progress 1 of 3 ticks one more checkbox in its `tasks.md`
- **THEN** within about 5 seconds its Running card reads "2/3 tasks", without a reload

#### Scenario: Nothing building
- **WHEN** no agent builds any task
- **THEN** the board is read only when the factory changes

### Requirement: Picking images
Where a form takes images, the person SHALL be able to paste images into its text box, drop image files on it, or choose files with "Add images". Each image taken SHALL be shown under the text box as a thumbnail named by its file name, with "Remove <name>" to drop it before sending. A file that is not a PNG, JPEG, GIF or WebP image, or is over 10 MiB, SHALL NOT be taken, and the form SHALL say why. Pasted text SHALL be left to the text box. In the New task dialog an image taken SHALL also be written into the text (see "Images on a new task"); in every other form the text SHALL be left unchanged.

#### Scenario: Pick two screenshots
- **WHEN** the person chooses `bug.png` and `mockup.jpg` with "Add images"
- **THEN** both are shown as thumbnails, each with its "Remove" button

#### Scenario: Paste a screenshot
- **WHEN** the person pastes an image copied to the clipboard into the text box of a form other than the New task dialog
- **THEN** it is shown as a thumbnail, and the text box's text is unchanged

#### Scenario: Not an image
- **WHEN** the person drops `notes.pdf`
- **THEN** it is not taken and the form says "notes.pdf is not a PNG, JPEG, GIF or WebP image"

#### Scenario: Image too large
- **WHEN** the person picks `huge.png` of 11 MiB
- **THEN** it is not taken and the form says "huge.png is over 10 MiB"

#### Scenario: Remove before sending
- **WHEN** the person clicks "Remove bug.png"
- **THEN** `bug.png` is no longer shown and is not sent

### Requirement: Images on a new task
The New task dialog SHALL take images on its description (see "Picking images") and write each one into the description where the cursor is (at the end when the text box was never focused), as `![<stem>](<name>)` on a line of its own, the cursor left after it; several images taken at once SHALL get one line each, in the order given. `<name>` SHALL be the file's name made safe and unique in the dialog: lowercased, every run of characters other than `a-z` and `0-9` turned into one `-`, no leading or trailing `-`, at most 40 characters, `image` when nothing is left; then `.png`, `.jpg`, `.gif` or `.webp` by its media type; and, when an image already in the dialog has that name, `-2`, `-3`, … before the extension. `<stem>` SHALL be the name without its extension. The thumbnails SHALL show only the images the description references, in the order of their first reference, each named by `<name>`; "Remove <name>" SHALL drop the image and take out of the text every reference to it, and any line it leaves blank. An image whose every reference was deleted from the text SHALL NOT be shown or attached; writing its reference again SHALL bring it back. The dialog's hint SHALL read "Paste (⌘V) or drop a screenshot: it goes in where your cursor is. Removing one here also takes it out of the text." (Ctrl+V off macOS).

Adding SHALL add the task with the description without its references to the dialog's images, and without the lines that leaves blank, so that the task's name comes from its words; when nothing else is left, it SHALL add it with the whole description. It SHALL then attach each referenced image once, in the order of its first reference, then, when at least one image was attached, edit the task's description to the whole description, each reference `(<name>)` naming the attachment the factory stored for it (`(01-screenshot.png)`), the alt text kept, then, for "Add and start planning", plan it. When the add succeeds but an image is refused, the dialog SHALL show the refusal and switch to its added state saying "Added to the backlog as <slug>. Not every image was attached.", without editing the description (which keeps no image reference) or planning, offering "Close" and "Start planning" as after a refused planning. When the images are attached but the edit is refused, the dialog SHALL show the refusal and switch to its added state saying "Added to the backlog as <slug>. Its description does not point at its images.", without planning, offering "Close" and "Start planning" as after a refused planning.

#### Scenario: Paste a screenshot at the cursor
- **WHEN** the description reads "See the board:" followed by a new line, the cursor is at its end, and the person pastes a clipboard image `image.png`
- **THEN** the description reads "See the board:\n![image](image.png)\n" and `image.png` is shown as a thumbnail

#### Scenario: Two images with the same name
- **WHEN** the person pastes a clipboard `image.png` twice
- **THEN** the description references `image.png` and `image-2.png`, and both are shown as thumbnails

#### Scenario: Unsafe file name
- **WHEN** the person drops `My Mockup (v2).JPEG` of type `image/jpeg`
- **THEN** the description gains `![my-mockup-v2](my-mockup-v2.jpg)`

#### Scenario: Add images before typing
- **WHEN** the person opens the dialog, types nothing in the text box and chooses `bug.png` with "Add images"
- **THEN** the description ends with `![bug](bug.png)`

#### Scenario: Remove an image from the strip
- **WHEN** the description references `bug.png` on its own line and the person clicks "Remove bug.png"
- **THEN** the reference and its line are gone from the description and `bug.png` is no longer shown

#### Scenario: Reference deleted from the text
- **WHEN** the person deletes the text `![bug](bug.png)` and adds the task
- **THEN** `bug.png` is no longer shown and is not attached

#### Scenario: Add with images
- **WHEN** the person describes a task, adds `bug.png` and `mockup.png`, moves `![mockup](mockup.png)` above `![bug](bug.png)` and clicks "Add to backlog"
- **THEN** `mockup.png` is attached first as `01-mockup.png`, then `bug.png` as `02-bug.png`, the stored description references `(01-mockup.png)` and `(02-bug.png)`, and the dialog closes

#### Scenario: Add without images
- **WHEN** the person adds a task with no image referenced
- **THEN** the task is added, nothing is attached and its description is not edited

#### Scenario: Name from the words, not the images
- **WHEN** the description reads "See the board:" followed by a pasted `image.png`, and the person clicks "Add to backlog"
- **THEN** the task is added as `see-board`, not a name with `image` or `png` in it, and its stored description is "See the board:" followed by `![image](01-image.png)`

#### Scenario: Description with only images
- **WHEN** the description is only a pasted `image.png` and the person adds it
- **THEN** the task is added with the whole description, so its name is derived from the reference's words, and `image.png` is attached as `01-image.png`

#### Scenario: Image refused after the add
- **WHEN** the add succeeds and the factory refuses an image
- **THEN** the refusal is shown, the dialog says "Added to the backlog as <slug>. Not every image was attached.", the description stays as added, without image references, planning is not started, and "Start planning" only plans the task added

#### Scenario: Edit refused after the images
- **WHEN** the images are attached and the factory refuses the description's edit
- **THEN** the refusal is shown, the dialog says "Added to the backlog as <slug>. Its description does not point at its images.", planning is not started, and "Start planning" only plans the task added

### Requirement: Board follows the scheduler while agents work
While the scheduler's status lists any task at work, the app SHALL read the scheduler's status again every 5 seconds, on top of reading it whenever the factory changes, so the Claude usage moves while agents work. When none is at work, it SHALL stop reading it on a timer.

#### Scenario: Usage moves during a session
- **WHEN** an agent at work prints a usage event raising the five-hour usage from 42% to 43%
- **THEN** within about 5 seconds the Claude usage widget's "5-hour window" row reads 43%, without the factory sending an event

#### Scenario: Nobody at work
- **WHEN** the scheduler's status lists no task at work
- **THEN** the scheduler's status is read only when the factory changes

### Requirement: Live tail on running cards
A Running card (see `desktop-board-sections`) whose `current_log` is known SHALL follow that log from its last 50 lines and show, in its dark log box, the last 5 tool calls or messages of the agent, one line each (a tool call as its tool's name and what it works on, a message as its first line), cut to the card's width, the last one followed by a blinking cursor. The card SHALL stop following when it leaves the board, when the agent stops running, or when `current_log` changes, and then follow the new log. A card whose log cannot be followed SHALL show no tail and no error.

#### Scenario: Agent at work
- **WHEN** the agent planning `add-due-dates` has written calls to Read `src/todo.rs` and Bash `cargo test`
- **THEN** its card in Running shows "Read src/todo.rs" then "Bash cargo test" with the cursor after the last

#### Scenario: Agent done
- **WHEN** the agent stops running on the task
- **THEN** the task leaves Running and no live tail is shown for it

### Requirement: Board layout
Under the top bar the board SHALL show the sections (see `desktop-board-sections`) on the left and a sidebar on the right holding the Claude usage widget (see `desktop-claude-usage`) above the Activity column (see `desktop-board-activity`). The project error notice and the not-ready notice SHALL be above the sections. A project with no task SHALL show the empty project in place of the sections and the sidebar.

#### Scenario: Wide window
- **WHEN** the board of a project with tasks is shown in a window 1440 px wide
- **THEN** the sections fill the left and the sidebar, 400 px wide, is on the right with "Claude usage" above "Activity"

### Requirement: App look
Every screen SHALL use one look: the Inter font shipped with the app, the colours, radii, spacing and type sizes of the board's design, an amber for what needs the human, a red for failures, a green for agents running and one colour pair per phase, each phase's pair its own: Backlog and Closed SHALL each have a coloured pair, different from each other and from Cancelled, which stays gray. Task titles in lists and cards SHALL be in regular weight; section headers stay bold. Text SHALL have a contrast of at least 4.5:1 with its background, and every icon-only button an accessible name.

#### Scenario: Font
- **WHEN** the app is opened on a machine without Inter installed
- **THEN** its text is drawn in Inter

#### Scenario: Contrast
- **WHEN** the board shows a muted hint, a phase badge or a Needs you card's line
- **THEN** each text has a contrast of at least 4.5:1 with its background

#### Scenario: Status chips
- **WHEN** the board shows a Backlog, a Closed and a Cancelled badge
- **THEN** the three have different background colours, none of Backlog and Closed the gray of Cancelled

#### Scenario: Regular titles
- **WHEN** the board shows a task row in any section
- **THEN** its title is in regular weight and the section's header in bold

### Requirement: Text links
Every text link of the board, the task screen and the Archive (pull request links of the task screen and the Archive, "Full log", "See what failed", "Review plan", "Earlier activity ▸", "Whole queue", …) SHALL look the same: the link colour, 12px, regular weight, no underline until hovered, the same spacing. A link that cancels or removes something SHALL be in the failure red instead. The board's top bar tabs, its Settings button and its pull request buttons are not text links.

#### Scenario: Danger link
- **WHEN** the task screen shows "Cancel task"
- **THEN** it is in the failure red, 12px, regular weight and not underlined until hovered

#### Scenario: Pull request link
- **WHEN** the Archive shows "PR #53 ↗"
- **THEN** it is in the link colour, 12px, regular weight and not underlined, and is underlined while hovered

#### Scenario: Links alike
- **WHEN** the board shows "Full log" on a Running card, "Earlier activity ▸" under Activity and "Whole queue" in the Queue header
- **THEN** each has the same colour, size, weight and underline

### Requirement: Design tokens only
Outside the design library, every colour, type size, font weight, radius, shadow and spacing the app draws SHALL come from the design library's tokens. Spacing of 1 or 2 px (hairline offsets) MAY stay as it is.

#### Scenario: A new rule
- **WHEN** a style outside the design library sets a colour, a font size, a weight, a radius, a shadow or a padding, margin or gap above 2 px by value
- **THEN** the desktop app's tests fail and name the rule

### Requirement: Markdown preview in the New task dialog
The New task dialog's description SHALL be written in markdown. Above its text box it SHALL show the tabs "Write" and "Preview" and the label "Markdown". "Write" SHALL show the text box. "Preview" SHALL show the description drawn as GitHub-flavoured markdown, as the plan viewer draws a plan, each reference to an image of the dialog drawn as that image, in place, and SHALL say "Nothing to preview" when the description is blank. The thumbnails and "Add images" SHALL stay under both tabs; an image added from "Preview" SHALL be written where the cursor last was.

#### Scenario: Preview
- **WHEN** the description reads "## Why\nSee:\n![board](board.png)" with `board.png` in the dialog, and the person clicks "Preview"
- **THEN** "Why" is shown as a heading, followed by "See:" and the image `board.png` drawn in place, and the toolbar is disabled

#### Scenario: Nothing to preview
- **WHEN** the description is blank and the person clicks "Preview"
- **THEN** the preview says "Nothing to preview"

### Requirement: Markdown toolbar in the New task dialog
Above its text box the New task dialog SHALL show a toolbar with the buttons "Heading", "Bold", "Italic", "List", "Code" and "Link", each acting on the text box's selection and leaving the cursor or selection on the text it acted on. With nothing selected, "Bold", "Italic" and "Code" SHALL insert their markers with the cursor between them, and "Link" SHALL insert `[](url)` with the cursor between the brackets. The toolbar SHALL be disabled under "Preview" and in the dialog's added state.

#### Scenario: Bold a word
- **WHEN** the description reads "Make it fast" with "fast" selected and the person clicks "Bold"
- **THEN** it reads "Make it **fast**" with "fast" still selected

#### Scenario: Italic with nothing selected
- **WHEN** the cursor is at the end of "Make it " and the person clicks "Italic"
- **THEN** the description reads "Make it __" with the cursor between the two `_`

#### Scenario: Heading
- **WHEN** the cursor is in the line "Why" and the person clicks "Heading"
- **THEN** the line reads "## Why"

#### Scenario: List
- **WHEN** the lines "one" and "two" are selected and the person clicks "List"
- **THEN** they read "- one" and "- two"

#### Scenario: Code in a line
- **WHEN** "cargo test" is selected within a line and the person clicks "Code"
- **THEN** it reads "`cargo test`"

#### Scenario: Code over several lines
- **WHEN** two lines are selected and the person clicks "Code"
- **THEN** they are between a line ```` ``` ```` before and one after

#### Scenario: Link
- **WHEN** "the design" is selected and the person clicks "Link"
- **THEN** the text reads "[the design](url)" with `url` selected

#### Scenario: Link with nothing selected
- **WHEN** nothing is selected and the person clicks "Link"
- **THEN** `[](url)` is inserted with the cursor between the brackets

### Requirement: Auto build in the New task dialog
The New task dialog SHALL have a checkbox "Auto build", unchecked whenever the dialog opens (a copied task's dialog included), with the hint "Once the plan is ready, building starts without your approval." Both "Add to backlog" and "Add and start planning" (and ⌘↵ or Ctrl+↵) SHALL add the task with `auto_build` set to whether it is checked. It SHALL be disabled while adding and in the dialog's added state.

#### Scenario: Unchecked by default
- **WHEN** the person opens the New task dialog
- **THEN** it shows the "Auto build" checkbox unchecked, with its hint

#### Scenario: Add and plan with auto build
- **WHEN** the person describes a task, checks "Auto build" and clicks "Add and start planning"
- **THEN** the factory is asked to add the task with `auto_build` true, then to plan it, and the dialog closes

#### Scenario: Add to backlog with auto build
- **WHEN** the person describes a task, checks "Auto build" and clicks "Add to backlog"
- **THEN** the factory is asked to add the task with `auto_build` true, and not to plan it

#### Scenario: Add without auto build
- **WHEN** the person describes a task and clicks "Add and start planning" without checking "Auto build"
- **THEN** the factory is asked to add the task with `auto_build` false

#### Scenario: Locked after a refused planning
- **WHEN** the add succeeded with "Auto build" checked and planning was refused
- **THEN** the dialog's added state shows "Auto build" checked and disabled
