# The desktop app

The base for building the factory's desktop app. It says what the app is, what it must do and what constrains it. The factory itself is defined in [phases.md](phases.md); how it works is in [how-it-works.md](how-it-works.md). The server it talks to is in [server.md](server.md).

## What it is

A task board for the software factory: the place where a human sees every task, in every repository, and makes the moves that are theirs. It replaces `factory list --waiting` and `factory status` as the way to follow work, and the human verbs (`add`, `plan`, `build`, `feedback`, `answer`, `cancel`, `remove`) as the way to act on it.

It is a front end only. The rules stay in the core, behind the factory server, and agents keep doing the work of a phase. The app never judges work and holds no rules of its own.

The same front end is served by the server as a web page, so a phone gets the board too. The desktop app is that front end in a native window, with what only a native app can do (notifications, opening a worktree in an editor).

## Why

The first real runs showed what the command line does not give a human:

- **Nothing tells you a task needs you.** You have to run `factory list --waiting`.
- **There is no view across repositories.** The command line works on the repository you are in.
- **A plan is hard to review.** It lives in a worktree outside the repository.
- **A question is a file to go and find**, and the answer is free text typed in a terminal.

## Who uses it

One developer, running the factory on several repositories on an always-on machine (a home lab), and following it from a laptop or a phone. Teams and shared boards are out of scope.

## What it must do

### See

