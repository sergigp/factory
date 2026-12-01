# factory

A CLI that moves tasks through the phases of a software factory: from an idea in the backlog, through planning, building, verification and publishing, to an open pull request.

The binary owns the rules: task state, legal moves, gates and round caps. Agents do the work of a phase and report its outcome; the factory checks the gate itself and decides whether the task may move. Nothing an agent says is trusted without the gate.

The binary also starts the agents: `factory run` spawns a fresh headless agent for each phase, waits for it, and goes on until the task waits on you. [docs/how-it-works.md](docs/how-it-works.md) walks through it with diagrams.

## Requirements

- `git`: every task gets its own worktree and branch.
- [`openspec`](https://github.com/Fission-AI/OpenSpec): plans are OpenSpec changes, validated by the planning gate.
- [`claude`](https://claude.com/claude-code) (Claude Code): the agent of each phase is a `claude -p` process. Another program can be declared in the config.
- [`gh`](https://cli.github.com/), authenticated: pull requests are opened, found and closed through it.

## Install

```bash
cargo install --path crates/factory-cli
```

## Repository layout

| Path | What it is |
|---|---|
| `crates/factory-core` | The library: task state, transitions, gates, round caps, storage, and the wiring every front end shares. |
| `crates/factory-cli` | The `factory` binary: one thin command per verb over the core. |
| `apps/desktop` | The desktop board: Tauri with React and TypeScript, on the same core. Early: a read-only board with live updates. See [docs/desktop-app.md](docs/desktop-app.md). |
| `skills/` | The agent skills, one per phase. |
| `docs/` | What the factory is and how it is built. |
| `playbooks/` | How one kind of project does each phase: a first set for Rust projects planned with OpenSpec. See [playbooks/README.md](playbooks/README.md). |

## Quick start

```bash
factory init                                   # create ~/.factory/<project>/config.toml
factory add "Add rate limiting to the API"     # capture a task in the backlog
factory plan add-rate-limiting-to-the-api      # worktree + branch; the task is in planning
factory run add-rate-limiting-to-the-api       # an agent plans, until the task waits on you
factory answer add-rate-limiting-to-the-api Q1=a   # if it asked: answer, then `factory run` again
factory build add-rate-limiting-to-the-api     # the plan is good: move it to building
factory run add-rate-limiting-to-the-api       # agents build, verify and open the pull request
factory close add-rate-limiting-to-the-api     # once you merged it: remove worktree + branch
```

Your commands only change the task's state; `factory run` is the only one that starts agents. It drives a task from wherever it is and stops whenever the task waits on you (`factory list --waiting`); without a task it does so for every task that waits on an agent. `factory status <task>` shows the phase and the legal next commands. The phases need playbooks declared first: see [Configuration](#configuration).

## Phases

| Phase | Who acts | What happens | Gate to leave |
|---|---|---|---|
| `backlog` | human | Task captured. | — (`plan`) |
| `planning` | agent, with questions | Task becomes an OpenSpec change in its worktree. | Change validates |
| `ready-to-build` | human | Plan waits for a verdict. | — (`build` / `feedback`) |
| `building` | agent | Change implemented. | Work committed, all change tasks ticked, `build`/`test`/`lint` pass |
| `verification` | agent (fresh) | Implementation audited and fixed. | Work committed, `build`/`test`/`lint` pass |
| `publishing` | agent | Branch pushed, PR opened. | PR open |
| `published` | — | The factory's part is done. You review and merge the PR on GitHub. | — (`close`, once the PR is merged) |
| `closed` | — | Terminal. Worktree and branch removed on entry. | — |
| `cancelled` | — | Terminal, reachable from any non-terminal phase. | — |

### Outcomes

An agent ends a phase with `factory report <task> <outcome>` and stops. The report is a claim: `factory run` then acts on it, checking the gate before the task moves (`factory advance` does the same by hand).

| From | Outcome | To |
|---|---|---|
| planning | `done` | ready-to-build |
| building | `done` | verification |
| building, verification | `plan-gap` | planning, blocked until `factory answer` |
| verification | `done` | publishing |
| publishing | `done` | published |
| planning, building, verification, publishing | `needs-human` | stays, blocked until `factory answer` |

`plan-gap` and `needs-human` require `--reason`.

### Gates and round caps

`done` is gated: before acting on it, the factory runs the phase's checks itself. If they pass, the task moves. If they fail, the task stays in its phase and a round is counted. Past the cap the task is blocked until a human answers:

| Phase | Failed rounds allowed |
|---|---|
| planning | 2 |
| building | 2 |
| verification | 2 |
| publishing | 1 |

An agent that ends without reporting anything (it crashed, ran out of time, or just stopped) counts as a failed round too. `factory answer` unblocks the task and resets the count.

A blocked task shows `blocked: <reason>` in `factory status` and `factory list`. It stays in its phase: blocked is not a phase.

Every gate of a phase where an agent works also checks that no question the agent asked is still open: an agent that asks must report `needs-human`, not `done`.

## Commands

All commands accept `--json` for machine-readable output; an error is then `{ "error": "<message>" }` with a non-zero exit code.

Every command acts on the repository you are in. `--project <name>` picks a project by its name under `~/.factory/` instead, from any directory (`factory projects` lists them); `init` ignores it.

| Command | What it does |
|---|---|
| `init` | Set the factory up for the current repository (keeps an existing config). Nothing is written inside the repository. |
| `config` | Show the configuration in effect. |
| `projects` | List every project the factory is set up for, from any directory. |
| `add <description> [--slug <slug>]` | Capture a task in the backlog. The slug names the task, its branch and its OpenSpec change; derived from the first 6 words of the description when omitted (max 50 chars). |
| `list [--waiting] [--all]` | List tasks with their phase, whether an agent is running them, and how many questions and findings wait for you. `--waiting` shows only those whose next move is yours: backlog, plan to judge, or blocked. `--all` lists the tasks of every project, from any directory. |
| `status <task>` | Show a task, its worktree, branch and files, who makes the next move, and the commands that are legal for it now. |
| `history <task>` | Show everything that happened to a task, oldest first. |
| `run [<task>]` | Start the agents. Drives the task for as long as the next move is an agent's: start a fresh agent for its phase, wait for it, check the gate, go on with the next phase. Stops when the task waits on you. Without a task, does so for every task that waits on an agent, one after another. Starts nothing unless the agent's command is installed, `gh` is logged in, and the task's phase and each one after it has a playbook. |
| `instructions <task>` | Print what the agent of the task's current phase is told. |
| `plan <task>` | Backlog → planning; create the task's worktree and branch from the base branch. |
| `build <task>` | Ready-to-build → building: you approve the plan. |
| `feedback <task> <text>` | Ready-to-build → planning, with feedback on the plan. |
| `report <task> <outcome> [--reason <text>]` | An agent says how the current phase ended: `done`, `plan-gap` or `needs-human`. The last thing it does. |
| `gate <task>` | Check the current phase's gate without moving the task. |
| `advance <task>` | Act on the reported outcome: check the gate and move the task. `factory run` does this itself; the command is for driving a task by hand. |
| `answer <task> [Q1=<answer>…] [F2=fix\|leave\|plan…] [comment]` | Answer a blocked task so it resumes in its phase. Questions by id, with an option's letter or your own words; one left unanswered goes to the agent's recommendation. Findings of verification by id: `fix`, `leave`, or `plan` when the code is right and the plan must change; the task stays blocked while one still waits for a decision. |
| `question add <task> --question … [--context …] [--option …]… --recommendation …` | Ask a human something. |
| `question list <task> [--open]` | List what a task asked, with the answers. |
| `finding add <task> --severity … --category … --location … --summary … --status … [--risk … --recommendation …]` | Record something verification found. |
| `finding list <task> [--markdown]` | List a task's findings, the worst first. `--markdown` prints the verification report for the pull request. |
| `finding fixed <task> <id>…` | Mark findings a human decided to fix as fixed. |
| `close <task>` | Published → closed, once its pull request is merged: remove the task's worktree and branch. |
| `cancel <task> [--force]` | Close the task's open PR and remove its worktree; the branch is kept. Refuses if there are uncommitted files, unless `--force`. |
| `remove <task>` | Delete the record of a backlog, cancelled or closed task, freeing its slug. |

## Configuration

`factory init` writes `~/.factory/<project>/config.toml`, where the project is named after the repository's directory:

```toml
repository = "/path/to/the/repository"   # the project's identity
base_branch = "main"
# worktrees_dir = "~/somewhere"    # absolute, ~/..., or relative to the repo root

# Per phase: the playbook its agent follows (a phase without one does not run), and
# checks, commands the factory runs before the task may leave the phase. {task}
# stands for the task's slug.
[planning]
playbook = "openspec-plan"
plan = "openspec/changes/{task}"   # where a task's plan goes, shown in `factory status`
checks = { "plan validates" = "openspec validate {task} --type change --no-interactive" }
[building]
playbook = "rust-build"
[verification]
playbook = "rust-audit"
[publishing]
playbook = "pr-with-evidence"

# Commands added to the gates of building and verification, where code may have changed.
[commands]
build = "cargo build"
test = "cargo test"
lint = "cargo clippy -- -D warnings"

# How the factory starts the agent of a phase, and what it may use with nobody
# present to approve it. `factory init` writes these defaults.
[agent]
command = "claude"
timeout_minutes = 60
allowed_tools = ["Read", "Edit", "Write", "Glob", "Grep",
                 "Bash(git *)", "Bash(gh *)", "Bash(factory *)", "Bash(openspec *)"]
# model = "opus"
```

An agent may also run the program of every command the project declared (`Bash(cargo *)` for the commands above). A tool outside the list is refused without asking; `factory config` shows the list in effect.

Undeclared commands are simply not checked. That includes a phase's `checks`: the factory knows no plan format, so whether a plan validates or its tasks are done is checked only if the project declares a command for it. [playbooks/README.md](playbooks/README.md) has the checks for the OpenSpec set.

A playbook is a markdown file of instructions, `~/.factory/playbooks/<name>.md`, shared by every project. `factory status <task>` shows the file for the task's phase, or why the phase has none it can use. See [docs/playbooks.md](docs/playbooks.md).

## Where things live

Nothing is written inside the repository. Each repository is a project under `~/.factory/` (`FACTORY_HOME` changes the place):

- `~/.factory/playbooks/<name>.md`: the playbooks, shared by every project.
- `~/.factory/<project>/config.toml`: the project's config. A second repository with the same directory name is refused.
- `~/.factory/<project>/tasks/<slug>/task.json`: task records, with the task's `findings.json` (what verification found), `questions.json` (what it asked a human, and the answers), `exploration.md` (planning's notes) and `logs/` (what each agent printed, one file per session) next to it. Writes are serialised with per-task file locks; a second lock per task says an agent is running it.
- `~/.factory/<project>/worktrees/<slug>`: task worktrees by default, outside the repository so its tools never see a second copy of the code.
- A team that wants to share the config can commit `.factory/config.toml` in the repository; it is read instead of the project's own.

## Agent skills

The `skills/` directory holds the instructions of each phase (`factory-plan`, `factory-build`, `factory-verify`, `factory-publish`): the protocol an agent follows around the project's playbook. They are compiled into the binary, which sends the phase's skill as the prompt of the agent it starts, so nothing has to be installed. They are also Claude Code skills, with `factory-next` as a driver, for running a phase by hand in a conversation. See [skills/README.md](skills/README.md).

## Further reading

- [docs/how-it-works.md](docs/how-it-works.md): what a command does, how the binary drives a task with agents, what an agent is told and what is checked, with diagrams.
- [docs/phases.md](docs/phases.md): each phase's contract.
- [docs/flow.md](docs/flow.md): transition diagram.
- [docs/phase.md](docs/phase.md): the terms used to define a phase.
- [docs/playbooks.md](docs/playbooks.md): how a project declares how each phase's work is done (design, not built yet).
- [docs/roadmap.md](docs/roadmap.md), [docs/implementation-notes.md](docs/implementation-notes.md).
- [docs/todo.md](docs/todo.md): known gaps outside the playbooks work.
