# factory

A CLI that moves tasks through the phases of a software factory: from an idea in the backlog, through planning, building, verification and publishing, to a merged and deployed pull request.

The binary owns the rules: task state, legal moves, gates and round caps. Agents (via the [skills](skills/README.md)) do the work of a phase and report its outcome; the factory checks the gate itself and decides whether the task may move. Nothing an agent says is trusted without the gate.

## Requirements

- `git`: every task gets its own worktree and branch.
- [`openspec`](https://github.com/Fission-AI/OpenSpec): plans are OpenSpec changes, validated by the planning gate.
- [`gh`](https://cli.github.com/), authenticated: pull requests are found, checked and closed through it.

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
factory plan add-rate-limiting-to-the-api      # create worktree + branch, move to planning
factory status add-rate-limiting-to-the-api    # see the phase and the legal next commands
```

From there, an agent runs the `factory-next` skill to drive the task forward, and you step in when the task waits on you (`factory list --waiting`).

## Phases

| Phase | Who acts | What happens | Gate to leave |
|---|---|---|---|
| `backlog` | human | Task captured. | — (`plan`) |
| `planning` | agent, with questions | Task becomes an OpenSpec change in its worktree. | Change validates |
| `ready-for-development` | human | Plan waits for a verdict. | — (`approve` / `feedback`) |
| `building` | agent | Change implemented. | Work committed, all change tasks ticked, `build`/`test`/`lint` pass |
| `verification` | agent (fresh) | Implementation audited and fixed. | Work committed, `build`/`test`/`lint` pass |
| `publishing` | agent | Branch pushed, PR opened. | PR open |
| `ready-to-review` | reviewers | Reviews awaited. | PR merged (for `review-approved`) |
| `merged` | — | Waits for deploy. Worktree and branch removed on entry. | — |
| `deployed` | — | Terminal. | — |
| `cancelled` | — | Terminal, reachable from any non-terminal phase. | — |

### Outcomes

An agent ends a phase with `factory report <task> <outcome>`; `factory advance` then acts on it.

| From | Outcome | To |
|---|---|---|
| planning | `done` | ready-for-development |
| building | `done` | verification |
| building, verification | `plan-gap` | planning (with needs-human raised) |
| verification | `done` | publishing |
| publishing | `done` | ready-to-review |
| ready-to-review | `review-approved` | merged |
| ready-to-review | `changes-requested` | building |
| merged | `deploy-detected` | deployed |
| planning, building, verification, publishing | `needs-human` | stays; paused until `factory answer` |

`plan-gap`, `needs-human` and `changes-requested` require `--reason`.

### Gates and round caps

`done` and `review-approved` are gated: on `advance`, the factory runs the phase's checks itself. If they pass, the task moves. If they fail, the task stays in its phase and a round is counted. Past the cap the task is flagged as needing a human:

| Phase | Failed gates allowed |
|---|---|
| building | 2 |
| verification | 2 |
| publishing | 1 |

`factory answer` clears the flag and resets the count.

## Commands

All commands accept `--json` for machine-readable output.

| Command | What it does |
|---|---|
| `init` | Set the factory up for the current repository (keeps an existing config). Nothing is written inside the repository. |
| `config` | Show the configuration in effect. |
| `add <description> [--slug <slug>]` | Capture a task in the backlog. The slug names the task, its branch and its OpenSpec change; derived from the first 6 words of the description when omitted (max 50 chars). |
| `list [--waiting]` | List tasks with their phase. `--waiting` shows only those whose next move is yours: backlog, plan to judge, or needs human. |
| `status <task>` | Show a task, its worktree, branch and files, who makes the next move, and the commands that are legal for it now. |
| `history <task>` | Show everything that happened to a task, oldest first. |
| `plan <task>` | Backlog → planning; create the task's worktree and branch from the base branch. |
| `approve <task>` | Ready-for-development → building. |
| `feedback <task> <text>` | Ready-for-development → planning, with feedback on the plan. |
| `report <task> <outcome> [--reason <text>] [--advance]` | Record the outcome of the current phase. `--advance` acts on it at once. |
| `gate <task>` | Check the current phase's gate without moving the task. |
| `advance <task>` | Act on the reported outcome: check the gate and move the task. |
| `answer <task> [Q1=<answer>…] [comment]` | Answer a task that needs a human so it resumes in its phase: its questions by id, with an option's letter or your own words. A question left unanswered goes to the agent's recommendation. |
| `question add <task> --question … [--context …] [--option …]… --recommendation …` | Ask a human something. |
| `question list <task> [--open]` | List what a task asked, with the answers. |
| `finding add <task> --severity … --category … --location … --summary … --status … [--risk … --recommendation …]` | Record something verification found. |
| `finding list <task> [--markdown]` | List a task's findings, the worst first. `--markdown` prints the verification report for the pull request. |
| `finding fixed <task> <id>…` | Mark findings a human decided to fix as fixed. |
| `decide <task> <id>=fix\|leave…` | Decide the findings left for a human. Once none waits, the task resumes. |
| `cancel <task> [--force]` | Close the task's open PR and remove its worktree; the branch is kept. Refuses if there are uncommitted files, unless `--force`. |
| `remove <task>` | Delete the record of a backlog, cancelled or deployed task, freeing its slug. |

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
```

Undeclared commands are simply not checked. That includes a phase's `checks`: the factory knows no plan format, so whether a plan validates or its tasks are done is checked only if the project declares a command for it. [playbooks/README.md](playbooks/README.md) has the checks for the OpenSpec set.

A playbook is a markdown file of instructions, `~/.factory/playbooks/<name>.md`, shared by every project. `factory status <task>` shows the file for the task's phase, or why the phase has none it can use. See [docs/playbooks.md](docs/playbooks.md).

## Where things live

Nothing is written inside the repository. Each repository is a project under `~/.factory/` (`FACTORY_HOME` changes the place):

- `~/.factory/playbooks/<name>.md`: the playbooks, shared by every project.
- `~/.factory/<project>/config.toml`: the project's config. A second repository with the same directory name is refused.
- `~/.factory/<project>/tasks/<slug>/task.json`: task records, with the task's `findings.json` (what verification found), `questions.json` (what it asked a human, and the answers) and `exploration.md` (planning's notes) next to it. Writes are serialised with per-task file locks.
- `~/.factory/<project>/worktrees/<slug>`: task worktrees by default, outside the repository so its tools never see a second copy of the code.
- A team that wants to share the config can commit `.factory/config.toml` in the repository; it is read instead of the project's own.

## Agent skills

The `skills/` directory holds the Claude Code skills that run each phase by following the project's playbook (`factory-next`, `factory-plan`, `factory-build`, `factory-verify`, `factory-publish`, `factory-review`). See [skills/README.md](skills/README.md).

## Further reading

- [docs/phases.md](docs/phases.md): each phase's contract.
- [docs/flow.md](docs/flow.md): transition diagram.
- [docs/phase.md](docs/phase.md): the terms used to define a phase.
- [docs/playbooks.md](docs/playbooks.md): how a project declares how each phase's work is done (design, not built yet).
- [docs/roadmap.md](docs/roadmap.md), [docs/implementation-notes.md](docs/implementation-notes.md).
- [docs/todo.md](docs/todo.md): known gaps outside the playbooks work.
