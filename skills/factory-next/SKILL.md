---
name: factory-next
description: Drive a factory task one step forward. Use when the user says "next", "continue the task", "move <task> on", "what's next in the factory", or names a task managed by the `factory` binary and wants it worked on. Reads the task's phase and runs the matching phase skill.
argument-hint: "[task-slug]"
---

# Factory: next step

You are the driver. The `factory` binary owns the rules: it decides which moves are
legal, checks every gate itself and counts rounds. You pick the next legal step and get
it done. Never edit a task's `task.json` by hand, and never try to get round a gate.

The server's scheduler starts its own agent for every task whose next move is an
agent's. Before driving a task by hand, pause it for the project
(`factory --project <p> scheduler pause`), and `factory --project <p> scheduler resume` when you are
done; otherwise the server and you work on the same task at once.

`factory` commands work from the main checkout and from any of its worktrees. The
factory keeps its own files outside the repository; `task_dir` in the status is where
this task's are.

## 1. Pick the task

- Task slug in the arguments → use it.
- No argument → `factory list --waiting --json` and `factory list --json`. One task in
  flight → use it. Several → show them and ask which.

## 2. Read its state

`factory status <task> --json`. Use `phase`, `blocked`, `reported`, `note`,
`comment`, `worktree`, `task_dir`, `plan`, `playbook`, `waits_on`
and `next_steps`. `next_steps` lists the only
commands that are legal now; `waits_on` says whose move it is (human, agent or
nobody).

## 3. Act on the phase

| State | What to do |
|---|---|
| `blocked` is not null, in `verification` | Show `factory finding list <task>`: the findings that wait for a decision, each with its risk and the recommendation. Get the user's decision on each one, then `factory answer <task> F2=fix F3=leave F4=plan "<any comment>"`: `fix` changes the code, `leave` accepts it, `plan` says the code is right and the plan must change. The user may also overrule a finding the agent left (`F6=fix`). The task resumes once none is left to decide; until then it stays blocked. Continue from step 2. If no finding waits for a decision, the reason is something else: handle it as the next row. |
| `blocked` is not null, elsewhere | Show the reason and `factory question list <task> --open`: each question with why it matters, its options and the recommendation. In planning, show `<task_dir>/exploration.md` first: the notes the questions come from. Get the user's answers, then `factory answer <task> Q1=b Q2="<their words>" "<any comment>"`: a letter picks an option, anything else is their own answer. Every open question needs an answer (the recommendation's letter if they accept it): until all are answered the task stays blocked. With no questions, `factory answer <task> "<answer>"`. Continue from step 2. |
| `blocked` starts with `plan gap:`, in `planning` | Building or verification found the plan wrong or incomplete and sent the task back. Show the reason (and, from verification, the `plan-gap` finding in `factory finding list <task>`). The user says how to close it, or that the plan should be left as it is: `factory answer <task> "<what to do>"`, answering any open question in the same call (`factory question list <task> --open`). Planning then runs with that as its `comment`. |
| `playbook_problem` is in the status | The phase has no playbook it can use, so it cannot run. Show the problem and stop: the user declares the playbook in the config, or adds the file. |
| `backlog` | Ask the user to confirm, then `factory plan <task>` and continue with planning. |
| `planning` | Run `factory-plan` in a fresh subagent. A round ends with the plan, or with questions for the user: then the task is blocked, and the row above applies. |
| `ready-to-build` | Show the plan: `plan` in the status is where it is. If `note` starts with `plan revised after:`, say so and show what changed since the last plan. The verdict is the user's: `factory build <task>`, which approves the plan and moves the task to building, or `factory feedback <task> "<text>"`. Never approve on your own. |
| `building` | Run `factory-build` in a fresh subagent. |
| `verification` | Run `factory-verify` in a fresh subagent. It must not share context with the build. |
| `publishing` | Run `factory-publish` in a fresh subagent. |
| `published` | The pull request is open; show its link. Reviewing and merging it is the user's. Once they say it is merged: `factory close <task>`, which removes the worktree and the branch. |
| `closed`, `cancelled` | Say so and stop. |

When you start a subagent, give it the task slug and the worktree path, and tell it
to follow the named skill exactly and to end by reporting to the factory. The skill
reads everything else (the note, the comment) from the status. The
skill reads the phase's playbook itself; do not paste the playbook into the prompt.

A phase's agent only reports how it ended. Moving the task is yours: when the
subagent returns and `reported` is not null, run `factory advance <task>`. It checks
the gate and moves the task; if the gate fails it says which checks failed, the task
stays in its phase, and you run the phase again in a fresh subagent.

The server does all of this without you: its scheduler starts a fresh headless agent
for each phase and advances the task. Offer to resume the scheduler, or
`factory run <task>` to start the task now, when the user wants the task driven with
nobody watching.

## 4. After each step

Read `factory status <task> --json` again and report in two or three lines: where the
task is, what the gate said, and whose move it is. Carry on to the next phase without
asking only when the next step is an agent's (planning, building, verification,
publishing).
Stop when the next move is the user's.
