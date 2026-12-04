# Tasks

## Walking skeleton

- [ ] Make `Task.agent_started_at` optional (`?: string | null`) in `apps/desktop/src/api/factory.ts` and add the private `agentElapsed(task, now): string | null` in `apps/desktop/src/board/task-text.ts`, used by `statusOf` and `schedulerLine` in place of their inline `=== null` checks, with today's behaviour as its body (`task.agent_started_at === null ? null : elapsed(task.agent_started_at ?? "", now)`, so an absent field still gives NaN until the behaviour tasks). Done when `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --web` pass with no new test.

## Behaviour

- [ ] `TaskCard.test.tsx`: `it("should show a running agent without a time if the factory does not send when it started")`: a running building task with no `agent_started_at` key reads "Agent is building", with no "NaN" on the card.
- [ ] `LogsTab.test.tsx`: `it("should say an agent is at work if the factory does not send when it started")`: the Logs tab of that task starts with "An agent is at work.".
- [ ] `task-text.test.ts`: `it("should leave the elapsed time out if the agent's start is not a valid time")`: `agent_started_at: "not a time"` gives "Agent is building" and the scheduler line "An agent is at work." (`agentElapsed` returns null when the start does not parse).

## End to end

- [ ] `e2e-tests/tests/live-updates.spec.js`: in `the board follows an agent and another client without a reload`, after the first "Agent is planning", assert the Planning card's status reads exactly "Agent is planning · <1 min".

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Missing start, against the real program: with FACTORY_HOME in a temporary directory, set up a factory as `e2e-tests/helpers/factory.js` does (a git repo, `factory init`, its config pointing the agent at `e2e-tests/fakes/agent.mjs` with `E2E_STATE` scripting `planning: hold`), start `factory serve --listen 127.0.0.1:<free port>` from a build with the `web-ui` feature, add a task and `factory plan` it. In the Playwright MCP browser, route the board's `GET /tasks` responses through a handler that deletes `agent_started_at` from every task, open the board, and assert the Planning card reads "Agent is planning", the page text contains no "NaN", and the task's Logs tab starts with "An agent is at work."; screenshot the card.
- [ ] Known start, against the same server without the route: the Planning card reads "Agent is planning · <1 min"; screenshot it. Then release the agent, stop the server and delete the temporary FACTORY_HOME.
