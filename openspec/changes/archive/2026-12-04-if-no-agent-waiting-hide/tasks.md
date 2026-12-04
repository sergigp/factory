# Tasks

## Behaviour

- [x] `it("should show no strip if nothing waits anywhere")` in `apps/desktop/src/board/WaitingStrip.test.tsx`, replacing `it("should say nothing needs you if nothing waits")`: `WaitingStrip` renders nothing when no task of the project and no other project waits.
- [x] `it("should show only the other projects if nothing waits here")` in `apps/desktop/src/board/WaitingStrip.test.tsx`: with nothing waiting here and `yarrtube` waiting, the strip shows the "1 waiting in yarrtube" pill without the "Waiting on you · 0" heading or "Nothing here needs you.".

## End to end

- [x] `e2e-tests/tests/happy-path.spec.js`, `a task goes from the board to a published pull request and is closed`: replace the assertion on "Nothing here needs you." with one that the "Waiting on you" region is hidden once the task is published; run `scripts/run-tests.sh --e2e` and see it pass.

## Verification

- [x] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [x] Manual (agent), nothing waiting anywhere: start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory, register a project with one task left in the backlog through the CLI, open the served board with the Playwright MCP browser and assert there is no region named "Waiting on you" and no text "Waiting on you · 0" above the columns; take a screenshot.
- [x] Manual (agent), something waiting elsewhere: in the same `FACTORY_HOME`, register a second project and make one of its tasks wait on the human through the CLI (start planning, then `factory report <task> needs-human --reason "<reason>"`); on the first project's board assert the "Waiting on you" region holds only the button "1 waiting in <second project>" and no "Waiting on you · 0" heading, click it and assert the second project's board shows "Waiting on you · 1"; take a screenshot, then stop the server and delete the temporary `FACTORY_HOME`.
