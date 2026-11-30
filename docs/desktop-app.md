# The desktop app

The base for building the factory's desktop app. It says what the app is, what it must do and what constrains it. The factory itself is defined in [phase.md](phase.md), [phases.md](phases.md) and [flow.md](flow.md); how it is built is in [implementation-notes.md](implementation-notes.md).

## What it is

A task board for the software factory: the place where a human sees every task, in every repository, and makes the moves that are theirs. It replaces `factory list --waiting` and `factory status` as the way to follow work, and the human verbs (`approve`, `feedback`, `answer`, `cancel`) as the way to act on it.

It is a front end only. The rules stay in the core, and agents keep doing the work of a phase. The app never judges work and holds no rules of its own.

## Why

The first real runs showed what the command line does not give a human:

- **Nothing tells you a task needs you.** You have to run `factory list --waiting`.
- **There is no view across repositories.** The command line works on the repository you are in.
- **A plan is hard to review.** It lives in a worktree outside the repository.
- **A question is a file to go and find**, and the answer is free text typed in a terminal.

## Who uses it

One developer, on their own machine, running the factory on several repositories. Teams and shared boards are out of scope.

## What it must do

### See

| # | Requirement |
|---|---|
| S1 | Show every project: each repository the factory is set up for. |
| S2 | Show a project's tasks as a board with one column per phase, in the order of [phases.md](phases.md). Cancelled tasks are kept apart. |
| S3 | Mark on each card whose move it is (human, agent, factory, nobody) and the needs-human flag with its reason. |
| S4 | Show one list, across projects, of the tasks waiting on the human. This is the app's main screen. |
| S5 | Show a task in detail: description, phase, note, failed gates and cap, branch, worktree, pull request link, and its history. |
| S6 | Show a task's plan (the OpenSpec change: proposal, design, specs, tasks) so it can be reviewed without opening the worktree. |
| S7 | Show a task's questions and its verification report. |
| S8 | Update by itself when a task changes, whoever changed it: the command line, an agent or the app. |

### Act

| # | Requirement |
|---|---|
| A1 | Add a task from a description. |
| A2 | Move a backlog task to planning. |
| A3 | Approve a plan, or send it back with feedback. |
| A4 | Answer a task that needs a human. |
| A5 | Cancel a task, with the same protection against losing uncommitted work as the command line. |
| A6 | Remove the record of a backlog, cancelled or deployed task. |
| A7 | Refuse what the core refuses, and show the core's message as it is. |

### Tell

| # | Requirement |
|---|---|
| T1 | Notify the human when a task starts waiting on them: a plan to judge, a question, a round cap reached. |
| T2 | Open the right thing from a task: its pull request, its worktree in an editor or terminal. |

## What it must not do

- **Hold rules.** No transition table, gate or cap in the app. If the app needs to know whether a move is legal, it asks the core.
- **Edit task files.** Every change goes through the core, which takes the task's lock.
- **Do the work of a phase.** It does not plan, build, verify or publish.
- **Run agents, in its first versions.** Starting a phase from the app belongs with the unattended driver; see the open decisions.

## Constraints

| Constraint | Why |
|---|---|
| Native and lightweight; no Electron | It stays open all day and should cost little to run. |
| Built on `factory-core` directly | One implementation of the rules. The app links the library; it does not shell out to the `factory` binary. |
| Lives in this repository, at `apps/desktop` | One workspace, so the app and the command line change together. |
| Works next to the command line and agents | They all write the same task files at any time. The core writes atomically and locks per task; the app must expect a file to change under it. |
| Local only | No server, no account, no network of its own. Task state is on disk in `~/.factory/`. |

The toolkit is Tauri 2: a small Rust shell over the system WebView, with the core linked into it. The front end inside it is React with TypeScript, built with Vite.

## How it fits the core

- **Reads:** the app watches `~/.factory/` and redraws when a task file changes. It shows the core's read models (`views`), the same ones the command line prints.
- **Writes:** each action is a thin command that validates its input, takes the task's lock and calls the same service as the command line's verb.
- **Wiring:** `factory_core::wiring::Services` builds every service for one repository. The app opens one per project.

### What the core still needs for the app

| Need | For |
|---|---|
| ~~List the projects under `~/.factory/`, each with its repository path~~ | Done: `wiring::project_finder()`. |
| ~~Read a project's tasks without being inside its repository~~ | Done: `wiring::task_finder(project)`. Acting on a project (the human verbs) still needs its full services. |
| Read a task's plan, questions and verification report as data | S6, S7. Today agents read these files themselves. |
| The history as a read model in the core | S5. It is in the command line crate today. |
| ~~A rule for which files to watch~~ | Done: each project's tasks folder. |

## What depends on work not done yet

The app shows what the factory records, so three things wait on the decoupling work in [tooling-coupling.md](tooling-coupling.md):

- **Questions (S7, A4):** the format of a question, its options, and how an answer refers to them are not settled. Until they are, the app shows the question file as text and takes a free-text answer.
- **The plan (S6):** it is an OpenSpec change today. If planning stops depending on OpenSpec, what "the plan" is will change.
- **The review verdict:** a verdict can come from a comment on the pull request. Giving it from the app is a natural addition once the core, not a skill, receives verdicts.

Everything else (projects, the board, task detail, the human verbs, notifications) rests on parts that are stable.

## Open decisions

| Decision | Notes |
|---|---|
| Platforms | macOS first is assumed. Whether Linux and Windows matter is not decided. |
| Where a human reviews a plan | Rendered in the app, or opened in an editor, or both. |
| How notifications are delivered | System notifications, a menu bar item, or both. |
| Whether the app starts phases | Later it could start the agent for a phase, as the unattended driver will. Not in the first versions. |
| How a project is added | Only through `factory init` in a terminal, or also from the app by picking a folder. |
| Pull request and CI state on a card | Needs `gh` calls, which are slow and need the network. Whether the app shows them, and how often it asks. |
| Distribution | Built from source at first. Signing and updates are undecided. |

## Where the code is

`apps/desktop`, a member of the workspace that is left out of its default members, so `cargo build` and `cargo test` at the root do not compile it.

| Path | What it holds |
|---|---|
| `src-tauri/src/commands/` | The app's entry points: one thin Tauri command per thing the front end asks for. A command validates its input, calls the core and returns one of the core's views. Its tests call the command's logic with real files in a temp directory. |
| `src-tauri/src/watcher.rs` | Watches every project's tasks folder and tells the front end when something changed. It does not watch the worktrees next to them, which change constantly while agents build. |
| `src-tauri/src/lib.rs` | Registers the commands, starts the watcher and the app. |
| `src/api/` | Typed wrappers over the commands. The only place the front end calls the back end. |
| `src/board/` | The screens: the list of tasks waiting on the human, and a project's board with a column per phase. |

To run it:

```bash
cd apps/desktop && npm install && npm run tauri dev
```

To test its Rust side: `cargo test -p factory-desktop`.

To work on the screens without the app, run `npm run dev` and open the page in a browser: outside the app's window the front end shows a fixed sample board.

## A possible order

Each step is usable on its own.

1. **Skeleton:** the app opens and lists the projects. Done.
2. **Read-only board:** columns per phase, cards, live updates; the waiting list across projects. Done. The waiting list shows the commands to type, since the app cannot act yet.
3. **Task detail:** fields, history, the plan and the reports as text.
4. **Human verbs:** add, plan, approve, feedback, answer, cancel, remove.
5. **Notifications** when a task starts waiting on the human.
6. **After the decoupling work:** structured questions and answers, verdicts from the app, starting phases.