| # | Requirement |
|---|---|
| S1 | Show every project: each repository the factory is set up for. |
| S2 | Show a project's tasks as a board with one column per phase, in the order of [phases.md](phases.md). Cancelled tasks are shown in the Closed column, quietly, as "Cancelled <day> <Mon>". |
| S3 | Mark on each card whose move it is (human, agent, nobody) and, if the task is blocked, the reason. |
| S4 | Show one list, across projects, of the tasks waiting on the human. This is the app's main screen. |
| S5 | Show a task in detail. A top bar ("‹ Board" or "‹ Archive", the project, how many wait on you, "Next ›"), a state card on top, the documents under it, and a 340 px fact side. The state card follows the task's need: amber "Needs you" with the form of the need (questions, findings, the plan-gap decision, the answer to a blocked task, the verdict on a plan, the approval of a pull request); "Agent running" with the tail of its log, "Full log" and when you will be asked; "Not started" with "Start planning" in the backlog; or a neutral "Where it stands" with at most one move (start an agent, check a pull request now). The list "Documents" has only what the task has: Your request; Proposal, Design, Specs, Tasks; Questions, Findings; Checks, Changes, Pull request; Cost and tokens; Sessions and logs, Activity, each with its count or state. Proposal opens when the plan waits for approval, Your request otherwise; the one selected is kept while the task updates, and changes by itself only when the task starts waiting on the human. A backlog task shows its request alone, with no list. The side has the number and title, slug and branch, phase and status, the pull request's facts (CI checks, review, branch, "Open on GitHub ↗"), "Phases", the cost with "Detail ▸", the latest 4 activity entries with "All activity ▸", and "Actions": the route, the worktree, and "Cancel task", "Delete task" or "Remove record". |
| S5b | Show, in a task's Sessions and logs document, what happened to it latest first: its history, its agent sessions (how each ended, how long it ran, what it reported, its log), the runs that could not start and why, and each gate round, opened to its checks. Above it, where the task stands with the scheduler: running, waiting, or why no agent started. |
| S6 | Show a task's plan (the OpenSpec change: proposal, design, specs, tasks) so it can be reviewed without opening the worktree. |
| S7 | Show a task's questions and its verification report. The Questions document lists every question, open and answered, with the answer given or "Not answered yet"; its row in "Documents" says how many were answered ("3 answered") or are open of all ("2 open · 3"). |
| S8 | Update by itself when a task changes, whoever changed it: the command line, an agent or the app. |
| S9 | Say above a project's board when the project is not ready, with everything it misses, and say it again beside a task that waits on it: "Waiting on you: the project is not ready", no "Start agent", and "Start planning" disabled. The notice goes away by itself once the project is ready (the server sends `changed` for the project). |
| S10 | Say why the scheduler last failed to start a task (its `problem`) on its card and beside it. |
| S11 | Say on a card where a task that waits on an agent stands with the scheduler: for how long its agent has been at work ("Agent is building · 23 m", from `agent_started_at`), its place in the queue ("Waiting for an agent: 2 of 3 in the queue"), "Waiting: the scheduler is paused", or its problem. A queued or paused task does not wait on the human. |
| S12 | Say times with the hour in a task's Sessions and logs document and the side's Activity: "11:42" today, "3 Dec 11:42" earlier this year, "28 Nov 2025 09:15" before, with the full date and time to the second as the title. The Activity document heads each day ("Today", "Yesterday", "3 Dec", "28 Nov 2025") and gives each entry its time as "11:42". Say how long something has lasted as "<1 m", "23 m" or "1 h 5 m": that document's line ("An agent has been at work for 23 m.") and the session at work ("Building agent · running for 5 m"). Other times follow the same units: "12 m ago", "In this phase: 1 h 5 m", a usage reset "in 3 d 8 h". Elapsed times are refreshed every 30 seconds. There is no separate list of agent sessions: each session is an entry of the activity. |
| S13 | Show a task sent back for a plan gap (`plan_gap` on the task) as a decision, not a failure: its card says "Sent back from <Phase>: the plan must change." and offers "Decide"; its status reads "Waiting on you: decide how the plan changes". Its Needs you card is headed "Sent back from <Phase>: the plan must change", shows the agent's reason under "To decide", says the code built so far stays in the worktree, and offers "Your decision", with no Checks section. |
| S14 | Show beside a task the list "Phases": backlog to publishing, then review, revise, merging, closed or cancelled once there, each with the time spent in it over every stay ("1 h 12 m"); the current one is marked, those not reached are greyed. |
| S15 | Show a task's activity as one timeline, built from its history and its agent sessions, newest first: an agent session is one entry (phase, how long it ran, how it ended, "Open log", which opens its log over the task) standing for its `agent started`, `agent stalled` and `reported …` entries; consecutive sessions of one phase that failed the same way are one collapsed group ("3 failed attempts in Building · 15:31 to 15:50 · exited with status 1"); each entry says who acted ("You", "Agent", "Factory"), moves are lighter than agent entries, and failed ones are in the danger colour. No absolute path is shown: a note's "; its log is <path>" becomes "Open log", other paths their last segment. A note over 140 characters is cut with "…" behind "more", which shows it whole and becomes "less". Sessions and logs keeps every note whole. |
| S16 | Show, on the card of a task whose agent is running (`agent_running` and `current_log`), a live tail of the agent's log under its status: the last 5 tool calls or messages, one line each ("<Tool> <what it works on>" for a call, the first line of a message), cut to the card's width, the last followed by a blinking cursor. The card follows `current_log` from its last 50 lines (`followLog` with `tail=50`) and stops following when it leaves the board, when the agent stops running or when `current_log` changes, and then follows the new log: one stream for each running agent. A log that cannot be followed shows no tail and no error. |
| S17 | Number every task in its project, like a pull request: the board and the task screen say "#53 Board redesign" (the number comes from the server's `number`; a task not yet numbered shows its title alone), and every task title in every list, and every Activity row, opens the task. |
| S18 | Show, in the board's sidebar above Activity, the Claude usage widget: "5-hour window" and "Weekly" with their percent, a bar and "resets <time> · in <duration>", headed "as of <time>" (the reading's `written_at`). A window at 80% or more is amber; one at its limit is red and the widget says which window paused the agents, until when and how many tasks wait; a window past its reset shows "—" until the next agent run says it. The last known values stay while no agent runs (the server saves them in `claude-usage.json`). |

