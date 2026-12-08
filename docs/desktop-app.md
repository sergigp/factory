# The desktop app

What the factory's desktop app is, what it does and what constrains it. The factory itself is defined in [phases.md](phases.md); how it works is in [how-it-works.md](how-it-works.md). The server it talks to is in [server.md](server.md).

## What it is

A task board for the software factory: the place where a human sees every task, in every repository, and makes the moves that are theirs. It replaces `factory list --waiting` and `factory status` as the way to follow work, and the human verbs (`add`, `plan`, `build`, `feedback`, `answer`, `route`, `approve`, `cancel`, `remove`) as the way to act on it.

It is a front end only. The rules stay in the core, behind the factory server, and agents keep doing the work of a phase. The app never judges work and holds no rules of its own.

The same front end is served by the server as a web page, so a phone gets the board too. The desktop app is that front end in a native window, with what only a native app can do (notifications, opening a worktree in an editor).

## Who uses it

One developer, running the factory on several repositories on an always-on machine (a home lab), and following it from a laptop or a phone. Teams and shared boards are out of scope.

## What it does

The detailed requirements are in the specs: [desktop-board](../openspec/specs/desktop-board/spec.md), [desktop-board-sections](../openspec/specs/desktop-board-sections/spec.md), [desktop-board-activity](../openspec/specs/desktop-board-activity/spec.md), [desktop-queue](../openspec/specs/desktop-queue/spec.md), [desktop-claude-usage](../openspec/specs/desktop-claude-usage/spec.md), [desktop-task-screen](../openspec/specs/desktop-task-screen/spec.md), [desktop-task-activity](../openspec/specs/desktop-task-activity/spec.md), [desktop-archive](../openspec/specs/desktop-archive/spec.md) and [desktop-shell](../openspec/specs/desktop-shell/spec.md).

### See

- **A board per project,** in sections: Needs you, Running, Pull requests, Queue, Not started and Done today, plus Other for a task in a phase or waiting on someone the app does not know (a server newer than the app). Other projects with tasks waiting on you show as "<n> waiting in <project>" buttons that switch to them.
- **The top bar:** the project menu, the Board and Archive tabs (Board with a badge of how many tasks need you), Settings and "+ New task".
- **A sidebar** with the Claude usage (the 5-hour and weekly windows, and when they reset) above the project's activity.
- **Where each task stands:** whose move it is and why, how long its agent has been at work with a live tail of its log, its place in the queue, why no agent started, or that the project is not ready and what it misses.
- **Done today** lists what was merged, closed or cancelled today ("✓ Merged at 16:30", "✕ Cancelled at 09:12"); after today it moves to the **Archive**, which can be searched, filtered and sorted, with the last 30 days' totals and where the money went.
- **A task's screen:** what it needs from you on top, its documents (the request, the plan, questions, findings, checks, changes, the pull request, cost, sessions and logs, activity) and its facts on the side: phase, pull request and CI, route, the time spent in each phase, cost.
- **It updates by itself** when a task changes, whoever changed it: the command line, an agent or the app.

### Act

- Add a task from a description, with images; edit a backlog task's request.
- Start planning; approve a plan or send it back with feedback.
- Answer a blocked task's questions, decide its findings, decide a gap in its plan.
- Switch a pull request's route between merging alone and needing a person; approve a pull request's merge.
- Start a task's agent now; reorder the queue.
- Cancel a task, with the same protection against losing uncommitted work as the command line; remove a record; copy a cancelled task into a new one.
- A refusal shows the core's message as it is.

### Tell

