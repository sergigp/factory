# Playbooks

How a project tells the factory how to do the work of a phase, and what a playbook must look like.

The factory knows phases, gates and outcomes ([phases.md](phases.md)). It does not know how a given project plans, builds, audits, publishes or revises a pull request. That part is a **playbook**.

> **Status:** built: declaring playbooks, findings, questions, comment outcomes, the phase skills following a playbook, and a first set of playbooks in [../playbooks](../playbooks) (the revise playbook lives in the playbooks library, see below).

## What a playbook is

A playbook is a markdown file of instructions for **one phase** of **one kind of project**: for example, how to audit a Rust change in verification.

Three parts work together in a phase:

| Part | Owns |
|---|---|
| The binary (`factory`) | Task state, transitions, gates, round caps, and every structured file (findings, questions). |
| The phase skill (`factory-verify`, …) | The shell around the work: checks the task's status, goes to the worktree, follows the playbook, reports the outcome. The same for every project. |
| The playbook | The work itself. Different per project. |

A playbook never names a factory phase transition, and a phase skill never names a tool.

## Declaring playbooks

In the project's `config.toml`, one table per phase:

```toml
[planning]
playbook = "openspec-plan"

[building]
playbook = "rust-build"

[verification]
playbook = "rust-audit"

[publishing]
playbook = "pr-with-evidence"

[revise]
playbook = "revise-round"
```

- A phase's table also takes `checks`: commands the factory runs itself before the task may leave the phase, named as the gate will show them. `{task}` in a command stands for the task's slug. The factory knows no plan format, so "the plan validates" and "every task is done" are checks a project declares, not something the binary knows how to do:

  ```toml
  [planning]
  playbook = "openspec-plan"
  checks = { "plan validates" = "openspec validate {task} --type change --no-interactive" }
  ```

  A set of playbooks says which checks it needs; [../playbooks/README.md](../playbooks/README.md) has them for the OpenSpec set.
- The planning table also takes `plan`: where a task's plan goes, relative to its worktree (`plan = "openspec/changes/{task}"`). The factory never reads the plan. It shows the path as `plan` in `factory status`, so a driver or a board can open it without knowing the planning tool.
- A name is `<name>` or `<set>/<name>`, each part kebab-case, starting with a letter and at most 50 characters. A name resolves to a file of the playbooks directory: `<name>` to `~/.factory/playbooks/<name>.md`, `<set>/<name>` to `~/.factory/playbooks/<set>/<name>.md`. A name can never leave that directory: no `..`, no absolute path, at most one `/`. The playbooks directory and a set folder may be symlinks to directories, so a library kept in its own repository is installed by linking it whole. There is one library, at user level; a repository does not carry playbooks.
- **A project with a phase that has no playbook declared does not run.** A missing playbook for any agent phase makes the whole project not ready, whatever phase its tasks are in: the server starts no agent, and `factory plan` and `factory build` refuse (`project-not-ready`). The reason names the phase and the fix: `no playbook declared for <phase>; set `playbook` under [<phase>] in the config`. There is no built-in fallback.
- A declared playbook whose file is missing is the same error.
- `factory status <task> --json` shows the file of the current phase's playbook as `playbook`, so the phase skill does no lookup of its own. When the phase has none it can use, it shows `playbook_problem` instead, with the reason.
- `factory config` shows the name declared for each phase.

A Rust and a TypeScript project differ only in which names they declare.

### Review and merging

