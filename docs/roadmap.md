# Roadmap

Where the factory is going, the order to build it in, what has been decided and what is still open.

## Vision

A task board across repositories, served by a factory that runs on an always-on machine and is followed from a laptop or a phone. A human adds a task as a prompt. The factory turns it into an OpenSpec change, asking questions along the way, and once the plan is approved it builds, verifies and publishes the change, then follows it through review, merge and deploy. In any phase an agent can ask for human advice, which pauses the task until answered.

The aim is not to automate everything. Automation grows step by step, and a human gate is removed only when the data shows it is no longer catching anything.

## Starting point

Today the flow is run by hand: create an OpenSpec change, apply it, run the language audit command, run the finish command, and let an automation babysit and merge the pull request. The human is the scheduler (typing the next command) and the judge (reading the audit output). The first goal is to put the rules into the binary, so that the scheduler role can then be handed to an agent or to the binary itself.

## Iterations

Each iteration is usable on its own.

1. **Binary and phase skills.** The `factory` binary holds the task record, the transition table, gates and caps. One skill per phase covers planning, building, verification and publishing. A task starts from a description, is planned interactively, and after approval goes through to an open pull request. A human in an agent session drives it by running the next phase. A command-line listing of tasks is the first "board".
2. **Question loop.** Agents can ask, a human answers, the task resumes in the same phase.
3. **Planning with explore.** Planning starts with OpenSpec explore and passes the task on to a drafted change.
4. **Review handling.** Poll GitHub reviews, merge on approval, route requested changes back to building. A first version, driven by a skill, was built and then removed: for now the factory's output is an open pull request, and this is to be designed again.
5. **Unattended driver and queue.** The binary spawns the agent sessions itself, and approved tasks are picked up without a human starting each run. The first half is built: `factory run` drives one task in the foreground, a fresh agent per phase, from planning to an open pull request. Still to do: a loop over every task, concurrency limits, and telling a human when a task starts waiting on them. These become the scheduler of the factory server ([server.md](server.md)), which runs agents with nobody at a terminal.
6. **Deploy detection.** Merged to deployed.
7. **Board UI.** A desktop app, described in [desktop-app.md](desktop-app.md), whose front end a phone also opens as a page. It holds no rules, so it can be built alongside the other iterations rather than last.
8. **Factory server.** The factory runs as a server on an always-on machine; the command line, the app and agents are its clients. Designed in [server.md](server.md). Iteration 5's loop and iteration 7's live data both rest on it.

## Decisions

| Decision | Reason |
|---|---|
| One project per repository, many projects per factory | A task belongs to one repository; the board shows all of them. |
| A task is one worktree, branch, OpenSpec change and pull request | A task is a deliverable; one name identifies all of them. |
| Blocked is a state of a task inside its phase, not a phase | The task must resume where it stopped, and a separate phase would lose that. |
| Failures and reached caps block the task the same way as an agent's question | One place to look for everything that waits on a human. |
| Planning ends when the change validates; approval happens in ready to build | Separates producing the plan from judging it. |
| Verification may edit code | Small fixes should not need a trip back to building. Findings that need judgement go to a human, who decides what to fix. |
| Publishing is its own phase | Preparing the pull request and its evidence is real work with its own deliverable. |
| The change is archived after review approval, just before the merge | Building and planning always have a live change to work from when a task comes back, and the reviewer sees the proposal and spec deltas in the pull request. The cost is one more CI run on an approved pull request. |
| Code review happens through GitHub reviews | No review interface to build; the factory reads the verdict from the pull request. |
| The factory merges after approval | The human decides, the factory acts. |
| Changes requested goes back to building | The task then passes verification and publishing again before review. |
| Deployed is detected by polling after merge | How a repository reports a deploy is defined later. |
| A deterministic binary holds the rules; agents work through commands and skills | The same split OpenSpec uses. Predictable routing, enforceable caps, resumable. |
| The driver is swappable | The binary refuses illegal moves, so a human, an orchestrating agent or the binary itself can drive without changing the rules. |
| A task starts from a description | The human says what is wanted; planning turns it into a change. |
| Planning runs in rounds, with nobody present | A human answers from a board, not in a chat. Each round ends with a batch of questions or with the plan, so planning works like every other phase. |
| The core is written in Rust | A library plus the binary; the transition table maps onto enums. |
| The board UI is lightweight and native, no Electron | It is presentation only and should cost little to run. |
| The board UI is Tauri, with a React front end | A small shell over the system WebView; the same front end also runs in a browser. |
| The factory runs as a server; every front end is a client | Agents keep running when the laptop sleeps, the state lives on one machine, and a phone can follow it. One writer instead of several processes sharing files. See [server.md](server.md). |
| Remote access through Tailscale | No port open to the internet and no accounts to build; the tailnet decides who connects. |

## Open questions

- **Stale approvals:** the archive commit lands after approval. In a repository that dismisses approvals on new commits, it would drop the approval.
- **Plan approval interface:** code review has GitHub; approving a plan has nothing yet.
- **Notifications:** how a human is told a task waits on them, on the desktop and on the phone.
- **Deploy detection:** how a repository tells the factory a change is live, and what happens in repositories with no deploy.
- **Evidence:** how a task declares what publishing must attach.
- **Review comments without a verdict:** treated as changes requested, or ignored until an explicit verdict?
- **Review feedback that contradicts the plan:** should go to planning rather than building; who decides which?
- **Concurrency:** today one `factory run` runs one agent at a time. The server limits agents per machine (`max_agents`); the right default is open.

## Later ideas

- **Plan pre-flight:** an agent reviews a plan for ambiguity before a human sees it. Most downstream failures are plan failures.
- **Feedback into conventions:** findings that recur in verification become rules for planning and building, so they stop recurring.
- **Auto-merge by risk class:** only once there is data, for example a long run of pull requests where review changed nothing.
