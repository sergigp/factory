# Proposal

## Why

A task ends in `published` today: review comments, a base branch that moves, CI that goes
red later and the merge itself all wait for a person, who also runs `factory close` by
hand. The factory should take a pull request from published to merged on its own, and
wait for a person only where the risk says so.

## What Changes

- **BREAKING** `published` is replaced by three phases:
  `publishing → review ⇄ revise → merging → closed`. A stored `"published"` task is read
  as `review`. Once a pull request exists a task never goes back to planning, building or
  verification.
- `review` has no agent: the server's scheduler polls the task's pull request through
  `gh` (no webhooks) and moves the task: to `revise` for unanswered comments, conflicts
  with the base branch or red CI (several reasons in one round), to `merging` when it is
  ready for its route, to `closed` when it was merged or closed outside the factory. A
  pull request that is only behind its base branch is rebased and force-pushed (with
  lease) by the factory itself, with no agent and no round.
- `revise` is an agent phase with a playbook (`[revise] playbook`, `checks`), a gate
  (questions answered, work pushed, every comment of the round answered, findings
  settled, declared checks, build/test/lint) and a round cap; `factory instructions`
  gives the round's reasons and each comment to answer.
- New `factory comment <task> <comment-id> <done|question|follow-up|finding> --note
  "<line>" [--reply "<text>"] [--finding <id>] [--question <id>]`: records a comment's
  outcome; with `--reply` the factory posts the answer in the comment's thread itself and
  ignores its own replies; `follow-up` creates a backlog task linked to this one. New
  `factory comments <task>` lists a task's comments and their outcomes.
- `merging` has no agent: the factory checks again (CI green, no conflicts, route
  allows it) and runs `gh pr merge` with `[merging] method` (default: the first the
  repository allows of squash, merge, rebase) pinned to the head commit; then it does
  the `close` cleanup. A failed merge goes back to `review`, blocked, never retried.
- Merge route per task, `auto` or `human`, with its reasons. `factory report` gains
  `--complexity <low|medium|high> --complexity-reason "<text>" [--deploy-steps]
  [--manual-rollback]`, stored per round. `[review] auto_merge` caps the complexity that
  merges alone; hard rules (`human_paths`, deploy steps, manual rollback, a finding
  that ever needed a decision, a revise finding above low, a failing `human_checks`
  command) force `human`. Never lowered, human stays human. Shown in status, history and
  as a `route:auto` / `route:human` label on the pull request.
- New `factory route <task> <human|auto> [--reason "<text>"]`: a person forces `human`
  at any time, or sets `auto` back only when no hard rule applies and the complexity is
  within `auto_merge`.
- A `human` route is ready once a person approved after the last push: a GitHub approval
  of the head commit, or a `/approve` comment from a person posted after the head commit
  and after the task last entered review, counting each person's latest review or
  `/approve` only, and none while a person's change request on the head stands. An
  approving review's body is not a comment to answer. New `factory approve <task>` posts
  that comment.
- The route is decided again whenever the head, the reported risks, the findings that
  needed a decision or the comments' `finding` outcomes change, and just before a merge.
- Invalid `human_paths` globs fail the config read instead of being ignored.
- Revise rounds carry a number that is never reset, so a round after a person answered
  the cap only lists its own comments.
- Review ⇄ revise round cap `[review] max_rounds` (default 3): reached, the task waits
  for a person in `review`.
- `findings` may also be recorded in `revise`; a finding remembers it once needed a
  human's decision. Questions may be asked in `revise`.
- Desktop: columns and labels for the new phases, a route section with "Needs a person",
  "Can merge alone" and "Approve", a comments panel with each outcome, history sentences.
- `factory init`, the config docs, `docs/playbooks.md`, `docs/phases.md` and the README
  describe the new phases, `factory comment`, `route`, `approve` and the `report` flags.

Divergences from the playbooks of factory-playbooks PR #3, for the playbooks to follow:
`revise-round.md` steps 7–8 become one (`factory comment … --reply "<text>"`; the agent
does not reply with `gh`); the `rebase` reason only comes for conflicts, or a rebase the
factory could not do cleanly; `publish.md` and `revise-round.md` are otherwise used as
written.

## Capabilities

