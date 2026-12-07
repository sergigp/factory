# desktop-shell Specification

## Purpose
What surrounds the board and task screens in the factory's front end: where it runs (desktop window, web board served by the server, development server, in-memory fake), which server it talks to and the settings kept on this machine, how refusals, errors and passing notices appear, dialogs, live updates, opening links and editors outside the app, and the desktop app's system notifications for tasks that start waiting. The HTTP routes and event stream themselves are in `http-api` and `live-events`; serving the page is in `server-runtime`.

## Requirements

### Requirement: Where the page comes from
The front end SHALL count as served by the server only when it runs in a browser on a page with an origin, outside the desktop window, not under the development server, and built without `VITE_FACTORY_SERVER`. Served by the server, it SHALL talk to the page's origin and ignore any saved server address. Otherwise it SHALL talk to the saved server address, or by default to `VITE_FACTORY_SERVER` when built with it, else `http://127.0.0.1:7777`.

#### Scenario: Web board
- **WHEN** the page is opened from the factory server in a browser
- **THEN** the app talks to that origin, whatever address was saved

#### Scenario: Desktop window
- **WHEN** the app runs in the desktop window with no saved address
- **THEN** it talks to `http://127.0.0.1:7777`

### Requirement: Server address form
A server address SHALL have trailing slashes removed, and one written without a scheme (e.g. `lab:7777`) SHALL be taken as `http://`.

#### Scenario: No scheme
- **WHEN** the saved address is `lab:7777/`
- **THEN** the app talks to `http://lab:7777`

### Requirement: Settings kept on this machine
The app SHALL keep its settings in the browser's local storage under `factory.settings` as JSON with `serverAddress` and `sshHost`. Values SHALL be trimmed; blank values SHALL be stored as unset (the default). Unreadable settings SHALL read as all unset.

#### Scenario: Emptied setting
- **WHEN** the user saves an empty server address
- **THEN** the app goes back to the default server

#### Scenario: Corrupt storage
- **WHEN** the stored value is not valid JSON
- **THEN** both settings read as unset

### Requirement: Settings dialog
The "Settings" dialog SHALL ask for "Factory server" (the default address as placeholder) only when the page is not served by the server, and always for the optional "SSH host of the server's machine". "Save and reload" SHALL save and reload the app, which then talks to the server it names; "Cancel" SHALL close without saving. Settings SHALL be reachable from the board and from the screens shown when no board can be shown.

#### Scenario: Served page settings
- **WHEN** the settings open on the web board
- **THEN** no server field is shown, the dialog says "This page comes from the factory server at <origin> and talks to it: there is no server to set." and the SSH host field is shown

#### Scenario: Save
- **WHEN** the user saves a new server address in the desktop app
- **THEN** the app reloads and talks to that server

### Requirement: Server connection failures
When the server does not answer, the app SHALL say "the factory server at <address> does not answer. Is `factory serve` running there? Its address is in Settings.". When what answers is not the factory server, it SHALL say "the factory server answered <status> without saying why" (an error without a JSON `error` field) or "what answers at <address> is not a factory server. Its address is in Settings." (a success whose body is not JSON).

#### Scenario: Server down
- **WHEN** the server cannot be reached while loading the board
- **THEN** the board shows "Could not load the board: the factory server at <address> does not answer. …"

### Requirement: Names that cannot travel in a path
The app SHALL put a project or task name in the request path only if it is made of letters, digits, `.`, `_`, `-` and is not `.`, `..` or `-`; otherwise it SHALL send `-` in the path and the name in the `project` or `task` query parameter, so the server refuses it in its own words.

#### Scenario: Odd task name
- **WHEN** the app asks about a task named `a b`
- **THEN** the request path holds `-` and the query carries `task=a b`

### Requirement: Refusal banner
A refused move SHALL be shown in an alert banner until dismissed, until a move goes through, or until a dialog opens or closes. A refusal whose code the app knows SHALL be said in the app's words with nothing to copy; any other refusal or error SHALL be titled "The factory refused" with the factory's message as is, a "Copy" button copying it, and "Dismiss". While a dialog is open, the banner and notices SHALL be shown inside it, not on the screen beneath.

#### Scenario: Known codes
- **WHEN** a refusal is coded `work-would-be-lost`, `pull-request-not-merged` or `already-exists`
- **THEN** the banner reads "The task's worktree has uncommitted work that would be lost.", "The pull request is not merged yet. Merge it on GitHub, then close the task." or "A task with that short name already exists. Pick another name."

#### Scenario: Unknown refusal
- **WHEN** the factory refuses with "project 'todo-cli' is paused" and no known code
- **THEN** the banner reads "The factory refused" with that message, "Copy" and "Dismiss"

