# How it works

A walk through the factory as it is built: what happens when you type a command, how the binary drives a task with agents, what each agent is told and what the binary checks. The rules themselves are in [phases.md](phases.md). The server, with every front end as its client, is in [server.md](server.md).

## Principles

The binary routes; the agent decides. An agent is bad at limiting itself, so caps and gates belong to the binary. A script cannot judge code, so judgement belongs to the agent.

- **Rules in deterministic code, not in a prompt.** The transition table, gates and caps are enforced by the binary.
- **A fresh agent session per phase,** so verification never shares context with building.
- **Objective gates before trust.** Build, tests, lint and the checks each phase declares are run by the binary. An agent saying "done" is not enough.
- **Bounded loops.** Every loop has a cap, and going past it blocks the task.
- **Allowlisted permissions** for unattended runs, rather than skipping permission checks.
- **Logs per phase.** They are also the data for deciding later what can run without review.
- **A crash loses nothing.** The worktree has the work and the task files have the phase, so a fresh agent starts again in the same phase.

You add a task as a description; the factory plans it, asking you questions along the way, and once you approve the plan it builds, verifies and publishes it, then takes the pull request through review to merged. The project's planning playbook decides the plan's format. The aim is not to automate everything: automation grows step by step, and a human gate is removed only when the data shows it is no longer catching anything.

State is split by owner:

| State | Lives in | Written by |
|---|---|---|
| The task: phase, why it is blocked, rounds, pull request, history, questions, findings | the task files | the binary only |
| The work: code, commits, the plan | the worktree | the agent |
| The conversation | the agent session | the agent runtime |
| The phase outcome | the task file, with its history | the agent, through `factory report` |

## The parts

The binary keeps the rules; agents do the work of a phase. Nothing an agent says is trusted without the gate.

```mermaid
flowchart TD
    human["You<br/>add, plan, answer, build, approve, route, run"]
    agent["Agent of a phase<br/>status, question, finding, comment, report"]
    cli["factory-cli<br/>one thin command per verb"]
    server["factory serve<br/>the API over HTTP"]
    core["factory-core<br/>phases, transitions, gates, round caps"]
    store["Task store<br/>JSON in ~/.factory"]
    git["git<br/>worktree and branch"]
    checks["Shell checks<br/>build, test, lint"]
    gh["gh<br/>pull requests"]
    claude["claude -p<br/>one process per phase"]

    human --> cli
    agent --> cli
    cli -- HTTP --> server
    server --> core
    core --> store
    core --> git
    core --> checks
    core --> gh
    server -- "scheduler, through the core" --> claude
    claude -. is .-> agent
```

- `crates/factory-cli` parses the verb (`src/cli/mod.rs`), sends it to the factory server as one HTTP request (`src/cli/<verb>.rs`), and prints the view it answers with.
- `crates/factory-server` is `factory serve`: it turns each request into a command or a query of the core's API, answers with the view or the refusal, and tells whoever listens to `GET /events` what changed. Its scheduler starts the agents.
- `crates/factory-core/src/api` is the one way in: it finds the project (the repository you are in, or the one named with `--project`) and calls one service. A command that changes a task holds that task's lock while it does; `add` holds the creation lock, since the task does not exist yet; a query takes no lock.
- `crates/factory-core/src/wiring.rs` builds every service for that project.
- Nothing is written inside the repository: a project lives in `~/.factory/<project>/`.

## What a command does

Every command that changes a task has the same shape: lock, load, a pure transition on the task, side effects, atomic save. `factory plan` as the example:

```mermaid
sequenceDiagram
    participant You
    participant CLI as factory-cli
    participant Server as factory serve
    participant Api as core API
    participant Core as TaskPlanner
    participant Disk as ~/.factory
    participant Git as git

    You->>CLI: factory plan add-due-dates
    CLI->>Server: POST …/tasks/add-due-dates/plan, with your directory
    Server->>Api: Command::Plan
    Api->>Git: git rev-parse (find the main checkout)
    Api->>Disk: lock tasks/add-due-dates.lock
    Api->>Core: plan(slug)
    Core->>Disk: read config.toml
    Core->>Disk: read tasks/add-due-dates/task.json
    Note over Core: Task::plan, in memory:<br/>must be in backlog, moves to planning,<br/>adds a history entry
    Note over Core: the project's readiness:<br/>not ready fails with project-not-ready
    Core->>Git: git worktree add -b add-due-dates
    Core->>Disk: write task.json.tmp, rename over task.json
    Core-->>Api: the task
    Api-->>Server: the task's view
    Server-->>CLI: the view, as JSON
    Note over Server: event: changed
    CLI-->>You: the task's status
```

