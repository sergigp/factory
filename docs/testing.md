# Testing

Every test runs over a temp directory and fakes: nothing reaches a real agent, GitHub or the network, and nothing needs a global git identity.

## How the tests are organised

| Where | What it covers |
|---|---|
| `crates/factory-core` | The domain, the storage and the adapters, and the API the front ends call, over a factory in a temp directory with fakes for time, git, GitHub, the shell and agents. What the services do (running a phase, watching a pull request, checking a project is ready) is tested through that API, one file per verb, not service by service. The git adapter's tests run the real `git` over a repository they create. |
| `crates/factory-cli` (unit tests) | Each verb over the API called in the same process. This is where the rules are tested: legal moves, gates, round caps, refusals and what each verb prints. The verbs that ask the server to run agents (`run`, `scheduler`) are tested against a real server on a free port. |
| `crates/factory-server` | What the server adds over the API: the routes, the statuses, the events, the logs, hosts and origins, on a free port of this machine (with `--features web-ui`, also the board served at `/`); and the scheduler, with agents that are scripts in the test's process. |
| `crates/factory-cli/tests/` | Process-level tests: the real `factory` binary against a real `factory serve`, with scripts standing in for the agent and `gh`. Each lives in its own test binary, since spawning processes would briefly hold the unit tests' lock files. |
| `apps/desktop` (`*.test.ts`, `*.test.tsx`) | The desktop app's logic and components (Vitest), each test over an in-memory fake factory it seeds with the board it needs, and a fixed clock: there is no server to talk to. A contract suite holds the fake to the server: the same scenarios run against the fake here and against a real `factory serve` (see [Running them](#running-them)). |
| `e2e-tests/` | The board in a browser (Playwright) against a real `factory serve` built with the web UI, with a scripted agent and a fake `gh`. See [End to end](#end-to-end). |

The core's fakes and temp-directory helpers are behind its `test-support` feature, so the server's and the command line's tests reuse them.

## Running them

`scripts/run-tests.sh` runs the suites the same way locally and in CI (`--help` lists them). The front end and the end-to-end suite need Node 24 (LTS), the version in `.nvmrc` that CI uses (`nvm use`); newer Node works too.

```bash
scripts/run-tests.sh --lint --rust          # fmt, clippy, shellcheck, desktop typecheck/lint; then cargo test
scripts/run-tests.sh --all                  # lint, rust, web-ui, web, e2e
scripts/run-tests.sh --coverage             # cargo llvm-cov, then Vitest's (@vitest/coverage-v8 is a devDependency)
```

It checks the tools it needs first, installs `apps/desktop/node_modules` and `e2e-tests/node_modules` and builds `apps/desktop/dist` when missing or stale, and prints one line per phase. The suites always run in the order lint, rust, web-ui, web, e2e, coverage, whatever the order of the flags. When a phase fails it prints the failing tests and keeps the logs (in `TEST_LOG_DIR` when set).

The contract suite's run against the server is skipped by `--web` and a bare `npm test`, which have no `FACTORY_BIN`; `--e2e` (so CI) runs it.

The suites by hand:

| Suite | Command |
|---|---|
| `--rust` | `cargo test` (the default members: the Tauri crate is left out) |
| `--web-ui` | `(cd apps/desktop && npm ci && npm run build)`, then `cargo test -p factory-server --features web-ui` |
| `--web` | `npm --prefix apps/desktop test` |
| `--e2e` | `cargo build -p factory-cli --features web-ui`, then the desktop app's contract suite against that binary, `FACTORY_BIN=$PWD/target/debug/factory npm --prefix apps/desktop test -- src/api/http-factory.contract.test.ts`, then `FACTORY_BIN=$PWD/target/debug/factory npm --prefix e2e-tests test` (an absolute path: npm runs the suite from its own folder) |

## End to end

`e2e-tests/` drives the board as a user would, in headless Chromium, against the real binary: every test gets a factory of its own (`helpers/factory.js`, through the `factory` fixture of `helpers/fixtures.js`):

- a temp directory with `FACTORY_HOME`, a `todo-cli` repository with one commit on `main`, and a playbook for every phase;
- `factory serve --listen 127.0.0.1:0`, started from `FACTORY_BIN` and stopped (SIGTERM, with its agents) when the test ends; the page's `baseURL` is that server, which serves the board at `/`;
- the project set up through `factory init`, then its config edited as a user would: the agent's `command`, the phases' playbooks (revise included), a planning check (`plan written`), a `test` command, so every gate can pass or fail, and `[review]` with `auto_merge = "low"` and `poll_secs = 1`, so a pull request is watched every second;
- `fakes/agent.mjs` as the agent: it acts through the command line against the server that started it (`question add`, `finding add`, `finding fixed`, `comment`, `report`), commits in the worktree, opens the pull request with `gh pr create` and pushes in revise. What it does in each session is scripted per phase by the test (`factory.scriptAgent({ planning: ['ask', 'plan'] })`; `hold` waits for `factory.release(phase)`); with nothing scripted it does the phase's work and reports done (`rich-plan` writes a plan with a table and diagrams). It also stands in for the title agent;
- `fakes/bin/gh` first on the server's `PATH`: logged in, with the pull requests kept in the state directory, and answering the calls of a watch (the pull request, its checks, reviews and comments, labels, replies, the merge), each logged for `factory.ghCalls()`. A test acts "on GitHub" through it: `factory.merge(slug)` merges one, `factory.comment(slug, …)` leaves a comment, `factory.approve(slug, login)` approves the head commit, and `factory.holdCi()` / `factory.passCi(slug)` keep CI running and then pass it. `factory.setReviewPollSecs(secs)` slows the watch down, for a test where the user, not the next watch, must act on the pull request.

Setup goes through the server's API and the command line, never through the task files. A test that fails keeps its trace, screenshot, and the server's and the agent's logs under `e2e-tests/test-results/`.

| Spec | What it covers |
|---|---|
| `happy-path.spec.js` | A task added on the board, planned (the agent asks, the user answers), approved, built, verified, its pull request opened and shown with its link, then merged by the factory on route `auto` and closed. |
| `refusals.spec.js` | A gate that keeps failing (the checks and their output on the board, then a comment that gets planning going); a project that is not set up says what it misses, starts nothing, and starts once it is set up; a cancel that would lose uncommitted work, done once the user ticks "Discard the uncommitted work"; a task whose short name is taken, added under the next free one. |
| `cancel.spec.js` | A task cancelled from its screen while its agent is at work: the agent is stopped, and the task shows in Done today as "✕ Cancelled at HH:MM". |
| `live-updates.spec.js` | The board and a task's page following the agent and another client through the event stream, without a reload; the board catching up when the network comes back, and replacing an event stream that went silent. |
| `findings.spec.js` | A finding decided on the board: fixed, then the pull request waits for a person in Review, since a finding that needed a decision forces the `human` route; or sent back to planning as a gap in the plan. |
| `review.spec.js` | The review loop through the fake `gh`: a review comment sends the pull request to revise, the agent answers it, and it merges after; and a pull request that needs a person merges once approved from the task screen. |
| `plan-viewer.spec.js` | A plan as the board shows it, drawn by the real diagram library: a GFM table, a diagram with its source and full size, a diagram that cannot be drawn shown as its source with the reason, a diagram that cannot run a script or navigate, and the library loaded only once a plan has a diagram. |
| `archive.spec.js` | A task cancelled before the last 3 days leaves the board for the Archive, opens there read-only and is copied into a new backlog task; an archived task shows its cost and agent time in its row, the archive totals and the cost by phase, and sorts by most expensive. |
| `attachments.spec.js` | Images added with a task, with an answer and with feedback on its plan reach the planning agent (listed in its plan), are stored with the task and open at full size from its request. |
| `build-progress.spec.js` | A build ticking its plan's tasks: the Running card shows how far it has got and the agent at work, the sidebar the Claude usage it printed, the task's documents the task list's progress, all without a reload. |
| `live-tail.spec.js` | A Running card shows the last tool calls of its agent's log, and no live tail once the agent is done. |
| `queue.spec.js` | A queued task dragged to the front of the board's Queue takes its place there, in the whole queue of every project and in the scheduler's order. |
| `request-editor.spec.js` | A backlog task's request edited in place saves by itself, an image is removed from it, and planning then starts. |
| `titles.spec.js` | A task added shows "Naming the task…" until the title agent names it, then its number and title; editing a backlog task's request gives it a new title. |
| `board-moves.spec.js` | The moves on the board's Needs you cards, without opening the task: Build approves a plan, Approve and merge merges a pull request that needs a person, Retry sends an agent back to a task stuck on its gate. |
| `check-now.spec.js` | "Check now" on a task in review watches its pull request at once: one whose CI passed since merges there and then. |
| `close-if-merged.spec.js` | A pull request the factory merged but could not clean up after (work in the worktree would be lost): "Close if merged" says why it cannot close yet, and closes the task once the work is out of the way. |
| `delete.spec.js` | A backlog task deleted from its screen, and the record of a task cancelled today removed: either is gone from the board and the factory. |
| `log-fallback.spec.js` | A session's log whose stream fails is read whole instead, and the dialog says the stream stopped. |
| `route.spec.js` | A pull request's route switched from the task screen, to needing a person and back; one above the project's complexity limit stays with a person, and the user is told why. |
| `usage-limit.spec.js` | A task held in the Queue by Claude's usage limit, without counting the attempt as a stall, that is planned once the scheduler is resumed. |

```bash
cargo build -p factory-cli --features web-ui
cd e2e-tests && npm ci && npx playwright install chromium
FACTORY_BIN=$PWD/../target/debug/factory npm test
```

`npm test` refuses to start without `FACTORY_BIN`. With `CI` set, a failing test is retried twice.

## CI

`.github/workflows/ci.yml` runs `scripts/run-tests.sh --ci` (lint, rust, web-ui, web and e2e with the contract suite, with `CI=true`) on every push to `main` and every pull request, on `ubuntu-latest`. A newer push cancels the run it supersedes. It installs Playwright's Chromium, with the system libraries it needs, before the suites. When it fails, the phases' logs and the end-to-end suite's `test-results/` (traces, screenshots, the server's and the agent's logs) are uploaded as the `test-logs` artifact. A separate job, `openspec-archived`, fails while `openspec/changes/` holds a change that is not archived.

## Conventions

Some conventions are rules that fail in seconds: in `cargo test`, clippy and the desktop app's lint. [conventions.md](conventions.md) lists them, says why each holds, and how to take a file out of a rule's baseline.

## How strong the tests are

Line coverage says what runs, not what is checked. `cargo mutants` changes the code one mutant at a time and fails when no test notices: [mutation-testing.md](mutation-testing.md) has the commands for the domain and the scheduler, and what to do with a mutant no test catches. It is slow and not part of CI: run it on what you changed (`--in-diff`) before changing the rules.