#### Scenario: Refusal does not follow into a dialog
- **WHEN** a refusal is shown and the user opens the new task dialog
- **THEN** no refusal is shown in the dialog

### Requirement: Passing notices
The app SHALL show passing notices (a status message at the bottom of the window) for 4 seconds; a new notice replaces the previous one.

#### Scenario: Notice fades
- **WHEN** a notice is shown
- **THEN** it is still shown after 3.8 s and gone after 4.2 s

### Requirement: Dialogs
Dialogs SHALL be modal; Escape and a click outside the dialog's box SHALL close them.

#### Scenario: Escape
- **WHEN** the user presses Escape in a dialog
- **THEN** the dialog closes without acting

### Requirement: Live updates
The board and an open task screen SHALL be read again on every event of the server's event stream (`/api/v1/events`) and whenever the stream connects or reconnects. Reads SHALL be coalesced: at most one at a time, with requests during a read causing exactly one more read after it, so an older answer never replaces a newer one; a failed read SHALL not stop later ones. When the task on screen changes, the previous task SHALL NOT be shown while the new one loads.

#### Scenario: Burst of events
- **WHEN** ten events arrive while the board is being read
- **THEN** the board is read once more after the current read, not ten times

#### Scenario: Reconnect
- **WHEN** the event stream connects again after a drop
- **THEN** the board is read again, for what was missed

### Requirement: Event stream connection
The app SHALL keep one event stream for all its listeners, open only while something listens, and ignore messages that are not events. A dropped connection SHALL be left to the browser to reconnect; a stream the browser gave up on SHALL be opened again after 5 seconds while something still listens. A stream that receives nothing (no event, no `keep-alive` message, no connection) for 30 seconds SHALL be closed and a new one opened at once.

#### Scenario: Given up
- **WHEN** the browser closes the stream for good while the board listens
- **THEN** the app opens it again 5 seconds later

#### Scenario: Nobody listens
- **WHEN** the last listener stops
- **THEN** the stream is closed and not reopened

#### Scenario: Silent stream
- **WHEN** the board listens and the stream receives nothing for 30 seconds
- **THEN** the app closes it, opens a new one, and reads the board again once it connects

#### Scenario: Keep-alives keep it
- **WHEN** the stream receives a `keep-alive` message every 15 seconds and no event
- **THEN** the app keeps the same stream

### Requirement: Opening outside the app
The app SHALL open only `http:`, `https:` and `vscode:` links and ignore anything else. In the desktop window it SHALL hand them to the system; in a browser it SHALL open web pages in a new tab and navigate to `vscode:` links. A failure to open SHALL be shown as a passing notice.

#### Scenario: Unsafe link
- **WHEN** a pull request URL is `javascript:alert(1)`
- **THEN** nothing is opened

#### Scenario: Web page in a browser
- **WHEN** the web board opens a pull request
- **THEN** it opens in a new tab

### Requirement: Opening in VS Code
The app SHALL open a worktree or file of the server's machine as `vscode://vscode-remote/ssh-remote+<sshHost><path>` when the SSH host is set, else as `vscode://file<path>`, percent-encoding each path segment and the host and adding a leading `/` if missing.

#### Scenario: Remote worktree
- **WHEN** the SSH host is `me@lab` and the worktree is `/srv/wt/add-tags`
- **THEN** VS Code is opened at `vscode://vscode-remote/ssh-remote+me%40lab/srv/wt/add-tags`

#### Scenario: Local worktree
- **WHEN** no SSH host is set and the worktree is `/srv/wt/add-tags`
- **THEN** VS Code is opened at `vscode://file/srv/wt/add-tags`

### Requirement: System notifications for waiting tasks
Only in the desktop window talking to a server, the app SHALL show one system notification per `waits-on-human` event about a task, besides the notifications for ended phases, failed runs and readiness changes, and none for other events, reconnections or board reads. It SHALL read the board first: a task no longer waiting on the human, or gone, SHALL NOT be notified; one it cannot read SHALL be notified without a reason. The title SHALL be "<project>: <slug>". The browser and the fake SHALL show no notifications and ask no permission.

#### Scenario: Plan ready
- **WHEN** the server says `todo-cli`/`add-tags` waits on the human and it is ready to build
- **THEN** a notification "todo-cli: add-tags" / "The plan is ready for you to judge." is shown

#### Scenario: Answered before read
- **WHEN** the task no longer waits on the human when the app reads it
- **THEN** no notification is shown

