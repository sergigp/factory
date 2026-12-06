# Implementation notes

Early thinking on how the factory works, kept up to date as it is built. [how-it-works.md](how-it-works.md) describes what exists, with diagrams. The "what" is defined in [phases.md](phases.md).

## Binary, skills and driver

The factory is packaged the way OpenSpec is: a binary for everything deterministic, plus commands and skills that agents use. It has three parts with strictly separate jobs.

- **The binary** (`factory`) is deterministic code. It owns task state, the transition table, gates and round caps, and it refuses illegal moves. It never judges the work.
- **Skills and commands**, one per phase, teach an agent how to do that phase. They wrap the existing tooling and end by reporting an outcome to the binary. The agent makes every decision inside the phase: which task to do next, how to fix a failing test, whether a finding is risky.
- **The driver** is whatever says "do the next phase". It is swappable, because the rules live in the binary whoever drives.

The binary routes; the agent decides. An agent is bad at limiting itself, so caps and gates belong to the binary. A script cannot judge code, so judgement belongs to the agent.

### Binary verbs

The verbs as they are today. [openspec/specs/cli](../openspec/specs/cli/spec.md) is the reference.

| Verb | What it does |
|---|---|
| `factory init` | Sets the factory up for a repository: writes the project's `config.toml` in the factory's home. Nothing is written inside the repository. |
| `factory projects` | Lists the projects the factory knows. |
| `factory config` | Shows the configuration in effect, so an agent never needs to know where it is stored. |
| `factory add "<description>"` | Creates a task record in Backlog. The slug is derived from the description, or given with `--slug`. |
| `factory edit <task> "<description>"` | Rewrites the description of a task in Backlog, and only there. A new description clears the title, which the title agent makes again; the same one changes nothing. |
| `factory list [--waiting]` | Lists tasks with their phase and, if blocked, why. The first "board". `--waiting` keeps only the tasks whose next move is a human's. Tasks closed or cancelled before today are left out. |
| `factory list --archived [--sort newest\|cost\|longest] [--offset N] [--limit N]` | Lists the tasks closed or cancelled before today, newest first (or most expensive, or most agent time, first), a page at a time: date, outcome, pull request, agent time, cost, slug and title; a last line says the next `--offset` when more are left. |
| `factory status <task>` | Shows a task's phase, why it is blocked if it is, failed gates, worktree, branch, the folder with its files, the note it entered its phase with, who makes the next move, and the next legal commands, written out in full. |
| `factory history <task>` | Shows everything that happened to a task, oldest first. |
| `factory log <task>` | Shows the task's timeline: its history merged with its agent sessions, failed runs and gate rounds, oldest first. |
| `factory run [<task>] [--follow]` | Asks the server to start the task's agent now, ahead of the queue. The server's scheduler starts the agents by itself; this is for one task at once, or while the scheduler is paused. The server drives the task while the next move is an agent's: starts a fresh agent for its phase, waits for it, acts on what it reported, and goes on. Without a task, resumes the scheduler. A preflight, the project's readiness, refuses to start anything while the project misses something (`project-not-ready`). |
| `factory scheduler status\|pause\|resume` | Shows the server's scheduler, and stops or lets it start agents, for every project or for the one named with `--project`. |
| `factory instructions <task>` | Prints what the agent of the task's current phase is told. |
| `factory plan <task>` | Backlog to Planning: creates the task's worktree and branch. |
| `factory build <task>`, `factory feedback <task> "<text>"` | The human verdict on a plan: start the build, or send it back. |
| `factory report <task> <outcome> [--reason] [--complexity <low\|medium\|high> --complexity-reason "<text>" [--deploy-steps] [--manual-rollback]]` | Records the outcome an agent reports for the current phase, the last thing it does. `needs-human` blocks the task at once; `done` and `plan-gap` wait for whoever started the agent to act on them. `plan-gap` and `needs-human` need a reason. The risk flags go with `done` in publishing and revise, and decide the merge route. |
| `factory gate <task>` | Runs the current phase's gate without moving the task. Exits non-zero if it fails. |
| `factory advance <task>` | Acts on the reported outcome: checks the gate itself, then moves the task, or counts a failed round. |
| `factory answer <task> [Q1=<answer>…] ["<text>"]` | Records the answers to the task's questions and the decisions on its findings (`F2=fix`), unblocks the task and resets the rounds. While a question is open or a finding still waits for a decision, the task stays blocked. |
| `factory question add\|list <task>` | The agent asks a question; anyone lists what the task asked, with the answers. See [playbooks.md](playbooks.md#questions). |
| `factory finding add\|list\|fixed <task>` | The agent records what verification found, lists it (`--markdown` renders the verification report), and marks a decided fix as done. See [playbooks.md](playbooks.md#findings). |
| `factory comment <task> <comment-id> <done\|question\|follow-up\|finding> --note "<line>" [--reply "<text>"]` | The revise agent records what it did with a comment of the pull request; with `--reply` the factory posts the answer in the comment's thread. `factory comments <task>` lists them with their outcomes. |
| `factory route <task> <human\|auto>`, `factory approve <task>` | A person forces or relaxes the merge route, and approves a `human` route (an `/approve` comment on the pull request). |
| `factory close <task>` | Review or Merging to Closed, once the pull request is merged: removes the worktree and the branch. The factory closes the tasks it merged, or saw merged on GitHub, by itself; this is for one it left, such as a task blocked in Merging by uncommitted files. |
| `factory cancel <task> [--force]` | Closes the open pull request and removes the worktree. The branch is kept, so committed work can be recovered. Uncommitted files stop the cancel unless `--force`. |
| `factory remove <task>` | Deletes the record of a backlog, cancelled or closed task, which frees its slug. |
| `factory serve` | Starts the factory server, which every other verb is a client of, and which runs the agents. |

`factory plan` is named after its phase because it starts it. The agents' phases have no verb of their own: the server starts whichever one the task is in, by itself or when `factory run` asks. `build` is named after the phase it starts too. `feedback`, `answer` and `cancel` are human verdicts, and `report`, `gate` and `advance` are the protocol agents use, so they keep their names.

Every verb accepts `--json`; with it, an error is printed as `{"error": "..."}`. Outcomes are `done`, `plan-gap` and `needs-human`; the binary refuses one that the task's phase does not have.

Gates the binary checks today:

| Phase | Gate |
|---|---|
| Planning | The checks the project declared for planning (for example, that the plan validates). None declared, no gate. |
| Building | The work is committed (nothing uncommitted in the worktree, and commits ahead of the base branch); the checks declared for building (for example, that every task of the plan is ticked); the build, test and lint commands pass. |
| Verification | The work is committed; no finding waits for a human's decision or for a decided fix; the checks declared for verification; the build, test and lint commands pass again, since verification may edit code. |
| Publishing | The branch has an open pull request; the checks declared for publishing (for example, that CI is green). |
| Revise | The work is pushed; every comment of the round has an outcome; findings settled; the checks declared for revise; the build, test and lint commands pass. |

Review and Merging have no gate: the server's scheduler watches the task's pull request every `[review] poll_secs` and makes their moves itself (see [how-it-works.md](how-it-works.md#watching-pull-requests)).

### Drivers

| Driver | How it works | When |
|---|---|---|
| A human in an agent session | Types the command for the next phase, as with OpenSpec today. | From the start. |
| An orchestrating agent | Loops over `factory status` and starts a subagent per phase. | When typing the next command gets tedious. |
| The factory server's scheduler | Starts an agent for every task that waits on one, up to a limit, with nobody starting each run: a headless agent session per phase, until the task waits on a human. `factory run <task>` asks it for one task now. | Built: [server.md](server.md#running-agents). |

An agent as driver is safe because it can only pick the next legal step. An agent never decides whether a gate passed or whether a cap applies.

Later drivers reuse the same verbs and skills, so nothing built for an earlier driver is thrown away.

## Stack

- **Requirement:** the board UI is lightweight and native. No Electron.
- **Decided:** the core in Rust, as a library plus the `factory` binary. Phases and outcomes as enums with exhaustive matching fit the transition table.
- **Decided:** the board is Tauri 2 with a React and TypeScript front end. Tauri uses the system WebView rather than bundling a browser, and the same front end runs in a browser.
- **Decided:** the factory becomes a server, `factory serve`, and every front end a client of its HTTP API ([server.md](server.md)). The UI holds no logic, so it does not care where the core runs.

### Repository layout

One Cargo workspace holds every front end, so the command line and the desktop app are built on the same code and can be worked on in parallel.

- `crates/factory-core`: the library. Domain, storage and adapters, the read models both front ends show (`views`), the composition root (`wiring::Services`), which builds every service and owns the per-task lock, and the API (`api`): a `Command` per verb that changes state and a `Query` per verb that reads, sent to `Api` with a `ProjectSelector` (the caller's directory, or a project's name). It answers with a view (`Reply`) or an `ApiError` carrying the error's code. What the services reach outside the factory's files (time, git, GitHub, the shell, agents) comes from a `Wiring`, so tests run the API over a temp directory and fakes.
- `crates/factory-server`: `factory serve`. The API over HTTP with `axum` (`http`, one route per verb, under `/api/v1`), the event stream (`events`), and `Factory`, which runs a command and publishes what it changed. The agent scheduler (`scheduler`), which starts the agents and serves `factory run`. See [server.md](server.md).
- `crates/factory-cli`: the `factory` binary. It parses arguments, sends one command or query through a `Transport` (`cli::client::Client`) and prints the view. The binary's transport is HTTP to the factory server (`HttpTransport`, with `ureq`); the tests' one calls the API in-process (`InProcessTransport`). `serve` starts the server. `run` and `scheduler` go to the server's scheduler, not to the core's API.
- `apps/desktop`: the desktop board, described in [desktop-app.md](desktop-app.md). A member of the workspace but not a default member, so building and testing the core and the command line stay fast.
- The core's fakes, temp-directory helpers and shared test values (`test_support`) are behind its `test-support` feature, for the tests of the crates built on it.

### How the UI talks to the core

Through the factory server, as designed in [server.md](server.md):

- **Reads:** the UI asks the server's API and redraws on its events. Logs are streamed by the server.
- **Writes:** the UI never edits task files. Each move is a request the server turns into the same core call as the binary's verb, so every move passes the transition table and the gates.
- **Writers:** the server is the only writer of the task files: the command line, the agents and the app all go through it. The core still writes each file atomically and takes a lock per task; the locks cost nothing.

## State

State is split into four layers, each with one owner.

| Layer | What it holds | Lives in | Written by |
|---|---|---|---|
| Task state | phase, why it is blocked, round counters, PR link, note, comment, history | task file | binary only |
| Work state | code, commits, ticked tasks, the OpenSpec change | the worktree | agent |
| Conversation | what the agent was thinking, questions it asked | the agent session | agent runtime |
| Phase outcome | result of the phase, with reason, questions or verdict | task file, with the task's history | agent, through `factory report` |

Consequences:

- **A crash loses nothing.** The worktree has the work and the task file has the phase, so a fresh agent starts again in the same phase.
- **The outcome is the contract** between agent and binary. The binary trusts only that and the gate results.
- **Task files live outside the repository**, in the factory's home, one project per repository.

### Layout

The factory writes nothing inside a repository, so a team is not made to see it. Each repository is a project in the factory's home, `~/.factory/<project>/`, named after the repository's directory. `FACTORY_HOME` replaces `~/.factory`.

- `config.toml`: the repository's absolute path, its build, test and lint commands, the playbook of each phase, its base branch and optionally its worktrees directory. The path is the project's identity: a second repository with the same directory name is refused.
- `tasks/<slug>/task.json`: the description, phase, why it is blocked, failed gates, reported outcome, pull request link, worktree path, the note the task entered its phase with, and the full history. `findings.json` (what verification found, see [playbooks.md](playbooks.md)), `questions.json` (what the task asked and the answers), `comments.json` (its pull request's comments and their outcomes), `exploration.md` (planning's notes) and `logs/` sit next to it.
- `worktrees/<slug>/`: the task's worktree, outside the repository so its tools never see a second copy of the code. `worktrees_dir` in the config changes the place.
- One slug names the task, its worktree, its branch and its OpenSpec change.

In this repository, the phase skills live under `skills/` in the root, where they can be reviewed. The five phase skills are compiled into the binary, which sends the current phase's skill as the agent's prompt (`factory instructions <task>` prints it). Linking them into `~/.claude/skills/` is only for driving a task by hand from an agent session.

### Skills, not commands

Phase instructions are skills, one per phase and named after it: `factory-plan`, `factory-build`, `factory-verify`, `factory-publish`, `factory-revise`, plus `factory-next`, the driver for a session run by hand. OpenSpec made the same move, from per-tool command files to skills, because skills are read by many agents while commands need a different format and location per tool. A narrow description ("use when a factory task is in `building`") keeps a skill from starting on its own.

## What happens per phase

1. The driver starts the phase's skill in a fresh agent session, every time, also when the task resumes after an answer.
2. The agent does the work and reports an outcome with `factory report`.
3. The binary checks the gate itself.
4. The binary applies the transition and updates the task file, or refuses.

## Principles

- **Rules in deterministic code, not in a prompt.** The transition table, gates and caps are enforced by the binary.
- **Fresh session per phase.** Verification in particular must not share context with building. An orchestrating agent uses a subagent per phase.
- **Objective gates before trust.** Build, tests, lint and the checks each phase declares are run by the binary. An agent saying "done" is not enough.
- **Bounded loops.** Every loop has a cap, and reaching it blocks the task.
- **Allowlisted permissions** for unattended runs, rather than skipping permission checks.
- **Logs per phase:** transcript, duration, outcome. These are also the data for deciding later what can be trusted to run without review.
- **Resumable.** Re-running a task skips what has already passed.

## Starting a task

A task starts from a description of what is wanted.

1. `factory add "<description>"` creates the task record in Backlog.
2. Starting the task creates its worktree and branch and opens the planning agent there with the description.
3. Planning runs in rounds with nobody present. A round explores the task and ends with a batch of questions for a human, or with the plan. How a round is done is the project's planning playbook; the first one starts from the OpenSpec explore and propose flows.
4. When the plan validates, the task moves to Ready to build and waits for approval.

## Needs human: the question loop

An unattended agent cannot ask a question interactively:

1. The agent records each question with `factory question add` and reports a needs-human outcome.
2. The binary blocks the task and leaves the phase unchanged.
3. A human answers by id with `factory answer`, every question, even if only with the recommendation. Until every question is answered the task stays blocked.
4. The driver runs the phase again; the agent reads the answers from the factory.

Every agent phase works this way, planning included. Verification asks through its findings instead, decided with the same `factory answer` (`F2=fix`). The shapes are in [playbooks.md](playbooks.md).
