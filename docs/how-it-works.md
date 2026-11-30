# How it works

A walk through the factory as it is built: what happens when you type a command, how the binary drives a task with agents, what each agent is told and what the binary checks. The rules themselves are in [phases.md](phases.md) and [flow.md](flow.md).

## The parts

The binary keeps the rules; agents do the work of a phase. Nothing an agent says is trusted without the gate.

```mermaid
flowchart TD
    human["You<br/>add, plan, approve, answer, close"]
    agent["Agent of a phase<br/>status, question, finding, report"]
    cli["factory-cli<br/>one thin command per verb"]
    core["factory-core<br/>phases, transitions, gates, round caps"]
    store["Task store<br/>JSON in ~/.factory"]
    git["git<br/>worktree and branch"]
    checks["Shell checks<br/>build, test, lint"]
    gh["gh<br/>pull requests"]
    claude["claude -p<br/>one process per phase"]

    human --> cli
    agent --> cli
    cli --> core
    core --> store
    core --> git
    core --> checks
    core --> gh
    core -- factory run --> claude
    claude -. is .-> agent
```

- `crates/factory-cli/src/main.rs` parses the verb and calls one service of the core.
- `crates/factory-core/src/wiring.rs` builds every service for the repository you are in.
- Nothing is written inside the repository: a project lives in `~/.factory/<project>/`.

## What a command does

Every command that changes a task has the same shape: lock, load, a pure transition on the task, side effects, atomic save. `factory plan` as the example:

```mermaid
sequenceDiagram
    participant You
    participant CLI as factory-cli
    participant Core as TaskPlanner
    participant Disk as ~/.factory
    participant Git as git

    You->>CLI: factory plan add-due-dates
    CLI->>Git: git rev-parse (find the main checkout)
    CLI->>Disk: lock tasks/add-due-dates.lock
    CLI->>Core: plan(slug)
    Core->>Disk: read config.toml
    Core->>Disk: read tasks/add-due-dates/task.json
    Note over Core: Task::plan, in memory:<br/>must be in backlog, moves to planning,<br/>adds a history entry
    Core->>Git: git worktree add -b add-due-dates
    Core->>Disk: write task.json.tmp, rename over task.json
    CLI-->>You: the task's status
```

Nothing is saved before the last step. If git fails, the task is still in the backlog.

## What you type, and what runs

`factory run <task>` drives a task for as long as the next move is an agent's. `--run` on a human verb does the verb and then the same.

```mermaid
sequenceDiagram
    actor You
    participant F as factory
    participant A as claude -p (a fresh one each time)

    You->>F: factory plan <task> --run
    F->>A: planning, round 1
    A-->>F: questions, needs-human
    F-->>You: stops: questions to answer

    You->>F: factory answer <task> Q1=a --run
    F->>A: planning, round 2
    A-->>F: plan committed, report done
    Note over F: gate: plan validates
    F-->>You: stops: plan ready

    You->>F: factory approve <task> --run
    F->>A: building
    A-->>F: report done
    Note over F: gate: committed, build, test, lint
    F->>A: verification
    A-->>F: findings recorded, report done
    Note over F: gate: findings settled, build, test, lint
    F->>A: publishing
    A-->>F: PR opened, report done
    Note over F: gate: pull request open
    F-->>You: stops: published

    You->>F: (merge on GitHub) factory close <task>
```

Each agent is a separate process with an empty context. It knows nothing of the previous one: everything it needs is on disk, in the task's record, its worktree and its files.

## One phase run

What `factory run` does for each phase (`TaskRunner` in `crates/factory-core/src/domain/services/task_runner.rs`):

```mermaid
flowchart TD
    whose{"Whose move is it?"}
    stop["Print the status and exit"]
    playbook{"Does the phase have<br/>a usable playbook?"}
    nohuman["Raise needs-human<br/>nothing is started"]
    start["Record 'agent started'<br/>(short task lock)"]
    spawn["Spawn claude -p in the worktree<br/>prompt, allowlist, timeout, log file"]
    work["The agent works, then runs<br/>factory report done --advance"]
    gate["The binary runs the gate<br/>inside that advance"]
    settle{"The agent exited.<br/>What is on the task?"}
    nothing["Nothing to do"]
    advance["Run the gate and advance"]
    stall["Count a round: 'agent stalled'<br/>past the cap: needs-human"]

    whose -- an agent's --> playbook
    whose -- a human's, or nobody's --> stop
    playbook -- no --> nohuman --> stop
    playbook -- yes --> start --> spawn --> work --> gate --> settle
    settle -- "it moved, or needs a human,<br/>or its gate failed" --> nothing
    settle -- "an outcome reported,<br/>not acted on" --> advance
    settle -- "nothing at all" --> stall
    nothing --> whose
    advance --> whose
    stall --> whose
```

