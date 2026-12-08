# How it works

A walk through the factory as it is built: what happens when you type a command, how the binary drives a task with agents, what each agent is told and what the binary checks. The rules themselves are in [phases.md](phases.md). The server, with every front end as its client, is in [server.md](server.md).

You add a task as a description; the factory plans it, asking you questions along the way, and once you approve the plan it builds, verifies and publishes it, then takes the pull request through review to merged. The project's planning playbook decides the plan's format. The aim is not to automate everything: automation grows step by step, and a human gate is removed only when the data shows it is no longer catching anything.

## Principles

The binary routes; the agent decides. An agent is bad at limiting itself, so caps and gates belong to the binary. A script cannot judge code, so judgement belongs to the agent.

- **Rules in deterministic code, not in a prompt.** The transition table, gates and caps are enforced by the binary.
- **A fresh agent session per phase,** so verification never shares context with building.
- **Objective gates before trust.** Build, tests, lint and the checks each phase declares are run by the binary. An agent saying "done" is not enough.
- **Bounded loops.** Every loop has a cap, and going past it blocks the task.
- **Allowlisted permissions** for unattended runs, rather than skipping permission checks.
- **Logs per phase.** They are also the data for deciding later what can run without review.
- **A crash loses nothing.** The worktree has the work and the task files have the phase, so a fresh agent starts again in the same phase.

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
    board["The board<br/>desktop app or a browser"]
    server["factory serve<br/>the API over HTTP"]
    core["factory-core<br/>phases, transitions, gates, round caps"]
    store["Task store<br/>JSON in ~/.factory"]
    git["git<br/>worktree and branch"]
    checks["Shell checks<br/>build, test, lint"]
    gh["gh<br/>pull requests"]
    claude["claude -p<br/>one process per phase"]

    human --> cli
    human --> board
    agent --> cli
    cli -- HTTP --> server
    board -- HTTP --> server
    server --> core
    core --> store
    core --> git
    core --> checks
    core --> gh
    server -- "scheduler, through the core" --> claude
    claude -. is .-> agent
