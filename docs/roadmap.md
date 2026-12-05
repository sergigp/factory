# Roadmap

Where the factory is going, the order to build it in, what has been decided and what is still open.

## Vision

A task board across repositories, served by a factory that runs on an always-on machine and is followed from a laptop or a phone. A human adds a task as a prompt. The factory turns it into an OpenSpec change, asking questions along the way, and once the plan is approved it builds, verifies and publishes the change, then follows it through review, merge and deploy. In any phase an agent can ask for human advice, which pauses the task until answered.

The aim is not to automate everything. Automation grows step by step, and a human gate is removed only when the data shows it is no longer catching anything.

## Starting point

Before the factory, the flow was run by hand: create an OpenSpec change, apply it, run the language audit command, run the finish command, and let an automation babysit and merge the pull request. The human was the scheduler (typing the next command) and the judge (reading the audit output). The first goal was to put the rules into the binary, so that the scheduler role can then be handed to an agent or to the binary itself.

## Iterations

Each iteration is usable on its own. Iterations 1, 2, 3, 4, 5, 7 and 8 are built; 6 is open.

1. **Binary and phase skills** (built). The `factory` binary holds the task record, the transition table, gates and caps. One skill per phase covers planning, building, verification and publishing. A task starts from a description, is planned interactively, and after approval goes through to an open pull request. A human in an agent session drives it by running the next phase. A command-line listing of tasks is the first "board".
2. **Question loop** (built). Agents can ask, a human answers, the task resumes in the same phase.
3. **Planning with explore** (built). Planning starts with OpenSpec explore and passes the task on to a drafted change: the `openspec-plan` playbook.
4. **Review handling** (built). The server watches each open pull request with `gh` (review): comments, conflicts and red CI start a revise round with an agent, a branch only behind is rebased by the factory, and a pull request ready for its merge route is merged by the factory (merging), which then closes the task. The route is `auto` or `human`, decided from the complexity the agents report and hard rules; a `human` route waits for a person's approval. See [phases.md](phases.md#7-review).
5. **Unattended driver and queue** (built). The binary spawns the agent sessions itself, and approved tasks are picked up without a human starting each run. Built as the scheduler of the factory server ([server.md](server.md#running-agents)): it starts a fresh agent per phase for every task that waits on one, a few at a time, with nobody at a terminal. The desktop app tells a human, with a system notification, when a task starts waiting on them.
6. **Deploy detection** (open). Merged to deployed.
7. **Board UI** (built). A desktop app, described in [desktop-app.md](desktop-app.md), whose front end a phone also opens as a page. It holds no rules. Plans are approved or sent back from it.
8. **Factory server** (built). The factory runs as a server on an always-on machine; the command line, the app and agents are its clients. See [server.md](server.md). Iteration 5's loop and iteration 7's live data both rest on it.

## Decisions

| Decision | Reason |
|---|---|
| One project per repository, many projects per factory | A task belongs to one repository; the board shows all of them. |
| A task is one worktree, branch, plan and pull request | A task is a deliverable; one name identifies all of them. |
| Blocked is a state of a task inside its phase, not a phase | The task must resume where it stopped, and a separate phase would lose that. |
| Failures and reached caps block the task the same way as an agent's question | One place to look for everything that waits on a human. |
| Planning ends when its gate passes; approval happens in ready to build | Separates producing the plan from judging it. |
| Verification may edit code | Small fixes should not need a trip back to building. Findings that need judgement go to a human, who decides what to fix. |
| Publishing is its own phase | Preparing the pull request and its evidence is real work with its own deliverable. |
| The factory takes a pull request to merged | It watches the pull request by polling `gh` (no webhooks), answers its comments in revise rounds, and merges it itself. A person is needed only where the risk says so: the merge route. |
| Once a pull request exists, the task never goes back to planning, building or verification | Review moves only between review and revise, on to merging; what does not belong in the pull request becomes a follow-up task. |
| The merge route is never lowered by an agent | The highest complexity ever reported counts, hard rules force `human`, and only a person sets `auto` back. |
| A deterministic binary holds the rules; agents work through commands and skills | The same split OpenSpec uses. Predictable routing, enforceable caps, resumable. |
| The driver is swappable | The binary refuses illegal moves, so a human, an orchestrating agent or the binary itself can drive without changing the rules. |
| A task starts from a description | The human says what is wanted; planning turns it into a plan. |
| Planning runs in rounds, with nobody present | A human answers from a board, not in a chat. Each round ends with a batch of questions or with the plan, so planning works like every other phase. |
| The core is written in Rust | A library plus the binary; the transition table maps onto enums. |
| The board UI is lightweight and native, no Electron | It is presentation only and should cost little to run. |
| The board UI is Tauri, with a React front end | A small shell over the system WebView; the same front end also runs in a browser. |
| The factory runs as a server; every front end is a client | Agents keep running when the laptop sleeps, the state lives on one machine, and a phone can follow it. One writer instead of several processes sharing files. See [server.md](server.md). |
| Remote access through Tailscale | No port open to the internet and no accounts to build; the tailnet decides who connects. |

## Open questions

- **Notifications on the phone:** the desktop app notifies through the system; the front end opened as a page, on a phone or in a browser, does not.
- **Deploy detection:** how a repository tells the factory a change is live, and what happens in repositories with no deploy.
- **Evidence:** how a task declares what publishing must attach.
- **Concurrency:** the server limits agents per machine (`max_agents`, 3 by default); the right default is open.

## Later ideas

- **Plan pre-flight:** an agent reviews a plan for ambiguity before a human sees it. Most downstream failures are plan failures.
- **Feedback into conventions:** findings that recur in verification become rules for planning and building, so they stop recurring.
- **Tuning auto-merge from data:** `[review] auto_merge` is set by hand per project; raise it only once there is data, for example a long run of pull requests where review changed nothing.
