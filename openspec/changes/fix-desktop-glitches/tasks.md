# Tasks

## 1. Walking skeleton

- [x] 1.1 Drop `start` from `addTask` in `apps/desktop/src/app/moves.ts`; `NewTaskDialog` calls `addTask` then `startPlanning` itself with today's behaviour; add the unused `added` state to `NewTaskDialog`; `App` takes an optional `notifier` prop (default `waitingNotifier`) and keeps a `boardRef`; add `test-support/fake-notifier.ts` and a `notifier` parameter to `renderApp`; update `moves.test.ts` calls and drop its two combined add-and-plan tests. Done when `scripts/run-tests.sh --lint --web` passes.

## 2. Behaviour (TDD)

- [x] 2.1 `it("should say the task was added and offer to start planning if planning is refused")` — the dialog switches to its added state when planning is refused after the add.
- [x] 2.2 `it("should only start planning the task added when asked again")` — "Start planning" in the added state only plans the task added and closes the dialog.
- [x] 2.3 `it("should stay added if starting its planning is refused again")` — a second refusal keeps the added state and shows it.
- [x] 2.4 `it("should close and keep the task in the backlog after planning was refused")` — "Close" leaves the task in the backlog.
- [x] 2.5 `it("should cancel a backlog task naming no branch")` — the cancel notice is "Cancelled." when the task had no branch.
- [x] 2.6 `it("should open the task of a notification clicked, closing any dialog")` — today's click behaviour, kept as a regression test.
- [x] 2.7 `it("should stay where it is if the notification's project is no longer on the board")` — a click about an unlisted project leaves the screen and says so.
- [x] 2.8 `it("should start planning the task added, not add it again, on Enter")` — in the added state the form submits through "Start planning" (audit finding).
- [x] 2.9 `it("should keep the dialog busy while planning the task added starts")` — "Start planning" is disabled while planning is asked (audit finding).

## 3. Infrastructure adapters (TDD)

None.

## 4. Verification

- [x] 4.1 `scripts/run-tests.sh --lint --rust --web --web-ui` passes.
- [x] 4.2 Manual (agent): build `factory` with the web UI, start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory and a project from `factory init` in a temporary git repository; add a backlog task with the CLI, open the served board in the Playwright MCP browser, cancel the task from its screen and assert the notice reads exactly "Cancelled."; stop the server and delete the temporary directories.
- [x] 4.3 Manual (human): in the Tauri window, click a notification about a task whose project was removed from the factory meanwhile: the window comes forward, the screen stays as it was and "<project> is no longer on the board." shows. (Planning refused right after an add cannot be provoked on the real factory on demand; it is covered by 2.1–2.4.)