Nothing is saved before the last step. If the project is not ready or git fails, the task is still in the backlog.

## What you type, and what runs

Your commands only change the task's state. The server starts the agents: whenever a task's next move is an agent's, its scheduler starts one and drives the task for as long as the next move stays an agent's. Nothing has to be typed for that, and nothing has to stay open in a terminal.

```mermaid
stateDiagram-v2
    direction TB
    [*] --> backlog: you: factory add
    backlog --> planning: you: factory plan
    planning --> ready_to_build: agent reports done, gate passes
    ready_to_build --> building: you: factory build
    ready_to_build --> planning: you: factory feedback
    building --> verification: agent reports done, gate passes
    building --> planning: agent reports plan-gap (blocked)
    verification --> publishing: agent reports done, gate passes
    verification --> planning: agent reports plan-gap (blocked)
    publishing --> review: agent reports done, gate passes
    review --> revise: watch finds comments, conflicts or red CI
    revise --> review: agent reports done, gate passes
    review --> review: watch rebases a branch only behind
    review --> merging: watch finds it ready for its route
    merging --> review: not ready any more, or merge failed (blocked)
    merging --> closed: factory merges, removes worktree and branch
    review --> closed: merged or closed on GitHub
    closed --> [*]
    ready_to_build: ready-to-build
```

In planning, building, verification, publishing and revise an agent works, started by the server. Any of them can also stop **blocked**: the task stays in its phase with a reason, until you run `factory answer`. In review and merging no agent works: the server watches the task's pull request (see [Watching pull requests](#watching-pull-requests)). A task stored in the old terminal phase is read as review, and watched like any other.

```mermaid
sequenceDiagram
    actor You
    participant F as factory serve
    participant A as claude -p (a fresh one each time)

    You->>F: factory plan <task>
    F->>A: planning, round 1
    A-->>F: questions, report needs-human
    F-->>You: stops: blocked, questions to answer

    You->>F: factory answer <task> Q1=a
    F->>A: planning, round 2
    A-->>F: plan committed, report done
    Note over F: gate: plan validates
    F-->>You: stops: ready-to-build

    You->>F: factory build <task>
    F->>A: building
    A-->>F: report done
    Note over F: gate: committed, build, test, lint
    F->>A: verification
    A-->>F: findings recorded, report done
    Note over F: gate: findings settled, build, test, lint
    F->>A: publishing
    A-->>F: PR opened, report done
    Note over F: gate: pull request open
    Note over F: review: watch the pull request every poll_secs
    F->>A: revise round 1: a comment
    A-->>F: factory comment with a reply, pushed, report done
    Note over F: gate: pushed, comments answered, build, test, lint
    Note over F: review: green, mergeable, route auto
    F->>F: merging: gh pr merge, remove worktree and branch
    F-->>You: closed
```

On a `human` route the task stops in review instead, waiting for your approval: `factory approve <task>` (or an approval on GitHub), and the next watch merges it.

Each agent is a separate process with an empty context. It knows nothing of the previous one: everything it needs is on disk, in the task's record, its worktree and its files.

### The scheduler

The scheduler is part of the server (`crates/factory-server/src/scheduler`). When the server starts, after every event, and at least every `pass_interval_secs` seconds (`[server] pass_interval_secs`, 10 by default and at most 3600: it catches a task another process let go of), it lists the tasks whose next move is an agent's and that no agent runs, the one whose last change is oldest first, and starts a run for each while fewer than `max_agents` are at work (`[server] max_agents` in `~/.factory/server.toml`, 3 by default). A run is one task driven on a thread of its own, as described below, until its next move is not an agent's.