| S19 | Show the Archive from the board's top bar ("Archive", "‹ Board" back): the tasks closed or cancelled before today, which the board no longer lists. It has a search over titles and requests, chips All / Merged / Cancelled with counts, the sorts "Newest first", "Most expensive" and "Longest", and a table with the columns Task, Outcome, PR, Took (agent time), Cost and Closed, then "Load older tasks". Under "Newest first" the rows are grouped by This week, Last week and month, each header with its count and total cost; the other sorts are one flat list. Beside it: "Last 30 days" (tasks merged, spent, median agent time, median per task), "Where the money went" (a bar and legend of the cost by phase, in the phase colours) and a "How it works" note. A row opens the task screen read-only: no move, no "Cancel task", no editing of the request, no "Remove record", no route switch, "‹ Archive" back. |
| S20 | On the board: the top bar says the counts, then the project menu, "Archive", "Settings" and "+ New task" (the agents at work are read in Running). Each "Needs you" card has one primary button, its other move a text link; a stuck agent reads "Agent stuck: 3 failed builds (lint) · gave up 20 m ago", with "Retry" primary and "See what failed". "Done today" says "✓ Merged at 16:30" (or "✕ Cancelled at …", "Closed at …") on the right, before its pull request button with the GitHub mark. A task's images show as small thumbnails after its title on the board; one opens at full size. An Activity row is the time, "#<number>", the phase label and what happened, a phase move as "<From> → <To>" in each phase's colour; the task's title is its tooltip. |
| S21 | Colour every phase label with its phase's pair, and give every text link one look (pull request links with the GitHub mark). `App.css` draws colours, type, radii, shadows and spacing from its tokens only: `design-tokens.test.ts` fails on a value written by hand. |

### Act

| # | Requirement |
|---|---|
| A1 | Add a task from a description. |
| A2 | Move a backlog task to planning. |
| A3 | Approve a plan, or send it back with feedback. |
| A4 | Answer a blocked task. |
| A4b | Decide a plan gap: beside its panel, "Your decision for the planner" is required, and "Send decision, plan again" sends it as the answer's comment ("Decision sent. An agent resumed planning."). |
| A5 | Cancel a task, with the same protection against losing uncommitted work as the command line. |
| A6 | Remove the record of a backlog, cancelled or closed task. |
| A7 | Refuse what the core refuses, and show the core's message as it is. |
| A8 | Copy a cancelled task into a new one: "Copy into a new task" on its side opens New task with its description and images; an image that cannot be read is left out ("Not every image could be copied."). |
| A9 | Edit a backlog task's request in place: "Edit" shows the Markdown beside its preview; it saves by itself 2 s after typing stops, and at once on "Read", on leaving the screen or on "Start planning", which waits for the save ("● Saved", "Saving…", "Unsaved changes"). Images can be added, and removed ("Remove <name>"), while editing. |

### Tell

| # | Requirement |
|---|---|
| T1 | Notify the human when a task starts waiting on them: a plan to judge, a question, a round cap reached, a gap in the plan. |
| T1b | Notify the human when a phase ends and the task stays with agents, when no agent could start (`run-failed`), and when a project stops being ready or becomes ready again. |
| T2 | Open the right thing from a task: its pull request, its worktree in an editor or terminal (over SSH when the server is on another machine). |

## What it must not do

- **Hold rules.** No transition table, gate or cap in the app. If the app needs to know whether a move is legal, it asks the core.
- **Edit task files.** Every change goes through the core, which takes the task's lock.
- **Do the work of a phase.** It does not plan, build, verify or publish.
- **Run agents.** The server's scheduler starts them. The app can at most ask the server to start a task now (`run`).

## Constraints