- Notify when a task starts waiting on you, when a phase ends, when no agent could start, and when a project stops being ready or becomes ready again (see [Notifications](#notifications)).
- Open the right thing from a task: its pull request, its worktree in VS Code (over SSH when the server is on another machine).

## What it must not do

- **Hold rules.** No transition table, gate or cap in the app. It offers moves from what the server says; the core decides.
- **Edit task files.** Every change goes through the core, which takes the task's lock.
- **Do the work of a phase.** It does not plan, build, verify or publish.
- **Run agents.** The server's scheduler starts them. The app can at most ask the server to start a task now (`run`).

## Constraints

| Constraint | Why |
|---|---|
| Native and lightweight | It stays open all day and should cost little to run: Tauri 2 over the system WebView, with a React and TypeScript front end (see [how-it-works.md](how-it-works.md#decisions)). |
| A client of the factory server | One implementation of the rules, on the machine that holds the state. The app sends the server's API requests over HTTP and listens to its events; it neither links the library nor calls the binary. |
| The same front end in the app and in a browser | The phone gets the board without a second app to build. Anything native stays outside the front end's screens. |
| Lives in this repository, at `apps/desktop` | One workspace, so the app, the server and the command line change together. |
| Works next to the command line and agents | They all change tasks at any time, through the same server; the app must expect a task to change under it. |
| No account, no network of its own | The server is reached over Tailscale; the app keeps only its address. Task state is on the server's disk. |

## How it fits the core

- **Reads:** the app asks the server's API and redraws on its events (`GET /events`), and each time the event stream connects again. It shows the core's views, the same ones the command line prints with `--json`.
- **Writes:** each action is one request to the server, which calls the same service as the command line's verb. A refusal comes back with the core's message and its code. After a human move the app asks for nothing more: the scheduler starts the agent. "Start agent" is the one place it asks for a `run`.
- **One interface:** the front end reaches the factory only through one `Factory` interface, answered by the server over HTTP, or by a fake in memory for work on the screens and in the tests. The app picks one when it starts; a build for the server carries no fake. The server's answers are checked against the shape the app expects, so a body that doesn't fit fails with the route and what is wrong in it.
- **Settings:** two, kept on this machine in the window's `localStorage` (`factory.settings`) and changed in the app's Settings dialog.
  - **The server's address**, for where the front end does not come from the server: the desktop app's window carries its own copy and the development server is Vite, so they have to be told where the server is. Without one they talk to `http://127.0.0.1:7777` (`VITE_FACTORY_SERVER` at build time names another default). A page the server serves does not ask for it and talks to the server it came from, whatever was saved.
  - **The SSH host of the server's machine,** for opening a worktree in VS Code over SSH (`vscode://vscode-remote/ssh-remote+<host><path>`). Without one the worktree opens as a folder of this machine (`vscode://file<path>`), which is right when the server runs here.
- **Desktop only:** the settings matter, notifications are shown and `vscode://` links are handed to the system. A page in a browser asks for no notification permission and shows none.

## Notifications

The desktop app shows a system notification when:

- a task starts waiting on you (one for each `waits-on-human` event): a plan to judge, questions, findings to decide, a round cap reached, a gap in the plan;
- a phase ends and the task stays with agents ("Building agent finished after 39m 0s: checks passed, now in Verification.");
- no agent could start for a task (`run-failed`): "No agent started: <why>";
- a project stops being ready ("Not ready: <what it misses>") or becomes ready again.

The title is `<project>: <slug>`, or `<project>` alone for readiness. The body says why, from the task as the app reads it right after the event; a task that no longer waits on you by then, or is gone, is not notified. Opening the app, reading the board and connecting again to the server notify nothing, so what happened while the app was closed is on the board only. The exact wording is in [desktop-shell](../openspec/specs/desktop-shell/spec.md).

- **Permission.** The app asks the system once, before its first notification. Refused, it shows nothing and says nothing. On macOS the system decides whether and how the app's notifications show (System Settings, Notifications).
- **A click** brings the window forward and opens the task, or, for a readiness notification, the project's board. The limits are the platform's: on Windows the click counts only while the toast is on screen, not from the Action Center; on macOS for as long as the system still holds the notification, and under `tauri dev` the notification is sent in Terminal's name, so the click may bring Terminal forward. A click after the app was restarted opens nothing in it.

## Open decisions

| Decision | Notes |
|---|---|
| Platforms | macOS first is assumed. Whether Linux and Windows matter is not decided. |
| A menu bar item | Whether one joins the system notifications on the desktop. Notifications on the phone are open work in [todo.md](todo.md#not-built). |
| How a project is added | Only through `factory init` on the server, or also from the app by naming a path on the server's disk. |
| Distribution | Built from source at first. Signing and updates are undecided. |

## Running it

The app lives in `apps/desktop`, a member of the workspace left out of its default members, so `cargo build` and `cargo test` at the root do not compile it. To run it from the checkout:

```bash
scripts/run-desktop.sh                          # against the server on this machine: a `factory serve` must be running
scripts/run-desktop.sh --server http://<address>:7777   # against another server
scripts/run-desktop.sh --fake                   # the sample board, no server
```

It needs Node 24 (`nvm use`, from `.nvmrc`), npm and cargo, installs `apps/desktop`'s dependencies when they are missing or older than the lockfile, and runs `npm run tauri dev`.

`npm run dev` in `apps/desktop` serves the same front end to a browser, at `http://localhost:1420`, against the server on this machine; `VITE_FACTORY_SERVER=http://<address> npm run dev` against another.

To work on the screens without a server, run `npm run dev:fake`: the fake answers with a sample board, and the verbs change it in memory. `npm test` runs the tests: each seeds a fake with the board it needs, and a contract suite runs the same scenarios against the fake and, when `FACTORY_BIN` names a `factory` binary, against a real server (see [testing.md](testing.md)). `npm run build` builds the front end.