Whose move it is comes from the task alone (`Task::waits_on`):

| `waits_on` | When |
|---|---|
| `human` | backlog, ready-for-development, or needs-human is raised |
| `agent` | planning, building, verification or publishing, with no flag raised |
| `nobody` | published, closed or cancelled |

Two locks, both files next to the task's folder:

| Lock | Held | Why |
|---|---|---|
| `tasks/<slug>.lock` | only while a command changes `task.json` | Two writers never overwrite each other. |
| `tasks/<slug>.run.lock` | for the whole of `factory run` | One agent per task. The system frees it when the process ends, however it ends. |

The task lock is not held while an agent works, which is why the agent's own `factory report` is not kept waiting.

**Ctrl-C** stops `factory run` and its agent. The work stays in the worktree, the task stays in its phase, and the next `factory run` starts a fresh agent for it.

## What an agent is told

```mermaid
flowchart TD
    subgraph prompt["The prompt, built by the binary"]
        brief["Which task, which worktree,<br/>nobody is present"]
        skill["The phase skill<br/>compiled into the binary"]
    end
    session["claude -p, cwd = the worktree<br/>empty context, allowlisted tools"]
    subgraph reads["What the agent then reads by itself"]
        status["factory status --json<br/>note, comment, failed checks"]
        pb["The playbook file<br/>how this project does the phase"]
        questions["factory question list<br/>your answers"]
        work["The plan and the code<br/>in the worktree"]
    end
    report["factory report &lt;outcome&gt;<br/>done, plan-gap or needs-human"]

    prompt --> session --> reads --> report
```

`factory instructions <task>` prints the exact prompt. Three layers, each with a different owner:

| Layer | Where | Says |
|---|---|---|
| Skill | `skills/factory-<phase>/SKILL.md`, compiled into the binary | The protocol: read the status, nobody is present, never push in building, end with `factory report`. |
| Playbook | `~/.factory/playbooks/<name>.md`, declared per phase in the config | How this kind of project does the work. |
| Allowlist | `[agent] allowed_tools` in the config | What the process may use at all. Anything else is refused, and the agent reports needs-human. |

| Phase | Skill | Playbook of the Rust set | Leaves |
|---|---|---|---|
| planning | `factory-plan` | `openspec-plan` | The plan committed, or questions and `exploration.md` |
| building | `factory-build` | `rust-build` | Code and tests committed |
| verification | `factory-verify` | `rust-audit` | Findings recorded, fixes committed |
| publishing | `factory-publish` | `pr-with-evidence` | Branch pushed, pull request open |

The allowlist an agent gets is the configured list plus `Bash(<program> *)` for the program of every command the project declared (`[commands]` and the phases' `checks`), since the agent runs those to check its own work. `factory config` shows the result.

## What the binary checks

All run by the binary, in the worktree, when an outcome of `done` is acted on. "Declared" comes from the project's `config.toml`.

| Phase | Built in | Declared | Failed rounds allowed |
|---|---|---|---|
| planning | questions answered | the phase's `checks` (for example `plan validates`) | 2 |
| building | questions answered, work committed | the phase's `checks`, then `build`, `test`, `lint` | 2 |
| verification | questions answered, work committed, findings settled | the phase's `checks`, then `build`, `test`, `lint` | 2 |
| publishing | questions answered, pull request open | the phase's `checks` | 1 |

- **Questions answered:** an agent that asks something must stop and report needs-human, not report done.
- **A round** is a failed gate, or an agent that ended and left nothing (it crashed, ran out of time, or just stopped). Past the cap the task needs a human.
- Before anything is started: the phase has a playbook.
- `factory gate <task>` runs the same checks without moving the task.

## Where it stops for you

| Stop | You do |
|---|---|
| Planning asked questions | `factory answer <task> Q1=a … --run` |
| The plan is ready | read it, then `factory approve <task> --run` or `factory feedback <task> "…" --run` |
| Verification needs a decision on findings | `factory decide <task> F2=fix … --run` |
| A round cap was reached, or a phase has no playbook | fix the cause, then `factory answer <task> "…" --run` |
| Building or verification found a plan gap | `factory answer <task> "…" --run`, which plans again |
| Published | review and merge on GitHub, then `factory close <task>` |

`factory list --waiting` shows every task that waits on you.

## Where things are

```
~/.factory/
  playbooks/<name>.md                  the playbooks, shared by every project
  <project>/
    config.toml                        base branch, playbooks, checks, commands, [agent]
    tasks/
      <slug>.lock, <slug>.run.lock     the two locks
      <slug>/
        task.json                      phase, flag, rounds, history
        questions.json                 what the task asked, and your answers
        findings.json                  what verification found
        exploration.md                 planning's notes
        logs/<time>-<phase>.jsonl      what each agent printed, one file per session
    worktrees/<slug>/                  the task's checkout, on branch <slug>
```