| You type | What the scheduler does |
|---|---|
| nothing | Starts an agent for every task that waits on one. |
| `factory scheduler status` | Says whether it is paused, what runs and what waits. |
| `factory scheduler pause [--project <p>]` | Starts no agent, for every project or for one. An agent at work finishes its phase, and the task's next phase waits. Kept in `~/.factory/scheduler.json`, so a restart does not forget it. |
| `factory scheduler resume [--project <p>]` | Starts agents again. Without `--project` it also ends a wait for the Claude usage limit. |
| `factory run <task>` | Starts that task now: ahead of the others, past `max_agents`, and whatever is paused or however long the usage limit still holds. Its run still takes one of the `max_agents` places: it jumps the queue, it does not add a place. With `--follow` it stays and prints what happens to the task until its next move is not an agent's. |
| `factory run` | The same as `factory scheduler resume`. |
| the board's Queue dialog | Lists what runs and what waits, across every project, in the order agents take the tasks. Dragging a waiting task onto another (or its "Move up" / "Move down") puts it in that place, and the scheduler takes the tasks in that order; tasks that start waiting later go after them. A task keeps its place only while it waits: once an agent takes it, or it stops waiting on one, its place is forgotten. Kept in `~/.factory/scheduler.json`, so a restart does not forget it. |

A task whose agent cannot be started, or whose run ends in an error, does not stop the others: it stays in the queue with why (`factory scheduler status`), and the scheduler leaves it alone until the task changes, or until `run` or `resume` asks again. The tasks of a project that is not ready (the preflight below) are passed over with the same why, which their task views also carry as `problem`, but nothing is recorded against them: the scheduler starts them by itself once the project is ready, and sends `changed` for the project whenever its readiness changes.

**The Claude usage limit.** Every agent shares one Claude account, so when its usage limit is reached every session ends at once. The factory reads it from the session's own log (the last `result` line has `"api_error": "usage_limit_reached"`; the reset time is the `resetsAt` of the last `rejected` `rate_limit_info`): the session ended "the agent hit the Claude usage limit, which resets at <time>". Such a session that left nothing counts no round and changes nothing on the task, and its run ends after that phase. The scheduler then starts no agent from the queue, and lets no run go on to its next phase, until the reset time (15 minutes from then when the log gives none, or one already past); the first pass after it starts the queue again. The wait is kept in `~/.factory/scheduler.json`, so a restart keeps waiting. `factory scheduler status` shows it as a `limit:` line, and the board as "Waiting: the Claude usage limit resets at <time>". To try before then, `factory run <task>` starts a task anyway, and `factory scheduler resume` (or `factory run`) without `--project` ends the wait.

### Watching pull requests

On each pass, after starting what it can, the scheduler also watches the pull request of every task in review or merging, blocked or not, that no run holds and that it last watched at least `[review] poll_secs` seconds ago (60 by default). It does so one task at a time, without taking one of the `max_agents` places, and even while it is paused. There are no webhooks: a watch reads the pull request with `gh` from the main checkout (its state, head commit, mergeability, how far behind it is, the checks of the head commit, changed files, labels, reviews and comments), stores its comments in the task's `comments.json`, and then:

| The pull request | The watch |
|---|---|
| merged or closed on GitHub | removes the worktree and branch; the task is closed (`merged outside`, `pull request closed`) |
| conflicts, a red check, or comments waiting for an outcome | moves the task to revise with every reason at once (`revise: rebase, ci, comments`), and asks for another pass so its agent starts; past `[review] max_rounds` it blocks the task in review instead |
| only behind its base branch | rebases the branch onto it in the worktree and pushes with `--force-with-lease` (`rebased`), with no agent and no round; a rebase that stops on a conflict is aborted and becomes the `rebase` reason |
| checks pending, or mergeability not computed yet | nothing: the task waits (`waiting_for` `checks` or `mergeability`) |
| green, mergeable, up to date, no comment waiting, and approved after the last push if the route is `human` | moves the task to merging and merges it in the same watch: `gh pr merge` with `[merging] method`, pinned with `--match-head-commit`, then the close cleanup (`merged: <method>`) |

