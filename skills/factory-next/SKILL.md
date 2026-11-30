---
name: factory-next
description: Drive a factory task one step forward. Use when the user says "next", "continue the task", "move <task> on", "what's next in the factory", or names a task managed by the `factory` binary and wants it worked on. Reads the task's phase and runs the matching phase skill.
argument-hint: "[task-slug]"
---

# Factory: next step

You are the driver. The `factory` binary owns the rules: it decides which moves are
legal, checks every gate itself and counts rounds. You pick the next legal step and get
it done. Never edit `.factory/tasks/**` by hand, and never try to get round a gate.

## 1. Pick the task

- Task slug in the arguments → use it.
- No argument → `factory list --waiting --json` and `factory list --json`. One task in
  flight → use it. Several → show them and ask which.

## 2. Read its state

`factory status <task> --json`. Use `phase`, `needs_human`, `reported`, `note`,
`worktree` and `next_steps`. `next_steps` lists the only commands that are legal now.

## 3. Act on the phase

| State | What to do |
|---|---|
| `needs_human` is set | Show the reason and `.factory/tasks/<task>/questions.md` if it exists. Get the user's answer, then `factory answer <task> "<answer>"` and continue from step 2. |
| `backlog` | Ask the user to confirm, then `factory start <task>` and continue with planning. |
| `planning` | Run the `factory-plan` skill here, in this conversation: planning is interactive. |
| `ready-for-development` | Show the plan (proposal, design, tasks in the worktree's `openspec/changes/<task>/`). The verdict is the user's: `factory approve <task>` or `factory feedback <task> "<text>"`. Never approve on your own. |
| `building` | Run `factory-build` in a fresh subagent. |
| `verification` | Run `factory-verify` in a fresh subagent. It must not share context with the build. |
| `publishing` | Run `factory-publish` in a fresh subagent. |
| `ready-to-review` | See below. |
| `merged` | Nothing to do until the change is deployed. When the user confirms it is live: `factory report <task> deploy-detected --advance`. |
| `deployed`, `cancelled` | Say so and stop. |

When you start a subagent, give it the task slug, the worktree path, the `note`, and
tell it to follow the named skill exactly and to end by reporting to the factory.

### Ready to review

`gh pr view <task> --json reviewDecision,state,statusCheckRollup,url`.

- No verdict yet → say the pull request is waiting for review and stop.
- Changes requested → collect the review comments into one summary, then
  `factory report <task> changes-requested --reason "<summary>" --advance`. The task
  returns to building.
- Approved → show the user what will happen and ask before doing it: in the worktree,
  `openspec archive <task> -y`, commit it as `openspec: archive <task>`, push, wait
  for CI to be green, merge the pull request. Then
  `factory report <task> review-approved --advance`. The binary checks that the pull
  request is merged.

## 4. After each step

Read `factory status <task> --json` again and report in two or three lines: where the
task is, what the gate said, and whose move it is. Carry on to the next phase without
asking only when the next step is an agent's (building, verification, publishing).
Stop when the next move is the user's.