Review and merging have no agent, so no playbook: the factory watches the pull request and merges it itself ([phases.md](phases.md#7-review)). Their tables only say how:

```toml
[review]
auto_merge = "low"                 # never, low, medium or high: the highest complexity that merges alone (default never)
human_paths = ["migrations/**"]    # globs over the files the pull request changes; ** crosses folders (default none)
human_checks = { "coverage kept" = "scripts/coverage-kept" }   # run in the task's worktree; non-zero needs a person (default none)
bots = ["coderabbit"]              # logins read as bots, besides GitHub's own bots and logins ending in [bot] (default none)
max_rounds = 3                     # revise rounds before the task waits for a person (default 3)
poll_secs = 60                     # seconds between two watches of a pull request (default 60)

[merging]
method = "squash"                  # squash, merge or rebase (default: the first the repository allows, in that order)
```

| Key | What it decides |
|---|---|
| `auto_merge` | The highest complexity reported (`--complexity`) that may merge without a person. `never` keeps every pull request for a person. |
| `human_paths` | A pull request that touches a matching file always needs a person. |
| `human_checks` | Commands run in the task's worktree; one that fails makes the route `human`. |
| `bots` | Logins whose comments are a bot's and whose approvals and change requests do not count. Their comments still need an outcome. |
| `max_rounds` | The review ⇄ revise round cap. Reached, the task is blocked in review until a person answers. |
| `poll_secs` | How often the server's scheduler reads each pull request in review or merging. |
| `method` | How the factory merges. |

`auto_merge`, `method` and every glob of `human_paths` are checked when the config is read: an unknown value, or a glob such as `**.sql` (write `**/*.sql`), makes every command on the project fail, naming the file and the allowed values or `invalid human_paths glob '<glob>': <why>`. A glob is never dropped silently. `factory init` writes these tables as commented examples.

### Playbooks come in sets

A set is a folder of the library: `typescript/plan`, `typescript/build` and `typescript/audit` are the files `plan.md`, `build.md` and `audit.md` of `typescript/`. What several sets use, such as a publishing playbook, goes in `shared/` (`shared/publish`). A set is only a folder: the config still declares a playbook per phase, so a project can mix a set with a shared playbook, or with a playbook of its own at the top of the library.

The planning playbook decides what a plan looks like and where it lives. The building and verification playbooks read that plan. So the three must agree on the plan format: `openspec-plan`, `rust-build` and `rust-audit` are one set. A playbook says which plan format it expects in its `Applies to` section, and mixing sets is the user's responsibility.

**The planning playbook states the plan's contract itself**: which sections a design has, how tasks are shaped, what the proposal says about evidence. It must not leave that to a project's own configuration of the planning tool. The first real run showed why: the audit needed sections that only one project's configuration asked for, so in another project the plan validated, was approved and built, and failed in verification. What a later playbook depends on belongs in the set; a project's configuration adds only what is specific to that project.

**A set also says which checks it needs** (see `checks` above), so that a plan missing its contract fails at the plan's gate.

### References

A playbook may point to files next to it, usually in a `references/` folder of its set (`typescript/references/conventions.md`): conventions, templates, examples. It points to them by a path relative to its own file, and the agent reads them when it needs them, with the playbook's path from `factory status` to start from. The factory never lists, reads or validates them, and never scans the playbooks directory: it hands the agent the playbook's path and nothing else. A broken reference is the playbook's problem, found by the agent that follows it.

## The file

```markdown
---
name: rust-audit
phase: verification
description: Audits a Rust change against its design, the conventions, correctness and test strength.
---

# rust-audit

## Applies to
Which projects (language, framework) and which plan format it expects.

## Inputs
What it reads, beyond what every playbook receives.

## Steps
The work, numbered.

## Results
Verification only: which findings get which status. Other phases: what is left behind.

## When to stop for a human
What this playbook cannot decide on its own.
```

The frontmatter is `key: value` lines. The binary checks it: `phase` is required and must match the table the playbook is declared in.

## What a playbook receives

The phase skill hands these over. A playbook must not look them up or ask for them.

| Input | Meaning |
|---|---|
| Task slug | The task's name. It is also the branch name. |
| Worktree | Where to work. Never the main checkout. |
| Task folder | Where the factory keeps the task's files, outside the repository. |
| Base branch | What the task's branch is compared with. |
| Note | What the task entered the phase with: feedback on a plan, the plan gap that sent it back, or `plan revised after: …` when the plan was written again since the last build. Absent on a first pass. |
| Comment | What the human wrote, beyond their answers or decisions, when they last resumed the task in this phase. |
| Failed checks | The checks that failed the last time the gate was tried in this phase, since a human last answered. |
| Failed rounds | How many times the gate failed in this phase, and the history of which checks failed. |
| Open decisions | Verification only, after a human decided: the findings to fix. |
| Round and comments | Revise only: the round's number and reasons (`rebase`, `ci`, `comments`), then each comment of the round with its id, author, whether a person or a bot, file and line when inline, and its body. |

## Rules

Every playbook follows these. Where a playbook and these rules disagree, the rules win.

1. **Nobody is present.** Never ask a question in the conversation, never wait for direction, never present something and stop. What you would ask becomes a recorded question (see [Questions](#questions)). This holds for planning too: it works in rounds, and a round that has something to ask ends with a batch of questions (see [Planning in rounds](#planning-in-rounds)).
2. **Commit, do not push.** Work that is not committed fails the gate. Only the publishing and revise playbooks push. Never force-push, except a revise round's rebase, with `--force-with-lease`.
3. **Do not move the task.** A playbook does not run `factory report`, `advance`, `build` or `answer`. The phase skill reports the outcome.
4. **Stay inside your phase.** A building or verification playbook does not rewrite the plan. If the plan is wrong or incomplete, that is a plan gap: say so and stop, do not work around it.
5. **Use the factory's words.** Results are findings with the statuses below and questions in the format below, not a vocabulary of your own.
6. **Do not weaken the checks.** No disabled tests, relaxed lint rules or edited config to get through a gate.
7. **Be invocable anywhere.** A playbook is read as text by whichever agent runs the phase, often a subagent. It must not depend on slash commands, nor on skills installed on the machine: what it needs beyond its own text is a file of the library (its references), read by a path relative to the playbook. It may tell the agent to load a skill by name, and then it must say what to do if that skill is not available.
8. **Scale to the change.** If a playbook uses parallel subagents, it says when (for example, above a diff size) and works without them when the agent cannot spawn any.

## What a playbook hands back

The phase skill needs one of three answers from a playbook, and turns it into the outcome it reports:

| The playbook ends with | Phase skill reports |
|---|---|
| The work is complete | `done` |
| Something a human must decide (open questions, or findings that need a decision) | `needs-human` |
| The plan is wrong or incomplete | `plan-gap`. The task goes back to planning, blocked, and a human says how to close the gap; their answer is the comment planning starts from. |

Structured files are written **only through the binary**, never by hand. The binary validates every write.

### Findings

Verification's deliverable. One record per finding, kept in the task folder, ordered by severity.

```json
{
  "id": "F2",
  "severity": "high",
  "category": "correctness",
  "location": "src/todo.rs:42",
  "summary": "done flag not persisted on error",
  "status": "needs-decision",
  "risk": "changes the error path",
  "recommendation": "fix"
}
```

| Field | Values |
|---|---|
| `id` | Given by the binary: `F1`, `F2`, … Stable across rounds. |
| `severity` | `critical`, `high`, `medium`, `low`. |
| `category` | `plan`, `conventions`, `correctness`, `tests`. |
| `location` | File and line. |
| `summary` | One line. |
| `status` | See below. |
| `risk`, `recommendation` | Required when the status is `needs-decision`. The recommendation is `fix`, `leave` or `plan`. |

Statuses:

| Status | Meaning | Set by |
|---|---|---|
| `fixed` | The agent fixed it and committed the fix. | agent |
| `needs-decision` | A human must decide: `fix` (change the code), `leave` (accept it) or `plan` (the code is right, the plan must change). | agent |
| `plan-gap` | The plan is wrong; the task goes back to planning. It stays open until a later verification round finds the revised plan closes it, and marks it `fixed`. | agent |
| `left` | Recorded, not fixed. A human can overrule it with `fix` or `plan`. | agent (if the playbook allows it), or a human's `leave` |
| `to-fix` | A human decided `fix`; the agent has not done it yet. | human |

**Which finding gets which status is the playbook's decision**, not the factory's: whether the agent may fix anything on its own, what counts as safe to fix, and whether low-severity findings are recorded as `left` or raised. The playbook states this in its `Results` section. The factory only requires that every finding is recorded: nothing is dropped silently.

The gate: verification cannot end as done while any finding is `needs-decision`, `to-fix` or `plan-gap`. A plan gap leaves the phase by its own outcome, which has no gate.

Commands:

- `factory finding add <task> --severity … --category … --location … --summary … --status … [--risk … --recommendation …]`: the agent records a finding. It can be recorded as `fixed`, `needs-decision`, `plan-gap` or `left`, never as `to-fix`.
- `factory finding list <task>`: every finding, the worst first. With `--json` for an agent; with `--markdown` it prints the verification report that goes in the pull request, so no agent writes that report by hand.
- `factory answer <task> F2=fix F3=leave F4=plan "any comment"`: the human decides. `plan` turns the finding into a plan gap. A finding the agent left can be decided too, which overrules it. The decisions go to the task's history and the comment to its status. Once no finding waits for a decision, a blocked task resumes in verification. Until then it stays blocked, and an answer with no decision in it is refused: deciding is what resumes it.
- `factory finding fixed <task> F2`: the agent marks as fixed a `to-fix` finding it fixed, or a `plan-gap` finding that the revised plan closes.

Findings are kept in `findings.json` in the task folder and can only be recorded and changed while the task is in verification or revise. A finding remembers whether it ever needed a decision: such a finding makes the task's merge route `human`, even once decided. They keep their ids when a task comes back for another round.

### Questions

For everything that is not a verification finding: a requirement that is unclear, a blocked build, evidence that cannot be produced. One record per question, kept in `questions.json` in the task folder. A task keeps every question it ever asked.

```json
{
  "id": "Q1",
  "phase": "planning",
  "question": "What happens to a todo that is already done?",
  "context": "It decides the exit code scripts rely on.",
  "options": [
    { "key": "a", "text": "no-op, exit 0" },
    { "key": "b", "text": "error, exit 1" }
  ],
  "recommendation": "a",
  "status": "open",
  "answer": null
}
```

| Field | Meaning |
|---|---|
| `id` | Given by the binary: `Q1`, `Q2`, … |
| `phase` | The phase the task was in when it asked. |
| `question`, `context` | The question, and why it matters: which decision it unlocks. |
| `options` | The answers offered, lettered by the binary in the order given. Empty for an open-ended question; never just one. |
| `recommendation` | Always present: the letter of an option, or the agent's own answer in words for an open-ended question. |
| `status` | `open` or `answered`; `defaulted` only in tasks answered by an earlier version of the factory, which left the question to the recommendation. |
| `answer` | An option's letter, or the human's own words. |

A question must stand on its own: a human answers it from a board, not from a conversation, so the context, the options and what each one costs have to be in it.

Commands:

- `factory question add <task> --question … [--context …] [--option … --option …] --recommendation …`: the agent asks. Asking does not pause the task; the phase skill reports `needs-human` once everything is asked, which blocks the task.
- `factory question list <task> [--open]`: what the task asked, with the answers. `--json` for an agent.
- `factory answer <task> Q1=b Q2="only on weekdays" "any comment"`: the human answers. An argument that starts with a question's id answers that question, with a letter or in their own words; anything else is a comment, shown as `comment` in the task's status until the next answer or the end of the phase. The task resumes in its phase once every question is answered.

**A human settles every question.** The factory stopped for a human, so a human answers each question, if only by picking the recommendation. Answers to some of the questions are recorded and the task stays blocked; a comment alone while questions are open is refused (`questions-pending`). A resumed task never has a question still waiting. To say "stop asking and get on with it", answer every question and say so in the comment.

## Planning in rounds

Planning has the most questions, and a human answers them from a board, not in a chat. So planning is a loop of rounds, each run with nobody present:

1. The agent reads the task, the earlier answers and its own earlier notes, and explores: the code, the specs, the approaches, the risks.
2. The round ends one of two ways:
   - **Questions**: something that changes the plan is open. The agent writes its notes to `exploration.md` in the task folder, asks a small batch of questions, and the task is blocked.
   - **The plan**: nothing material is open. The agent writes the plan and the task moves to ready to build.
3. The human reads the notes, answers, and the next round starts from the answers.

What replaces the back and forth of a conversation:

- **Dependencies become rounds.** A batch only holds what can be answered now; a question that depends on another's answer waits for the next round.
- **The notes** carry what a conversation would have: what was found, the options compared, diagrams, risks, and the agent's reply to anything the human asked or pushed back on. They are rewritten each round to be current, so they also survive between rounds.
- **A comment** next to the answers is the human's free-form side.
- **A clear task has no question round**: the first round may end with the plan.

Questions and answers are structured; the notes are markdown, since prose and diagrams do not fit a schema.

## Revising a pull request

Once a pull request is open the task is in review, and the factory watches it. When comments wait for an outcome, the pull request conflicts with its base branch, or a check of its head commit is red, the task goes to revise and an agent follows the project's revise playbook for one round. The round's reasons come all at once, in this order:

| Reason | Means | The playbook |
|---|---|---|
| `rebase` | GitHub says the pull request conflicts with its base branch, or the factory tried to rebase it and could not do it cleanly. | Rebases the branch onto the base branch, resolves the conflicts and pushes with `--force-with-lease`. |
| `ci` | A check of the head commit failed, errored, was cancelled, timed out or needs an action. | Fixes it. |
| `comments` | Comments of the pull request wait for an outcome: inline ones, conversation ones, review summaries. | Deals with each and gives it an outcome. |

A pull request that is only behind its base branch, with no conflict, is no reason: the factory rebases and force-pushes it itself, with no agent and no round.

Every comment of the round gets one outcome, recorded through the binary once its work is pushed:

```
factory comment <task> <comment-id> <done|question|follow-up|finding> --note "<one line>" [--reply "<text>"] [--finding <id>] [--question <id>]
```

| Outcome | When | Needs |
|---|---|---|
| `done` | The comment's ask is done, or its question answered. | — |
| `question` | Only a person can decide it. | `--question <Q-id>`, a question recorded first |
| `follow-up` | Worth doing, not in this pull request. The factory creates a backlog task from the note, linked to this one. | — |
| `finding` | A problem recorded rather than fixed here. A finding above `low` makes the merge route `human`. | `--finding <F-id>`, a finding recorded first |

With `--reply` the factory posts the text in the comment's thread itself, and remembers it as its own so it is never a comment to answer. `factory comments <task>` lists every comment with its outcome. A comment from a bot gets an outcome too.

The revise table also takes `checks`, which run in the revise gate after `questions answered`, `work pushed`, `comments answered` and `findings settled`, and before `build`, `test` and `lint`:

```toml
[revise]
playbook = "revise-round"
checks = { "typecheck" = "npm run typecheck" }
```

The round ends with `done` and the pull request's complexity as it is now (`--complexity <low|medium|high> --complexity-reason "<text>" [--deploy-steps] [--manual-rollback]`); the factory keeps the highest ever reported. A revise round never sends the task back to planning: there is no `plan-gap` in revise.

### Divergences from the playbooks of factory-playbooks#3

The publishing and revise playbooks of [sergigp/factory-playbooks#3](https://github.com/sergigp/factory-playbooks/pull/3) (`publish.md`, `revise-round.md`) are used as written, except:

- **Steps 7–8 of `revise-round.md` are one step**: `factory comment <task> <id> <outcome> --note "…" --reply "<text>"`. The agent does not reply with `gh`: the factory posts the reply, and would take a reply by `gh` for a new comment to answer.
- **The `rebase` reason only comes for conflicts**, or for a rebase the factory could not do cleanly. A branch that is only behind is rebased by the factory, so the playbook never rebases it just to bring it up to date.

## Per phase

| Phase | The playbook must leave | It must not |
|---|---|---|
| Planning | Each round: either questions asked and the notes written, or a plan in the worktree, committed, in the format its set expects, and complete enough to build without further questions. | Start implementing; ask in a conversation. |
| Building | The plan implemented, with tests, committed. Whatever the plan format uses to mark progress (ticked tasks) brought up to date. | Change the plan; push. |
| Verification | Every finding recorded; fixes committed. | Decide a `needs-decision` finding; re-audit from scratch when it comes back only to apply decisions. |
| Publishing | The branch pushed and a pull request open against the base branch, with its description and evidence; the pull request's risk for the phase skill to report (`--complexity`, `--complexity-reason`, `--deploy-steps`, `--manual-rollback`). | Open a second pull request; merge. |
| Revise | Every reason of the round dealt with: conflicts resolved by a rebase, red CI fixed, every comment of the round given an outcome; the fixes committed and pushed; the round's risk for the phase skill to report. | Merge; reply to a comment with `gh`; rewrite the plan. |

Whatever a phase's gate runs (build, test, lint, and the checks declared per phase) is the factory's business: a playbook should run the same commands before finishing, but the gate decides.

## Adapting an existing command

Most playbooks start as a command written for a human at the keyboard. Converting one is the same handful of edits each time:

| The command says | The playbook says |
|---|---|
| "Ask the user", "stop and wait", "present the report" | Record a question or a `needs-decision` finding, and end. |
| "Never commit, the user reviews the diff" | Commit. |
| "Which change? ask" | The task slug is given. |
| Its own result vocabulary | The factory's statuses. |
| "Hand this to another command" (update the plan, open the pull request) | End with the matching answer (plan gap, done). The next phase does it. |
| "Run `/some:command`" | The steps themselves, or "load skill X". |
| Fixed fan-out of subagents | A rule for when, and a path without them. |

### Worked example: `/rust:audit-change` → `rust-audit`

| In `/rust:audit-change` | In `rust-audit` |
|---|---|
| Step 0: if no change is given, list them and ask. | The change is the task slug. |
| A failing test: "stop the audit and ask the user". | A `critical` finding, `needs-decision`. |
| Lanes: decide, auto-fix, auto-test, plan-gap. | `needs-decision`, `fixed` (after the fix is applied and committed), `fixed`, `plan-gap`. |
| "Drop `low` findings entirely." | Record them as `left`. |
| "Never commit. The user reviews automatic fixes with `git diff`." | Commit each automatic fix. |
| Step 7: "Present the report. Stop here and wait for direction." | Record the findings and end. The human decides with `factory answer`. |
| Step 8: apply the chosen fixes; hand plan gaps to `/opsx:update`. | Fix the `to-fix` findings when the task comes back; a plan gap ends the phase. |
| A design without its contract sections is a plan-gap finding. | Unchanged, which is why `rust-audit` belongs to a set whose planning playbook writes those sections. |
| Four parallel passes plus one verifier per finding, always. | The same passes; in parallel only when the agent can spawn subagents and the diff is large enough to be worth it. |

## Not covered here

- **Closing the plan.** With OpenSpec a change is archived once it is merged. The factory merges the pull request but runs no agent after it, so nothing does that today.
- **A missing playbook is not checked by the gate.** The server starts nothing without one, and the phase skill refuses to run; nothing in the binary stops a task driven by hand from being reported done without one.
- Evidence and what publishing checks are workflow questions, not playbook questions. They are listed in [todo.md](todo.md).