#### Scenario: Unreadable
- **WHEN** the server does not answer, or the project's tasks cannot be read
- **THEN** the notification body is "Waiting on you."

### Requirement: Notification reasons
The notification body SHALL say why the task waits.

#### Scenario: Blocked reasons
- **WHEN** a blocked task has open questions, findings to decide, a reason starting "round cap reached in <phase>; ", a reason starting "plan gap", or another reason
- **THEN** the body reads "<n> question(s) for you in <Phase>.", "<n> finding(s) to decide in <Phase>.", "Round cap reached in <Phase>: <rest>", "The plan has a gap: <gap>" (or "The plan has a gap." with nothing after), or "Stopped in <Phase>: <reason>"

#### Scenario: Unblocked reasons
- **WHEN** an unblocked waiting task is ready to build, in the backlog, or anything else
- **THEN** the body reads "The plan is ready for you to judge.", "Not started: it waits for you to start planning." or "Waiting on you."

### Requirement: Notification permission and clicks
The desktop app SHALL ask the system for permission once, before its first notification, and show nothing if refused or if permission cannot be determined; a failure to show SHALL be silent. A click on a notification about a task SHALL bring the window forward (unminimise, show, focus) and open that task: select its project, clear any refusal, close any dialog and show the task screen. A click on a notification about a project SHALL bring the window forward and show that project's board, closing any dialog. When the board is loaded and does not list the notification's project, a click SHALL instead leave the screen, any dialog and any refusal as they are and say "<project> is no longer on the board.". Actions other than a click SHALL be ignored.

#### Scenario: Click
- **WHEN** the user clicks a notification about `yarrtube`/`fix-dates` while a dialog is open on `todo-cli`
- **THEN** the window comes forward, the dialog closes and the task screen of `fix-dates` in `yarrtube` is shown

#### Scenario: Click about a project no longer listed
- **WHEN** the user clicks a notification about `gone`/`fix-dates` while the board of `todo-cli` is shown and `gone` is not on the board
- **THEN** the board of `todo-cli` stays on screen and the app says "gone is no longer on the board."

#### Scenario: Click on a readiness notification
- **WHEN** the user clicks a notification about the project `yarrtube` while the task screen of a `todo-cli` task is shown
- **THEN** the window comes forward and the board of `yarrtube` is shown

### Requirement: Fake factory
When built or run with `VITE_FACTORY=fake`, the app SHALL run on sample data in memory with no server: agents are timers, it starts an agent when a task's next move becomes an agent's, and it refuses as the factory does (e.g. closing before the pull request is merged, cancelling over uncommitted work, a taken short name).

#### Scenario: Fake run
- **WHEN** the app is started with `npm run dev:fake`
- **THEN** it shows the sample projects without contacting any server

### Requirement: Desktop window
The desktop app SHALL open one window titled "Factory", 1100×720, carrying its own copy of the front end.

#### Scenario: Launch
- **WHEN** the desktop app starts
- **THEN** a "Factory" window shows the board of the server named in its settings

### Requirement: Notifications for ended phases
On each `agent-finished` event about a task, the desktop app SHALL read the task and its timeline and notify "<project>: <slug>" with how the newest session's phase ended, unless the task is gone or cannot be read, waits on the human (its `waits-on-human` notification says it), or its timeline's newest entry is a run failure (its `run-failed` notification says it).

#### Scenario: Ended waiting on the human
- **WHEN** a planning session ended and the task is blocked on questions
- **THEN** only the `waits-on-human` notification is shown

### Requirement: Ended phase sentences
The body SHALL be "<Phase> agent finished after <duration>" ("<Phase> agent finished" when unknown) followed by: ": checks passed, now in <Phase>." when the task moved on; ": checks failed (<failed names>), round <failed_gates> of <round_cap>. An agent tries again." after a failed gate round; ": it reported nothing, round <failed_gates> of <round_cap>. An agent tries again." when its agent reported nothing; "." otherwise.

#### Scenario: Phase passed
- **WHEN** a building session of `todo-cli`/`add-tags` ended after 39 minutes and the task is now in verification
- **THEN** a notification "todo-cli: add-tags" / "Building agent finished after 39m 0s: checks passed, now in Verification." is shown

#### Scenario: Gate failed
- **WHEN** a building session ended after 75 seconds, a gate round after it failed on lint, and the task has 1 failed gate of a cap of 2
- **THEN** the body reads "Building agent finished after 1m 15s: checks failed (lint), round 1 of 2. An agent tries again."

### Requirement: Notifications for failed runs
On each `run-failed` event about a task, the desktop app SHALL notify "<project>: <slug>" / "No agent started: <problem>" with the task's `problem` as read from the board, or "No agent started." when the task cannot be read or has no problem. A task gone from the board SHALL NOT be notified.

