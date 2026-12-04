# Tasks

## Walking skeleton

- [x] Add `inProgressSummary(tasks)` to `apps/desktop/src/board/task-text.ts`, returning today's text (`count(n, "task") + " in progress"`, the in-progress phase list moved from `Board.tsx`), and use it in `Board.tsx`'s top bar in place of the inline text. Done when `scripts/run-tests.sh --web-ui` and `--web` pass unchanged.

## Behaviour

- [x] `it("should count the tasks in progress by phase and the cancelled ones")` in `Board.test.tsx` (replacing "should count the tasks in progress and the cancelled ones"): the top bar shows "5 tasks in progress (1 planning, 1 ready to build, 2 building, 1 verifying)" and "2 cancelled".
- [x] `it("should say how many tasks are in progress in each phase")` in `task-text.test.ts`: the breakdown in phase order, phases with none left out, "verifying" for verification, backlog/published/closed/cancelled not counted.
- [x] `it("should say no task is in progress without a breakdown")` in `task-text.test.ts`: "0 tasks in progress".
- [x] `it("should say a single task in progress in the singular")` in `task-text.test.ts`: "1 task in progress (1 building)".
- [x] `it("should show the status first and the project menu with the actions last")` in `Board.test.tsx`: no "Factory" brand in the top bar; status, project menu, "Settings", "New task" in that order. Remove the brand span and `.brand` CSS, move `ProjectMenu` after the `grow` spacer, and anchor `.menu-list` with `right: 0` instead of `left: 0` in `App.css`.
- [ ] Narrow-screen project menu (no unit test: layout jsdom cannot show; checked in Verification): in `App.css`'s existing `@media (max-width: 600px)` block add `.topbar { position: relative; }`, `.topbar .menu { position: static; }` and `.topbar .menu-list { right: 12px; max-width: calc(100vw - 24px); }`, so the list opens below the top bar aligned to its right edge. Desktop rules unchanged.

## Verification

- [x] Run `scripts/run-tests.sh --lint`, `cargo build` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [x] Manual (agent), top bar: build the web board, start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory and a project in a temporary git repository; seed tasks in backlog, planning and building ×2 (with `factory add`/`factory plan`, or by writing their task files under the temporary `FACTORY_HOME` in the server's format). With the Playwright MCP browser at 1100×720, assert the top bar's text has no "Factory", starts with "3 tasks in progress (1 planning, 2 building)", and ends with the project menu, "Settings", "New task"; take a screenshot.
- [ ] Run `scripts/run-tests.sh --lint`, `cargo build` and `scripts/run-tests.sh --rust --web-ui --web --e2e` again after the narrow-screen change; all pass.
- [ ] Manual (agent), project menu: in the same session (start it again as in the top bar check if it was stopped) open the project menu at 1100×720 and at 390×844; with `browser_evaluate` read the bounding boxes of the menu list (`[role=menu]`), its button and the top bar (`header.topbar`). Assert at 1100×720 the list's right edge equals the button's right edge (±1px); at 390×844 its right edge equals the top bar's right edge minus 12px (±1px), its top is below the top bar's bottom, and its left is ≥ 0; in both the box lies inside the viewport. Take screenshots. Then stop the server and delete the temporary `FACTORY_HOME` and repository.