| Constraint | Why |
|---|---|
| Native and lightweight; no Electron | It stays open all day and should cost little to run. |
| A client of the factory server | One implementation of the rules, on the machine that holds the state. The app sends the server's API requests over HTTP and listens to its events; it neither links the library nor calls the binary. |
| The same front end in the app and in a browser | The phone gets the board without a second app to build. Anything native stays outside the front end's screens. |
| Lives in this repository, at `apps/desktop` | One workspace, so the app, the server and the command line change together. |
| Works next to the command line and agents | They all change tasks at any time, through the same server; the app must expect a task to change under it. |
| No account, no network of its own | The server is reached over Tailscale; the app keeps only its address. Task state is on the server's disk. |

The toolkit is Tauri 2: a small Rust shell over the system WebView. The front end inside it is React with TypeScript, built with Vite.

## How it fits the core

- **Reads:** the app asks the server's API and redraws on its events (`GET /events`). It shows the core's read models (`views`), the same ones the command line prints with `--json`.
- **Writes:** each action is one request to the server, which calls the same service as the command line's verb. A refusal comes back with the core's message and its code.
- **One interface:** the front end reaches the factory only through `Factory` in `src/api/factory.ts`. The server answers it over HTTP (`http-factory.ts`); a fake in memory answers it for work on the screens and in the tests.
- **Settings:** two, kept in the window's `localStorage` and changed in the app's Settings dialog. The server's address, for where the front end does not come from the server: the desktop app's window carries its own copy and the development server is Vite, so they have to be told where the server is; without one they talk to `http://127.0.0.1:7777` (`VITE_FACTORY_SERVER` names another default). A page the server serves does not ask for it and talks to the server it came from, whatever was saved. The SSH host of the server's machine, for opening a worktree in VS Code over SSH (T2); without one the worktree opens as a folder of this machine.

## What depends on work not done yet

- **The plan (S6):** the factory knows only where a task's plan is (`plan` in the planning config), not its format. The app shows the files under that path as they are.

Questions and findings are structured records with ids, so the app can show their options and take an answer per question (S7, A4).

## Notifications

The desktop app shows a system notification each time a task starts waiting on the human (T1): one for each `waits-on-human` event of the server. It also tells of ended phases, failed runs and readiness changes (T1b, below), and of nothing else. Opening the app, reading the board and connecting again to the server notify nothing, so what happened while the app was closed is on the board only. The same front end in a browser asks for nothing and shows nothing.

The title is `<project>: <task>`. The body says why, from the task as it is right after the event:

| The task | The body |
|---|---|
| is ready to build | The plan is ready for you to judge. |
| is blocked with open questions | 2 questions for you in Planning. |
| is blocked with findings to decide | 1 finding to decide in Verification. |
| used up a phase's rounds | Round cap reached in Publishing: gate failed: ci green |
| has a gap in its plan | The plan has a gap: the plan names no storage |
| is blocked for another reason | Stopped in Building: `<the agent's reason>` |
| is in the backlog (no move of the factory puts a task back there today) | Not started: it waits for you to start planning. |
| could not be read, or says nothing more | Waiting on you. |

A task that no longer waits on the human when the app reads it (it was answered in between), or that is gone from the board by then, is not notified.

The other notifications:

| On | When | Title | Body |
|---|---|---|---|
| `agent-finished` | the task still waits on an agent, and the newest timeline entry is not a run failure | `<project>: <task>` | `<Phase> agent finished after 39m 0s` followed by `: checks passed, now in Verification.` (it moved on), `: checks failed (lint), round 1 of 2. An agent tries again.` (a gate round failed), `: it reported nothing, round 1 of 2. An agent tries again.`, or `.` |
| `run-failed` | the task is still on the board | `<project>: <task>` | `No agent started: <the task's problem>`, or `No agent started.` when the task has no problem or cannot be read |
| `changed` about a project (no task) | its readiness flipped since the app last read it | `<project>` | `Not ready: <what it misses, joined by "; ">`, or `Ready again: agents can start.` |

An ended phase that leaves the task waiting on the human is told by its `waits-on-human` notification only, and one whose run then failed by its `run-failed` one. The app reads the board when it starts and each time it connects to the server again, to know how ready each project is: a project it has not read before is not notified.