Each watch also decides the merge route (see [phases.md](phases.md#routes)) and keeps the `route:auto` or `route:human` label in step. A watch saves the task only when something changed, and publishes `changed` for a task it moved. One that fails (`gh` or `git` failing) leaves the task as it was and is recorded as its `problem`, and tried again at the next due watch. `factory run <task>` on a task in review or merging watches it at once.

What happened to a task and what the factory did with it is in its timeline: `factory log <task>` (`--json` for the entries as data, `GET …/tasks/<task>/timeline`). It merges the task's history with its agent sessions, each with how it ended, how long it ran and what its agent reported, and with the task's factory log: the runs that could not start or failed, and each gate round with its checks. Oldest first.

Each run says what it does as events (`GET /api/v1/events`): `agent-started` and `agent-finished` around each session, `changed` after every move it makes on the task, `waits-on-human` when it leaves the task to you, and `run-failed` when it could not start the task or ended in an error and recorded the task's `problem`. While an agent runs a task, its view says since when (`agent_started_at`; `agent: running since <time>` in `factory status`). `GET …/tasks/<task>/logs?follow=true` sends a session's log line by line while the agent writes it.

## One phase run

What a run does for each phase (`TaskRunner` in `crates/factory-core/src/domain/services/task_runner.rs`):

```mermaid
flowchart TD
    preflight{"Preflight, once:<br/>is the project ready?"}
    refuse["Fail with what is missing<br/>nothing is started"]
    whose{"Whose move is it?"}
    stop["The run ends:<br/>the task is yours, or done"]
    start["Record 'agent started'<br/>(short task lock)"]
    spawn["Spawn claude -p in the worktree<br/>prompt, allowlist, timeout, log file"]
    work["The agent works, runs factory gate<br/>to check itself, then<br/>factory report done, and exits"]
    settle{"The agent exited.<br/>What is on the task?"}
    nothing["Nothing to do"]
    advance["The binary runs the gate<br/>passes: next phase<br/>fails: count a round"]
    stall["Count a round: 'agent stalled'<br/>past the cap: blocked"]

    preflight -- something is missing --> refuse
    preflight -- all there --> whose
    whose -- an agent's --> start
    whose -- a human's, or nobody's --> stop
    start --> spawn --> work --> settle
    settle -- "it is blocked<br/>(the agent reported needs-human)" --> nothing
    settle -- "an outcome reported" --> advance
    settle -- "nothing at all" --> stall
    nothing --> whose
    advance --> whose
    stall --> whose
```

The agent only says how its phase ended (`factory report`). Checking that and moving the task is the binary's, after the agent is gone. An outcome that was reported and never acted on, as when a run was stopped right after its agent, is acted on by the task's next run without starting an agent. A run also ends between two phases when the scheduler was paused meanwhile, unless `factory run <task>` asked for it.

Whose move it is comes from the task alone (`Task::waits_on`):

| `waits_on` | When |
|---|---|
| `human` | backlog, ready-to-build, the task is blocked, or it is in review waiting for a person's approval |
| `agent` | planning, building, verification, publishing or revise, and not blocked |
| `pull-request` | review or merging otherwise: the next move depends on the pull request, and the scheduler's watch makes it |
| `nobody` | closed or cancelled |

Two locks, both files next to the task's folder:

| Lock | Held | Why |
|---|---|---|
| `tasks/<slug>.lock` | only while a command changes `task.json` | Two writers never overwrite each other. |
| `tasks/<slug>.run.lock` | for the whole of a run | One agent per task. The system frees it when the server's process ends, however it ends. |

The task lock is not held while an agent works, which is why the agent's own `factory report` is not kept waiting.

**The preflight** runs before the first agent of a run, so a task does not get three phases in and then stop on something that was knowable at the start. It is the project's readiness, the same check `plan` and `build` make before they change anything: it fails with `project-not-ready`, naming everything missing, unless `git`, the agent's command and every program the project's checks and commands run are found, `gh` is logged in (`gh auth status`, given up after 5 seconds; its answer is kept for a minute), `timeout_minutes` is at least 1, and every agent phase, not only the ones still ahead of the task, has a usable playbook.

**Each agent** runs with `FACTORY_SERVER` set to the server's own address on its machine, so its `factory report` reaches the server that started it, and in a process group of its own, so only the server stops it.

**Stopping the server** (SIGTERM, Ctrl-C in its terminal, or closing that terminal) stops its agents: each is asked to end, with whatever it started, and what is left of them after a few seconds is killed. The work stays in the worktree, the task stays in its phase with nothing counted against it, and the scheduler starts a fresh agent for it when the server is back.

## What an agent is told

```mermaid
flowchart TD
    subgraph prompt["The prompt, built by the binary"]
        brief["Which task, which worktree,<br/>nobody is present"]
        skill["The phase skill<br/>compiled into the binary"]
    end
    session["claude -p, cwd = the worktree<br/>empty context, allowlisted tools"]
    subgraph reads["What the agent then reads by itself"]
        status["factory status --json<br/>note, comment, failed checks, attachments"]
        pb["The playbook file<br/>how this project does the phase"]
        questions["factory question list<br/>your answers"]
        work["The plan and the code<br/>in the worktree"]
    end
    report["factory gate, then<br/>factory report &lt;outcome&gt;<br/>done, plan-gap or needs-human"]

    prompt --> session --> reads --> report
```

`factory instructions <task>` prints the exact prompt. Three layers, each with a different owner:

| Layer | Where | Says |
|---|---|---|
| Skill | `skills/factory-<plan\|build\|verify\|publish\|revise>/SKILL.md`, compiled into the binary | The protocol: read the status, nobody is present, never push in building, check with `factory gate`, end with `factory report` and stop. |
| Playbook | `~/.factory/playbooks/<name>.md`, declared per phase in the config | How this kind of project does the work. |
| Allowlist | `allowed_tools` in the phase's `[<phase>.agent]`, else `[agent]`'s; `tools` and `mcp_servers` the same way | What the process may use at all. Anything else is refused, and the agent works around it or reports needs-human. `tools` and `mcp_servers`, when set, limit what is loaded into its prompt. |

| Phase | Skill | Playbook of the Rust set | Leaves |
|---|---|---|---|
| planning | `factory-plan` | `openspec-plan` | The plan committed, or questions and `exploration.md` |
| building | `factory-build` | `rust-build` | Code and tests committed |
| verification | `factory-verify` | `rust-audit` | Findings recorded, fixes committed |
| publishing | `factory-publish` | `pr-with-evidence` | Branch pushed, pull request open, its complexity reported |
| revise | `factory-revise` | the library's revise playbook | Every comment of the round given an outcome (`factory comment`), fixes pushed |

In revise the prompt also carries the round: `Revise round <n>: <reasons>`, then each comment of the round with its id, author, file and line, and body.

The allowlist an agent gets is its phase's configured list (the phase's own, which replaces `[agent]`'s, or `[agent]`'s) plus `Bash(<program> *)` for the program of every command the project declared (`[commands]` and the phases' `checks`), since the agent runs those to check its own work. `factory config` shows the result.

## What the binary checks

An agent ends its phase with one of three outcomes:

| Outcome | Means | The binary then |
|---|---|---|
| `done` | The phase's work is finished. | runs the gate; moves the task only if it passes |
| `needs-human` | It cannot go on without a person. | blocks the task in its phase, with the reason |
| `plan-gap` (building, verification) | The plan is wrong or incomplete. | sends the task back to planning, blocked |

With `done` in publishing and revise the agent also reports the pull request's risk: `--complexity <low|medium|high> --complexity-reason "<text>" [--deploy-steps] [--manual-rollback]`. It is stored once the gate passes and decides the merge route.

There is no "failed": an agent that cannot finish reports `needs-human`, and one that is wrong about being done, crashes or runs out of time is caught by the gate and the round caps.

The checks are all run by the binary, in the worktree, when an outcome of `done` is acted on. "Declared" comes from the project's `config.toml`.

| Phase | Built in | Declared | Failed rounds allowed |
|---|---|---|---|
| planning | questions answered | the phase's `checks` (for example `plan validates`) | 2 |
| building | questions answered, work committed | the phase's `checks`, then `build`, `test`, `lint` | 2 |
| verification | questions answered, work committed, findings settled | the phase's `checks`, then `build`, `test`, `lint` | 2 |
| publishing | questions answered, pull request open | the phase's `checks` | 1 |
| revise | questions answered, work pushed, comments answered, findings settled | the phase's `checks`, then `build`, `test`, `lint` | 2 |

Review ⇄ revise has its own cap: `[review] max_rounds` revise rounds (3 by default), then the task is blocked in review.

- **Questions answered:** an agent that asks something must stop and report needs-human, not report done.
- **A round** is a failed gate, or an agent that ended and left nothing (it crashed, ran out of time, or just stopped). Past the cap the task is blocked. An agent that hit the Claude usage limit counts no round: the factory waits for the limit to reset instead.
- Before anything is started: the preflight, the project's readiness.
- `factory gate <task>` runs the same checks without moving the task or counting a round. Agents run it before they report.

## Where it stops for you

| Stop | The task is | You do |
|---|---|---|
| Planning asked questions | blocked in planning | `factory answer <task> Q1=a …` |
| The plan is ready | in ready-to-build | read it, then `factory build <task>` or `factory feedback <task> "…"` |
| Verification needs a decision on findings | blocked in verification | `factory answer <task> F2=fix F3=leave …` |
| A round cap was reached | blocked in its phase | fix the cause, then `factory answer <task> "…"` |
| Building or verification found a plan gap | blocked in planning | `factory answer <task> "…"`, and planning runs again |
| The pull request's route is `human` | in review, waiting for approval | review it, then `factory approve <task>` (or approve on GitHub); the factory merges it |
| The review ⇄ revise round cap was reached, or the factory's merge failed | blocked in review | look at the pull request, then `factory answer <task> "…"` |
| The cleanup after the merge found uncommitted files | blocked in merging | commit or delete them, then `factory close <task>` |

After each of them the server goes on by itself: it starts the agents again, or watches the pull request again. `factory list --waiting` shows every task that waits on you, and `factory scheduler status` every task that waits on an agent.

**Images.** A screenshot often says more than the description: `--image <path>` on `factory add`, `factory answer` and `factory feedback` (repeat it for more), or paste, drop or pick them in the board's New task dialog, in the comment of an answer and in the plan's feedback. PNG, JPEG, GIF and WebP, at most 10 MiB each. An image can be attached only while the task waits on you (in the backlog, ready-to-build, or blocked), never while an agent works: it is kept in the task's folder, under `attachments/`, and never in its worktree. `factory status <task>` lists them, one `attachment:` line each, and `--json` as `attachments`, each with its `name`, `media_type`, `bytes` and absolute `path`: the agents open each `path` and look at it with the description.

## Where things are

```
~/.factory/
  playbooks/<name>.md                  the playbooks, shared by every project
  server.toml                          the server's config
  scheduler.json                       what the scheduler is paused for, until when the usage limit holds, and the queue order a move left
  <project>/
    config.toml                        base branch, playbooks, checks, commands, [agent]
    tasks/
      <slug>.lock, <slug>.run.lock     the two locks
      _creation.lock                   held by add, while the task does not exist yet
      <slug>/
        task.json                      phase, blocked, rounds, history; number (the task's short number in its project, given when it is added, or at server start to records stored without one); title, once the server's title agent made one (optional: a record without it is untitled)
        questions.json                 what the task asked, and your answers
        findings.json                  what verification found
        comments.json                  the pull request's comments, and their outcomes
        exploration.md                 planning's notes
        attachments/<NN>-<stem>.<ext>  the images you attached, numbered in the order attached (none: no folder)
        logs/factory.jsonl             what the factory did with the task: runs that failed, sessions' ends, gate rounds
        logs/agents/<time>-<phase>.jsonl  what each agent printed, one file per session
    worktrees/<slug>/                  the task's checkout, on branch <slug>
```

## Decisions

| Decision | Reason |
|---|---|
| One project per repository, many projects per factory | A task belongs to one repository; the board shows all of them. |
| A task is one worktree, branch, plan and pull request | A task is a deliverable; one name identifies all of them. |
| Blocked is a state of a task inside its phase, not a phase | The task must resume where it stopped, and a separate phase would lose that. |
| Failures and reached caps block the task the same way as an agent's question | One place to look for everything that waits on you. |
| Planning ends when its gate passes; approval happens in ready to build | Separates producing the plan from judging it. |
| Planning runs in rounds, with nobody present | You answer from a board, not in a chat. Each round ends with a batch of questions or with the plan, so planning works like every other phase. |
| Verification may edit code | Small fixes should not need a trip back to building. Findings that need judgement go to you, and you decide what to fix. |
| Publishing is its own phase | Preparing the pull request and its evidence is real work with its own deliverable. |
| The factory takes a pull request to merged | It watches the pull request by polling `gh` (no webhooks), answers its comments in revise rounds, and merges it itself. A person is needed only where the risk says so: the merge route. |
| Once a pull request exists, the task never goes back to planning, building or verification | Review moves only between review and revise, on to merging; what does not belong in the pull request becomes a follow-up task. |
| The merge route is never lowered by an agent | The highest complexity ever reported counts, hard rules force `human`, and only a person sets `auto` back. |
| The driver is swappable | The binary refuses illegal moves, so the server's scheduler or a person running a phase by hand drive by the same rules. |
| The core is written in Rust | A library plus the binary; phases and outcomes as enums with exhaustive matching fit the transition table. |
| The board is Tauri with a React front end, no Electron | It is presentation only and should cost little to run: a small shell over the system WebView, and the same front end runs in a browser. |
| The factory runs as a server; every front end is a client | Agents keep running when the laptop sleeps, the state lives on one machine, and a phone can follow it. One writer instead of several processes sharing files. See [server.md](server.md). |
| Remote access through Tailscale | No port open to the internet and no accounts to build; the tailnet decides who connects. |
