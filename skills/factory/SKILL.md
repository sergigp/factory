---
name: factory
description: Use the `factory` CLI on the user's behalf - capture tasks, see what is in flight or blocked, read a task's plan/questions/findings, answer questions, approve or send back a plan, start, cancel or close tasks, pause the scheduler. Use when the user mentions the factory, a factory task (by number like #12 or by slug), "what's waiting on me", "add a task for X", "answer #3", or wants work handed to the factory.
---

# Factory CLI

The `factory` binary talks to a factory server (`factory serve`). The server owns every
rule: legal moves, gates, round caps. Its scheduler starts an agent for each phase on its
own. You act as the user's hands on the CLI: you read state and make the human moves.
You never do a phase's work yourself.

## Rules

- **Always pass `--json`.** Text output is built for a human on a phone: short rows,
  relative times, wrapped lines. Parse the JSON instead. On failure it prints
  `{"error": …, "code": …}`.
- **Always name the task.** A task is `#N`/`N` (its number in the project) or its slug.
  Left out, the CLI picks with fzf. That only works on a terminal, and you have none.
- **Project.** Commands act on the repository you are in, from the main checkout or any
  of its worktrees. From elsewhere, pass `--project <name>` (`factory projects --json`
  lists the names).
- **Never use `attach`, and never use `run --follow`.** Both follow the agent until it
  stops and block your shell. Read `status`, `history` or `log` instead.
- **Agent-only verbs are not yours.** `report`, `gate`, `advance`, `question ask` and
  `finding add` are hidden from `--help` because a phase's agent uses them. Never call
  them for the user, and never edit the factory's files (`task_dir`) by hand.
- **The user owns judgements.** Answers to questions, decisions on findings, approving
  a plan, approving a PR, cancelling. Show what is needed and ask; act once they decide.
  Only take the recommendation without asking when they told you to.
- **Unknown flag or verb?** Run `factory <verb> --help`. It is the source of truth.

## Phases

`backlog` → `planning` → `ready-to-build` → `building` → `verification` → `publishing`
→ `review` ⇄ `revise` → `merging` → `closed`. A task can be `cancelled` from any phase
before that. `waits_on` says whose move it is: `human`, `agent`, `pull-request` or
`nobody`. `blocked` (not null) gives the reason a human is needed.

## Reading state

| Want | Command |
|---|---|
| Open tasks | `factory list --json` |
| Only those waiting on the user | `factory list --waiting --json` |
| Recently ended too / older ones | `--all` / `--archived [--sort cost\|longest] [--limit N]` |
| One task: phase, blocked, waits_on, next_steps, pull_request_url, worktree, plan | `factory status <task> --json` (`--cost` adds usage) |
| A task's document | `factory show <task> <request\|proposal\|design\|specs\|tasks\|questions\|findings\|pr>` (Markdown; no `--json` needed) |
| Open questions | `factory question list <task> --open --json` |
| Findings, worst first | `factory finding list <task> --json` |
| PR comments and outcomes | `factory comments <task> --json` |
| What happened / what the factory did (failed runs, sessions, gate rounds) | `factory history <task> --json` / `factory log <task> --json` |
| Scheduler | `factory scheduler status --json` |
| Config in effect | `factory config --json` |

`next_steps` in `status` lists the only commands legal now. Prefer it to guessing.

## Writing a task

The description is the planner's brief. Planning runs unattended: it reads the code and
specs itself and asks a human what it cannot settle. Give it what only the conversation
knows; leave the how to it.

Include:
- **Outcome**: what changes for the user or the system, in product terms. One task, one
  outcome; split otherwise.
- **Why**: the problem or motivation. It lets the planner judge trade-offs.
- **Decisions already made**: choices settled in the conversation, with the reason, so
  they are not asked again. Mark hard constraints as such.
- **Out of scope**: what was discussed and rejected or deferred.
- **Done when**: observable behaviour that proves it works, not tests or files.
- **Open points**: what was knowingly left undecided, so the planner asks instead of
  guessing.
- **Pointers** (optional): files, specs, PRs or earlier tasks that came up, as hints,
  not instructions.

Leave out:
- Implementation steps, file-by-file changes, function names. The plan owns them.
- Project conventions. The playbook and `CLAUDE.md` already apply.
- Conversation history. Keep conclusions, not how they were reached.

Write it in Markdown, a few short sections, usually under ~30 lines. Show the draft and
the slug to the user before `factory add`; they edit or approve it.

## Acting

| Situation | Command |
|---|---|
| Capture a task | `factory add "<description>" [--slug s] [--image p] [--auto-build]`, the description written as in [Writing a task](#writing-a-task) and approved by the user. `--auto-build`: the plan goes to building without approval; only if the user asks |
| Reword a backlog task | `factory edit <task> "<description>"` |
| Start planning | `factory plan <task>` (confirm with the user first) |
| Blocked on questions | Show each open question with its why, options and recommendation, then `factory answer <task> Q1=b Q2="<their words>" ["<comment>"]`. A letter picks an option; any other value is their own answer. Answer every open question in one call. |
| Blocked on findings (verification) | Show `finding list`, then `factory answer <task> F2=fix F3=leave F4=plan F5=amend ["<comment>"]`. `amend`: the code is right, the plan is corrected in place; `plan`: the scope changes, back to planning. |
| Blocked, nothing to answer (round cap, plan gap…) | Show the reason, then `factory answer <task> "<what to do>"`. |
| `ready-to-build` | Show the plan (`show <task> proposal`, `design`, `tasks`; if `note` starts with `plan revised after:`, say what changed). The user decides: `factory build <task>` approves, `factory feedback <task> "<text>"` sends it back. Never approve on your own. |
| `review`, waiting on a person | `factory approve <task>` (only when asked). `factory route <task> auto\|human` changes the merge route. |
| Start an agent now | `factory run <task>` (returns at once; the server drives the task) |
| Pause or resume agents | `factory scheduler pause\|resume [--project p]` |
| PR merged by hand | `factory close <task>` (removes worktree and branch) |
| Abandon | `factory cancel <task>` (closes the PR and keeps the branch; `--force` discards uncommitted files: ask first) |
| Delete a backlog/ended record | `factory remove <task>` (ask first) |

Images for the agent go with `--image <path>` on `add` and `answer` (repeat the flag).

## Reporting back

Lead with the task as `#N title`, its phase and who it waits on. Then what the user must
decide, if anything. Keep it short. After an action, read `status <task> --json` again
and say where the task went.