- **Permission.** The app asks the system once, before its first notification. Refused, it shows nothing and says nothing. On the desktop the plugin (`tauri-plugin-notification`) answers "granted" without a prompt: macOS itself decides whether and how the app's notifications show (System Settings, Notifications).
- **A click** on the notification brings the window forward and opens the task, or, for a readiness notification, the project's board. The plugin reports the click (2.6 and later, which the shell requires, through `notify-rust`) with limits that are the platform's: on Windows only while the toast is on screen, not from the Action Center; on macOS for as long as the system still holds the notification, and under `tauri dev` the notification is sent in Terminal's name, so the click may bring Terminal forward and not the app. A click on a notification shown before the page was reloaded still opens its task: the page listens again once it is loaded. A click after the app was restarted opens nothing in it.

## Open decisions

| Decision | Notes |
|---|---|
| Platforms | macOS first is assumed. Whether Linux and Windows matter is not decided. |
| Where a human reviews a plan | Rendered in the app, or opened in an editor, or both. |
| How notifications are delivered | On the desktop: system notifications (see [Notifications](#notifications)); whether a menu bar item joins them is open. On the phone: web push or a push service (see [server.md](server.md)). |
| How a project is added | Only through `factory init` on the server, or also from the app by naming a path on the server's disk. |
| Pull request and CI state on a card | Needs `gh` calls, which are slow and need the network. Whether the app shows them, and how often it asks. |
| Distribution | Built from source at first. Signing and updates are undecided. |

## Where the code is

`apps/desktop`, a member of the workspace that is left out of its default members, so `cargo build` and `cargo test` at the root do not compile it.

| Path | What it holds |
|---|---|
| `src-tauri/` | The native shell: the window, the content security policy (`tauri.conf.json`) and what the window may ask the system (`capabilities/`): opening links and `vscode://` addresses, showing notifications and hearing the clicks on them. No code of the factory. |
| `src/api/` | `Factory`, the interface the front end asks the factory through, and its types (the core's views as JSON); the server over HTTP (`http-factory.ts`) and its event stream (`server-events.ts`); the fake; the settings; the system's notifications (`system-notifications.ts`). `current-factory.ts` picks the server or the fake. The only place the front end reaches the back end. |
| `src/app/` | What the screens share: the board's state, the moves a task allows, how refusals are shown, opening a worktree or a link outside the app, the notifications (`waiting-notifier.ts`, and their words in `waiting-notification.ts`, `phase-notification.ts` and `readiness-notification.ts`), the times (`time.ts`). |
| `src/board/` | The board: a column per phase, the cards, the strip of tasks waiting on the human. |
| `src/task/`, `src/dialogs/` | A task's detail: the state card (checks with the answer to a blocked task, questions, findings, plan gap with the decision, verdict, agent at work), the documents and which one opens (`task-documents.ts`), the backlog request editor, the activity (built from history and sessions), the fact side, and the dialogs: new task, cancel, an agent session's log, the settings. |

To run it from the checkout:

```bash
scripts/run-desktop.sh                          # against the server on this machine: a `factory serve` must be running
scripts/run-desktop.sh --server http://<address>:7777   # against another server
scripts/run-desktop.sh --fake                   # the sample board, no server
```

It needs Node 24 (`nvm use`, from `.nvmrc`), npm and cargo, installs `apps/desktop`'s dependencies when they are missing or older than the lockfile, and runs `npm run tauri dev`.

`npm run dev` in `apps/desktop` serves the same front end to a browser, at `http://localhost:1420`, against the server on this machine; `VITE_FACTORY_SERVER=http://<address> npm run dev` against another.

To work on the screens without a server, run `npm run dev:fake` (`VITE_FACTORY=fake`): the fake answers with a sample board, and the verbs change it in memory. The tests (`npm test`) run on the fake and on a stubbed `fetch`.