```

- `factory-cli` parses the verb, sends it to the factory server as one HTTP request, and prints the view it answers with.
- The board, in the desktop app or a browser, is a client of the same server (see [desktop-app.md](desktop-app.md)).
- `factory-server` is `factory serve`: it turns each request into a command or a query of the core, answers with the view or the refusal, and tells whoever listens what changed. Its scheduler starts the agents.
- `factory-core` holds the rules: phases, transitions, gates and round caps, and the services that apply them to a project (the repository you are in, or the one named with `--project`).
- Nothing is written inside the repository: a project lives in `~/.factory/<project>/` (see [Where things are](#where-things-are)).

## What a command does

Every command that changes a task has the same shape: it takes the task's lock (`add` takes the creation lock, since the task does not exist yet; a query takes none), loads the task, applies the pure transition, does the side effects (a worktree, a branch, a pull request), and saves atomically. Nothing is saved before the last step: if the project is not ready or git fails, `factory plan` leaves the task in the backlog.

## What you type, and what runs

Your commands only change the task's state. The server starts the agents: whenever a task's next move is an agent's, its scheduler starts one and drives the task for as long as the next move stays an agent's. Nothing has to be typed for that, and nothing has to stay open in a terminal. Every phase and move is in [phases.md](phases.md#flow).

In planning, building, verification, publishing and revise an agent works, started by the server. Any of them can also stop **blocked**: the task stays in its phase with a reason, until you run `factory answer`. In review and merging no agent works: the server watches the task's pull request (see [Watching pull requests](#watching-pull-requests)).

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

The scheduler is part of the server. It makes a pass when the server starts, after every event, whenever a run ends, after a resume, and at least every `[server] pass_interval_secs` seconds (10 by default and at most 3600: it catches a task another process let go of). A pass lists the tasks whose next move is an agent's and that no agent runs, the one whose last change is oldest first, and starts a run for each while fewer than `[server] max_agents` are at work (in `~/.factory/server.toml`, 3 by default). A run is one task driven on a thread of its own, as described in [One phase run](#one-phase-run), until its next move is not an agent's.

You do not have to type anything for it: it starts an agent for every task that waits on one. `factory scheduler status`, `pause`, `resume` and `factory run` show it, pause it for every project or one, and start a task now, ahead of the others; they are in [README.md](../README.md#commands). A pause lets an agent at work finish its phase, and the task's next phase waits. `factory run <task>` jumps the queue but takes one of the `max_agents` places: it does not add one.

The queue can be reordered from the board: drag a task of its Queue section onto another (or use "Move up" / "Move down"), or do the same in the Queue dialog that "Whole queue", in that section's header, opens, which shows what runs and what waits across every project. The scheduler then takes the tasks in that order; tasks that start waiting later go after them. A task keeps its place only while it waits: once an agent takes it, or it stops waiting on one, its place is forgotten. The pauses and the queue order are kept in `~/.factory/scheduler.json`, so a restart does not forget them.

A task whose agent cannot be started, or whose run ends in an error, does not stop the others: it stays in the queue with why (`factory scheduler status`), and the scheduler leaves it alone until the task changes, or until `run` or `resume` asks again. The tasks of a project that is not ready are passed over with the same why, but nothing is recorded against them: the scheduler starts them by itself once the project is ready.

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

Each watch also decides the merge route (see [phases.md](phases.md#routes)) and keeps the `route:auto` or `route:human` label in step. A watch saves the task only when something changed. One that fails (`gh` or `git` failing) leaves the task as it was and is recorded as its `problem`, and tried again at the next due watch. `factory run <task>` on a task in review or merging watches it at once.

What runs and watches say as they go is the server's event stream: see [server.md](server.md#the-api).

## One phase run

What a run does for each phase:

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

Whose move it is comes from the task alone:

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

**The preflight** runs before the first agent of a run, so a task does not get three phases in and then stop on something that was knowable at the start: it is the project's readiness, the same check `plan` and `build` make, and it fails with `project-not-ready` naming everything missing (see "A project is ready" in [README.md](../README.md#configuration)).

**Each agent** runs `claude -p` in the task's worktree with `--permission-mode dontAsk` (a tool outside its allowlist is refused, not asked about) and `--add-dir <task folder>`, so it can read the task's files, such as `exploration.md` and its attachments. `FACTORY_SERVER` is set to the server's own address on its machine, so its `factory report` reaches the server that started it, and it runs in a process group of its own, so only the server stops it. Stopping the server stops its agents and loses no work (see [server.md](server.md#running-agents)).

## What an agent is told

```mermaid
flowchart TD
    subgraph prompt["The prompt, built by the binary"]
        brief["Which task, which worktree,<br/>nobody is present"]
        skill["The phase skill<br/>compiled into the binary"]
    end
    session["claude -p, cwd = the worktree<br/>empty context, allowlisted tools"]
    subgraph reads["What the agent then reads by itself"]
        status["factory status --json<br/>note, comment, failed checks;<br/>attachments, except in revise"]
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
| Allowlist | the phase's agent table in the config, else `[agent]`'s (see [README.md](../README.md#configuration)) | What the process may use at all. Anything else is refused, and the agent works around it or reports needs-human. `factory config` shows the result. |

The agents of planning, building, verification and publishing open the images attached to the task; revise works from the pull request's comments instead.

| Phase | Skill | Leaves |
|---|---|---|
| planning | `factory-plan` | The plan committed, or questions and its notes in `exploration.md` |
| building | `factory-build` | Code and tests committed |
| verification | `factory-verify` | Findings recorded, fixes committed |
| publishing | `factory-publish` | Branch pushed, pull request open, its complexity reported |
| revise | `factory-revise` | Every comment of the round given an outcome (`factory comment`), fixes pushed |

The playbooks of this repository, and which phase each is for, are in [playbooks/README.md](../playbooks/README.md); what a playbook is, in [playbooks.md](playbooks.md).

In revise the prompt also carries the round: `Revise round <n>: <reasons>`, then each comment of the round with its id, author, file and line, and body.

## What the binary checks

The binary runs every check of a gate itself, in the worktree, when an outcome of `done` is acted on; the outcomes are in [phases.md](phases.md#flow), the gates in [phases.md](phases.md#gates) and the round caps in [phases.md](phases.md#loops-inside-a-phase). There is no "failed" outcome: an agent that cannot finish reports `needs-human`, and one that is wrong about being done, crashes or runs out of time is caught by the gate and the round caps. `factory gate <task>` runs the same checks without moving the task or counting a round; agents run it before they report.

## Where it stops for you

| Stop | The task is | You do |
|---|---|---|
| Planning asked questions | blocked in planning | `factory answer <task> Q1=a …` |
| The plan is ready | in ready-to-build | read it, then `factory build <task>` or `factory feedback <task> "…"` |
| Verification needs a decision on findings | blocked in verification | `factory answer <task> F2=fix F3=leave F4=plan …` |
| A round cap was reached | blocked in its phase | fix the cause, then `factory answer <task> "…"` |
| Building or verification found a plan gap | blocked in planning | `factory answer <task> "…"`, and planning runs again |
| The pull request's route is `human` | in review, waiting for approval | review it, then `factory approve <task>` (or approve on GitHub); the factory merges it |
| The review ⇄ revise round cap was reached, or the factory's merge failed | blocked in review | look at the pull request, then `factory answer <task> "…"` |
| The cleanup after the merge found uncommitted files | blocked in merging | commit or delete them, then `factory close <task>` |
| The cleanup after the merge found the branch past its pull request (commits that are not in it) | blocked in merging | push or drop them, then `factory close <task>`; `close` refuses until then, so the commits are never deleted |

After each of them the server goes on by itself: it starts the agents again, or watches the pull request again. `factory list --waiting` shows every task that waits on you, and `factory scheduler status` every task that waits on an agent.

**Images.** `factory add`, `answer` and `feedback` take `--image <path>`, and the board takes pasted or dropped images, while the task waits on you; see [README.md](../README.md#commands).

**Following a task.** What happened to a task and what the factory did with it is in its timeline: `factory log <task>`. It merges the task's history with its agent sessions, each with how it ended, how long it ran and what its agent reported, and with the task's factory log: the runs that could not start or failed, and each gate round with its checks. Oldest first.

## Where things are

```
~/.factory/
  playbooks/<name>.md                  the playbooks, shared by every project
  server.toml                          the server's config
  scheduler.json                       the pauses, until when the usage limit holds, and the queue order
  claude-usage.json                    the Claude usage windows, as the agents' logs last said them
  <project>/
    config.toml                        base branch, playbooks, checks, commands, [agent]
    tasks/
      <slug>.lock, <slug>.run.lock     the two locks
      _creation.lock                   held by add, while the task does not exist yet
      <slug>/
        task.json                      the task's record: phase, why it is blocked, rounds, history, pull request, usage…
        questions.json                 what the task asked, and your answers
        findings.json                  what verification found
        comments.json                  the pull request's comments, and their outcomes
        exploration.md                 planning's notes, written by its agent
        attachments/<NN>-<stem>.<ext>  the images you attached, numbered in the order attached (none: no folder)
        logs/factory.jsonl             what the factory did with the task: runs that failed, sessions' ends, gate rounds
        logs/agents/<time>-<phase>.jsonl  what each agent printed, one file per session (-2, -3… for sessions started in the same second)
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