#### Scenario: Missing worktree
- **WHEN** the server says the run of `todo-cli`/`a-nowhere` failed and its problem is "task 'a-nowhere' has no worktree to work in"
- **THEN** a notification "todo-cli: a-nowhere" / "No agent started: task 'a-nowhere' has no worktree to work in" is shown

### Requirement: Notifications for readiness changes
The desktop app SHALL remember each project's readiness from its board reads after it starts notifying, and on each `changed` event about a project with no task, read the board and notify "<project>" when the project went from ready to not ready, with "Not ready: <missing joined by '; '>", and when it went from not ready to ready, with "Ready again: agents can start.". A project not read before SHALL NOT be notified.

#### Scenario: Playbooks removed
- **WHEN** `yarrtube` was ready, and after a `changed` event with no task it is not ready, missing "no playbook declared for planning; set `playbook` under [planning] in the config"
- **THEN** a notification "yarrtube" / "Not ready: no playbook declared for planning; set `playbook` under [planning] in the config" is shown

#### Scenario: Fixed
- **WHEN** `yarrtube` was not ready and becomes ready
- **THEN** a notification "yarrtube" / "Ready again: agents can start." is shown

#### Scenario: First read
- **WHEN** the app starts while `yarrtube` is not ready
- **THEN** no notification is shown for it

### Requirement: Reconnect on wake
While something listens, the app SHALL close its event stream and open a new one when the page becomes visible and when the browser goes back online, so the board is read again once it connects. A stream waiting to be opened again SHALL be opened at once instead, and only once.

#### Scenario: Mac wakes
- **WHEN** the app's page becomes visible again after the Mac slept
- **THEN** the app opens a new event stream and reads the board again once it connects

#### Scenario: Back online
- **WHEN** the browser goes back online while the board listens
- **THEN** the app opens a new event stream and reads the board again once it connects

#### Scenario: Nobody listens
- **WHEN** the page becomes visible and nothing listens to the event stream
- **THEN** no stream is opened

### Requirement: Read deadline
A read the app sends (a GET request) that is not answered whole within 20 seconds SHALL be abandoned and fail with "the factory server at <address> did not answer in 20 seconds", so later reads of the same view run. Writes SHALL have no deadline.

#### Scenario: Hung read
- **WHEN** the server accepts the board's read and never answers
- **THEN** after 20 seconds the read fails with "the factory server at <address> did not answer in 20 seconds", and the next read of the board is sent

#### Scenario: Slow write
- **WHEN** a move takes the server longer than 20 seconds to answer
- **THEN** the app waits for its answer

### Requirement: Fake archive
The fake factory SHALL archive as the factory does (closed or cancelled before the local day began), leave archived tasks out of its board, mark its task views `archived`, and answer the archived list with the same `search`, `outcome`, `sort`, `offset`, `limit`, `counts` and `more` rules, each task with `cost_usd` and `agent_seconds` summed from its sample sessions (revise counted as review). It SHALL answer the archive stats with the same window and rules as the factory. Its sample data SHALL hold archived tasks of each outcome, from this week, last week and earlier months, with sessions of several phases and costs.

#### Scenario: Fake archive on screen
- **WHEN** the app runs with `npm run dev:fake` and the user opens the Archive
- **THEN** merged and cancelled sample tasks are listed in This week, Last week and month groups with their Took and Cost, none of them is on the board, and the aside shows the last 30 days and a cost bar of several phases

#### Scenario: Fake sort
- **WHEN** the user chooses "Most expensive" on the fake Archive
- **THEN** the sample tasks are listed most expensive first

### Requirement: Fake task screen states
The fake factory SHALL remove an image of a backlog task as the factory does, refusing it in another phase with "cannot remove images from a task in <phase>" and for a name the task does not list. Its sample data SHALL hold, besides its other tasks, a backlog task with images, a task blocked with a plan gap, a building task whose agent writes lines to its log, and a task in review with pull request status (one failing CI check), comments, changes and sessions of several phases, so every state card and every document of the task screen shows something with `npm run dev:fake`.

#### Scenario: Every card on screen
- **WHEN** the app runs with `npm run dev:fake`
- **THEN** the sample board has tasks that open on the Needs you card for questions, findings, a plan gap, a block, a plan verdict and an approval, on the Agent running card with log lines, on the Not started card with images, and on the neutral card

#### Scenario: Remove an image in the fake
- **WHEN** the fake factory is asked to remove `01-sketch.png` of a backlog task that has it
- **THEN** the task's attachments no longer list it
