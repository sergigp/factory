# Tasks

## Walking skeleton

- [x] Add `phaseEnteredAt` to `apps/desktop/src/board/task-text.ts` (returns `undefined`) and `timeInPhase` to `apps/desktop/src/app/time.ts` (returns `"just now"`); add `PhaseSection` to `apps/desktop/src/task/TaskAside.tsx`, rendered first in the side as `<section aria-label="Phase">` with the phase label only; remove `PhaseBar` and its use from `TaskScreen.tsx` and its `.phasebar*` styles from `App.css`, adding `.phase-label`. Update the two TaskScreen tests that read the phase bar ("…where it stands and its phases", "…cancelled task off the phases") only enough to compile and pass, without new assertions. Done when `scripts/run-tests.sh --web` and `cargo build` pass.

## Behaviour

- [x] `it("should show the task and where it stands")` in `TaskScreen.test.tsx`, replacing "…and its phases": no "Phases" list on the task screen.
- [x] `it("should show the task's phase and how long it has been in it")` in `TaskAside.test.tsx`: "Ready to build" and "In this phase: 25m" for add-due-dates.
- [x] `it("should find when the task entered its phase")` in `task-text.test.ts`: latest entry into the phase from another phase, same-phase entries ignored.
- [x] `it("should say the time in a phase in days, hours and minutes, leaving out zero parts")` in `time.test.ts`.
- [x] `it("should count the time in the phase from when the task went back to it")` in `TaskAside.test.tsx`: "Planning" and "In this phase: just now" after feedback.
- [x] `it("should find the latest entry if the task came back to its phase")` in `task-text.test.ts`.
- [x] `it("should say just now for less than a minute in a phase")` in `time.test.ts`.
- [x] `it("should show the phase of a cancelled task")` in `TaskAside.test.tsx`, replacing TaskScreen's "should show a cancelled task off the phases": "Cancelled", "In this phase: 4d", no "Phases" list.
- [x] `it("should take the creation for a task in the backlog")` in `task-text.test.ts`.
- [x] `it("should show the phase without the time if the history does not say when it entered it")` in `TaskAside.test.tsx`: subtitle-language-picker shows "Publishing" and no "In this phase" line.
- [x] `it("should find nothing if no entry moved the task into its phase")` in `task-text.test.ts`.

## End to end

- [x] In `e2e-tests/tests/happy-path.spec.js`, on the published task's page, assert the "Phase" region shows "Published" and a line matching `In this phase: (just now|\d+m)`.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] Start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory, `factory init` a scratch git repository, `factory add "Try the phase label"`; open the task's page in the Playwright MCP browser and assert: no "Phases" list, the "Phase" region first in the side reading "Backlog" and "In this phase: just now", its label with the neutral tone class; then `factory cancel` it and assert the region reads "Cancelled". Take a screenshot of each. Stop the server and delete the temporary `FACTORY_HOME`.
