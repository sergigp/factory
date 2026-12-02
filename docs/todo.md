# To do

Open work on the factory, written so that an agent with no other context can pick an item up. Each item says what is wrong today and, where known, what to do. Done items are removed, not marked.

The factory moves a task through phases ([phases.md](phases.md)). The `factory` binary owns state, transitions, gates and round caps; a phase skill (`skills/factory-*`) and the project's playbook ([playbooks.md](playbooks.md)) tell an agent how to do the work. Most items below came from the first real runs, in a `todo-cli` sample repository, in November 2026.

## Status and the question loop

- **The status does not say that a task resumed after an answer.** A resumed task looks like a fresh one. `comment` shows only if the human wrote one; the answers themselves are only in `factory history`. The status should carry the answer, or at least say there is one.
- **`reported` is `null` after a needs-human report.** `blocked` holds the reason, but an agent reading the status expected the outcome in `reported`.
- **The status does not show the base branch.** The phase skill hands it to the playbook, and `factory config` shows it, but `factory status` does not.

## Publishing

- **The publishing gate only checks that a pull request is open.** It should also check that the pull request's head is the worktree's `HEAD`, that GitHub reports no conflicts, and that its checks are green. Today CI is checked only if the project declares a check such as `"ci green" = "gh pr checks {task}"`.
- **The gate passes trivially on a task that comes back.** The pull request is already open, so the gate cannot tell that nothing was pushed. It should check that the remote branch is at the local commit.
- **`ci green` does not check which commit.** `gh pr checks` right after a push can report the previous run.
- **A moved base branch.** The `pr-with-evidence` playbook rebases and runs the checks again. Open: whether verification should run again after a rebase that brought in other people's code.
- **Evidence has no handoff.** A plan can ask for command output or screenshots in the pull request, but building has nowhere to put them: in the first run the output survived only in the build agent's final message. Evidence needs a place in the task folder, and a way for a task to declare what publishing must attach.

## What the phases leave unsaid

- **The gate is not compared with what CI runs.** A project can declare a format check (`checks = { "format" = "cargo fmt --check" }`), but nothing makes the gate match CI, so a gate can pass while CI fails.
- **A phase with no checks declared has no gate for its plan.** A project that forgets the plan's checks passes planning with no check, and building on committed work and the build alone. `factory init` could warn, or a playbook could list the checks it needs in its frontmatter.
- **Commit guidance.** Playbooks say "commit, do not push". Still unsaid: the commit convention, and one commit or several.
- **Documentation outside the plan.** Whether building may update the README or other docs the plan does not list is not said.
- **A missing playbook is checked only before a run.** The server starts nothing without one, but an agent driven by hand can still report done in a phase that has none.
- **When to ask.** The backlog confirmation in `factory-next` and "do not guess" in `factory-plan` both need a clearer rule for when to ask a human.
- **The planning gate cannot tell whether a plan gap was addressed.** It runs the same checks the old plan already passed. Nothing checks that the plan changed.
- **The plan's contract is only partly checked.** A design that needs `## Types & Signatures` and lacks it passes the plan's gate and fails in verification.

## Playbooks

- **Profiles:** `factory init --profile rust-openspec` would write a matched set of playbooks and checks. The planning, building and verification playbooks share a plan format, so they only work as a set.
- **TypeScript playbooks**, from `/typescript:audit-change` and the `typescript-architect` skill. Only the Rust set exists.
- **Scaling hints:** whether a playbook may be told the size of the change, or that it runs as a subagent, to decide whether to fan out.
- **Showing the plan.** The status shows the plan's path, but the plan lives in a worktree outside the repository, which a human cannot open from a session's file pane.
- **Closing the plan.** With OpenSpec a change is archived once merged. The factory stops at the pull request, so nothing does it.
- **Where playbooks are kept.** They live in this repository's `playbooks/`, and a library is linked whole as `~/.factory/playbooks`. Whether this repository keeps any once a library of their own (`factory-playbooks`) holds them is open.
- **The preflight does not check the tools a playbook needs.** It checks the programs the declared checks and commands run; a tool a playbook tells the agent to use and no check runs is not checked.

## Commands

- **`factory feedback` only works in `ready-to-build`.** It should work in every phase, published included: the moment a human has something to say is most often when reading the pull request, and then the only moves are `close` and `cancel`. To decide before building it:
  - Where the task goes. Feedback on the plan goes back to planning; feedback on the code only needs building. Either the human says which, or planning always runs and decides that the plan stands.
  - What happens to an agent that is running the task: refuse while the run lock is held, or stop it.
  - A task that returns after `published` already has an open pull request, and the publishing gate passes without a push (see Publishing).
  - Whether verification audits the whole branch again or only what came after.
- **A task the scheduler cannot start waits until something asks again.** A task whose project was not ready starts by itself once it is. Any other failure is shown in `factory scheduler status` and tried again only when the task changes, on `factory scheduler resume`, or on `factory run <task>`.
- **`factory cancel` says nothing about the worktree it removed or the branch it kept.** It prints the task.
- **`factory finding fixed` prints the whole finding list** on every call.

## Seen in runs, not yet acted on

- **Tests added by verification are not in the plan's test plan.** They are recorded in the findings; whether the plan should be updated is open.
- **Whether the failing run of each test cycle happened** rests on the builder's word.
- **The reviewer sees findings about the factory's own bookkeeping** (a stale plan, a plan gap) in the pull request's verification table.
- **`rust-architect` on a tiny program** assumes layers a single-file program does not have.
- **`gh` older than 2.99 cannot attach images**, so any task that needs one stops for a human on that machine.