### New Capabilities
- `pull-request-review`: how the factory watches a task's pull request in `review`, the
  revise round's reasons and comments, comment outcomes, the merge route and its rules,
  approval, merging, the review ⇄ revise round cap and the pull request's route label.

### Modified Capabilities
- `task-lifecycle`: the phase list, `waits_on` (`pull-request`), next steps, history
  events, blocked phases, `close` from review, the task view's new fields.
- `phase-gates`: transition table, report flags, round caps and the revise gate.
- `agent-runs`: `revise` is an agent phase; a run also drives review and merging.
- `worktrees-and-pull-requests`: pull request lookup reads the head commit; the URL is
  recorded on entering review; the close cleanup runs from review and merging.
- `findings`: recordable in `revise`; whether a finding ever needed a decision.
- `questions`: askable in `revise`.
- `project-readiness`: a `revise` playbook is required.
- `project-setup`: `[revise]`, `[review]` and `[merging]` keys and their `init` hints.
- `cli`: the `comment`, `comments`, `route` and `approve` verbs, the `report` flags, `run`
  on a task in review, `--follow` through review.
- `scheduler`: the pull request watch pass.
- `http-api`: routes for comments, route and approve.
- `desktop-board`: columns, needs and status lines of the new phases.
- `desktop-task-screen`: route section, comments panel, moves and history sentences.

## Impact

- `crates/factory-core`: task phases and transitions, report, route and risk value
  objects, review comments (new aggregate with a file repository), the pull request
  port (review snapshot, merge, reply, label, comment), worktree port (rebase, push),
  config (`[revise]`, `[review]`, `[merging]`), new services (pull request watcher,
  comment recorder, route setter, approver), gate checker, phase instructions and the
  new `factory-revise` skill, views.
- `crates/factory-server`: the scheduler's watch pass, routes for comments, route,
  approve.
- `crates/factory-cli`: new verbs and flags.
- `apps/desktop`: phases, board, task screen, fake factory.
- `e2e-tests`: fake `gh` learns the review calls; the happy path ends merged by the
  factory.
- Storage: `tasks/<slug>/task.json` gains `route` (with the basis it was decided on),
  `reported_risks`, `revise_rounds`, `revise_round`, `revise_reasons`, `waiting_for`, `follow_up_of` (all defaulted on read);
  new `tasks/<slug>/comments.json`; findings gain `asked_human` (defaults to false).
- New dependency: `glob` (already in `Cargo.lock`) for `human_paths`.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged callers)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    task[task: phases, route, risk]:::changed
    comments[review_comment aggregate]:::new
    watcher[PullRequestWatcher]:::new
    commenter[CommentRecorder / RouteSetter / Approver]:::new
    gate[GateChecker / TaskAdvancer]:::changed
    runner[TaskRunner]:::changed
    gh[GithubPullRequestRepository]:::changed
    git[GitWorktreeRepository]:::changed
    config[FactoryConfig]:::changed
  end
  subgraph server[factory-server]
    sched[Scheduler watch pass]:::changed
    http[HTTP routes]:::changed
  end
  subgraph cli[factory-cli]
    verbs[comment, comments, route, approve, report flags]:::changed
  end
  subgraph desktop[apps/desktop]
    ui[board, task screen]:::changed
  end
  sched --> watcher
  runner --> watcher
  watcher --> gh
  watcher --> git
  watcher --> task
  commenter --> comments
  http --> commenter
  verbs --> http
  ui --> http
```

## Evidence

- A terminal session against a temporary `FACTORY_HOME` and the fake `gh` of the e2e
  suite: a task going `publishing → review → revise → review → merging → closed`, with
  `factory status` showing the route and its reasons, `factory comments`, a
  `factory comment … --reply`, and `factory history` with the revise round, the comment
  outcome, the route change and the merge.
- Screenshots of the desktop: the board with the Review, Revise and Merging columns; a
  task screen with the route section (reasons and its buttons) and the comments panel.
- The state diagram of the new phases from `design.md`.

## Manual checks for the reviewer

- On a real GitHub repository: open a throwaway pull request through the factory, leave
  an inline review comment, and see the revise round reply in the thread, the
  `route:*` label, and the factory merging it (no tool of the agent can reach a real
  GitHub repository and account).
