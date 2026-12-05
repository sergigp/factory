# Tasks

## Walking skeleton

- [ ] Create every type and signature of design.md's `## Types & Signatures` in the files it names, with trivial bodies, and wire them: `task/task-tabs.ts` (`tabsOf` returns `["overview", "logs"]`, `tabLabel` the capitalised tab, `openingTab` and `tabAfterUpdate` return `"overview"`/`selected`); `task/activity.ts` (`activityOf`, `groupFailures`, `activityItems` return `[]`, `byDay` `[]`, the text functions `""`, `actorOf` `"factory"`, `isFailed` `false`, `withoutAbsolutePaths` the text unchanged); `dayHeading` and `timeOfDay` in `app/time.ts` returning `""`; `answerText` in `board/task-text.ts` returning `undefined`; `TaskTabs`, `ActivityList`, `QuestionsTab` rendering their props plainly. `TaskScreen` renders `TaskTabs` with the tabs of `tabsOf` (its "Task" tab gone: today's main content moves under Overview, `Sessions` still shown there for now) and passes `activity` and `onSeeActivity` to `TaskAside`; `ChecksPanel` takes `{ task, onDone }`. Keep the side's "History" section and `Comment` until their behaviour tasks. Done when `npm --prefix apps/desktop run typecheck` passes and `scripts/run-tests.sh --web` passes, adjusting only the existing tests that clicked the "Task" tab.

## Behaviour

- [ ] `it('should open on the overview with the questions of a task waiting on you')` (`apps/desktop/src/task/TaskScreen.test.tsx`): tabs shown by `tabsOf`, labelled by `tabLabel`, Overview selected with the questions panel.
- [ ] `it('should list only the tabs a task has')` (`task/task-tabs.test.ts`): Plan only with plan files, Questions only with questions, Activity only with entries.
- [ ] `it('should label the questions tab with its count')` (`task-tabs.test.ts`): "Questions · <n>".
- [ ] `it('should label the questions tab with the open count if some are open')` (`task-tabs.test.ts`): "Questions · <k> open".
- [ ] `it('should open on the overview if anything else waits on you')` (`task-tabs.test.ts`): `openingTab` for questions, findings, blocked, merge.
- [ ] `it('should open on the overview if nothing waits on you')` (`task-tabs.test.ts`).
- [ ] `it('should open on the plan of a task waiting for approval')` (`TaskScreen.test.tsx`): Plan selected with the plan viewer at full width, verdict in the side.
- [ ] `it('should open on the plan if the plan waits for approval')` (`task-tabs.test.ts`).
- [ ] `it('should show only the tabs a task has')` (`TaskScreen.test.tsx`): a backlog task shows Overview, Activity, Logs.
- [ ] `it('should show where a task stands while an agent works on it')` (rewritten, `TaskScreen.test.tsx`): heading, update line and latest 5 activity items; no plan and no questions in the Overview; remove `Sessions` from the Overview.
- [ ] `it('should merge history and sessions newest first')` (`task/activity.test.ts`).
- [ ] `it('should pair a session with the agent events of its run')` (`activity.test.ts`).
- [ ] `it('should keep an agent event that has no session')` (`activity.test.ts`).
- [ ] `it('should keep the reason the task stopped as its own entry')` (`activity.test.ts`).
- [ ] `it('should say how a session ended')` (`activity.test.ts`): `sessionEnding` for running, each report, exit status, killed, timed out, "the agent ended", no end recorded.
- [ ] `it('should mark a session failed if it is over and reported nothing')` (`activity.test.ts`).
- [ ] `it('should say who acted')` (`activity.test.ts`).
- [ ] `it('should write the full and short text of each item')` (`activity.test.ts`).
- [ ] `it('should drop absolute paths from notes')` (`activity.test.ts`).
- [ ] `it('should show where a task stands once closed')` (`TaskScreen.test.tsx`): Overview heading "Closed", latest activity starts with "You closed the task.".
- [ ] `it('should show the findings of a task verified')` (kept, `TaskScreen.test.tsx`): findings table still in the Overview.
- [ ] `it('should list every question with its answer')` (`TaskScreen.test.tsx`): Questions tab rows with `answerText` or "Not answered yet"; remove the answered questions from the Overview.
- [ ] `it('should list the activity of a task by day')` (`TaskScreen.test.tsx`): Activity tab with day headings and times, a session as one entry.
- [ ] `it('should split the items by day')` (`activity.test.ts`): `byDay`.
- [ ] `it('should head a day as today, yesterday or its date')` (`apps/desktop/src/app/time.test.ts`): `dayHeading`, and `timeOfDay`.
- [ ] `it('should head a day of an earlier year with its year')` (`time.test.ts`).
- [ ] `it('should show failed attempts in a row as one group')` (`TaskScreen.test.tsx`): add the yarrtube failed-three-times and queued sample tasks to `api/fake-seed.ts`; one collapsed danger group, no absolute path in the panel.
- [ ] `it('should group consecutive failures of the same phase and ending')` (`activity.test.ts`).
- [ ] `it('should not group failures with a different ending')` (`activity.test.ts`).
- [ ] `it('should not group failures of a different phase')` (`activity.test.ts`).
- [ ] `it('should not group failures with another entry between them')` (`activity.test.ts`).
- [ ] `it('should not group a single failure')` (`activity.test.ts`).
- [ ] `it('should expand a group of failed attempts')` (`TaskScreen.test.tsx`).
- [ ] `it('should open a session log in the logs tab')` (`TaskScreen.test.tsx`): "Open log" selects Logs and opens the "Agent session" dialog.
- [ ] `it('should open all the activity from the side')` (`TaskScreen.test.tsx`): the side's Activity section and "See all activity".
- [ ] `it('should show the latest activity beside the task')` (`apps/desktop/src/task/TaskAside.test.tsx`): 3 newest in short form; remove the "History" section and update the tests and helpers that waited for it (`render-app.tsx`, `TaskScreen`, `CancelDialog`, `App.notifications`) to wait for "Activity".
- [ ] `it('should keep the selected tab while the task updates')` (`TaskScreen.test.tsx`).
- [ ] `it('should keep the selected tab if the need does not change')` (`task-tabs.test.ts`).
- [ ] `it('should keep the selected tab if the task stops waiting on you')` (`task-tabs.test.ts`).
- [ ] `it('should select the plan when the plan is written')` (`TaskScreen.test.tsx`).
- [ ] `it('should select the opening tab if the task starts waiting on you')` (`task-tabs.test.ts`).
- [ ] `it('should select the overview when the task starts waiting on you')` (`TaskScreen.test.tsx`).
- [ ] `it('should fall back to the overview if the selected tab is gone')` (`task-tabs.test.ts`).
- [ ] `it('should move between tabs with the arrow keys')` (`TaskScreen.test.tsx`): ARIA roles, roving tabindex, arrows wrapping, Home/End, panel named by its tab; delete `it('should switch between the task and its logs')`.
- [ ] `it('should answer a blocked task from the overview')` (`TaskScreen.test.tsx`): the answer form moves into `ChecksPanel`; remove `Sessions` and its tests from `ChecksPanel`.
- [ ] `it('should not offer the answer to a blocked task beside it')` (`TaskAside.test.tsx`): remove `Comment` from the side.

## End to end

- [ ] `e2e-tests/tests/happy-path.spec.js` — `test('a task goes from the board to a published pull request and is closed')`: replace the side's history checks with the side's "Activity" ("Moved to Published."), "See all activity" (Activity tab lists "You approved the plan.", "Task added to the backlog.", a "Planning agent ·" entry under "Today"), the "Questions · 1" tab with the answer "In a table of their own", and "Open log" showing the "Agent session" dialog over Logs.
- [ ] `e2e-tests/tests/titles.spec.js` — `test('the board shows a task by the title the agent made')`: wait for the side's "Activity" heading instead of "History".

## Documentation

- [ ] Update `docs/desktop-app.md`: S5 (the task screen's tabs Overview, Plan, Questions, Activity, Logs, and which opens), S7 (the Questions tab), S12 (day headings and times in the Activity tab) and the `src/task/` row of the layout table (activity, tabs, the side's Activity section).

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass. Confirm `git diff main -- apps/desktop/src/board/` touches only `task-text.ts` (`answerText`) and its test.
- [ ] Manual (agent), fake factory: run `npm --prefix apps/desktop run dev:fake`, open it with the Playwright MCP browser and, for each of these sample tasks, open it from the board and assert, with a screenshot each: waiting with open questions (Overview selected, "Questions · 3 open"); plan waiting for approval (Plan selected, verdict in the side); agent running (Overview "Agent is building", latest activity); queued for an agent (Overview, "Waiting for an agent" in the side); failed several times in a row (Activity tab: one danger group "3 failed attempts in Building · …", then expanded to three entries; no `/` path segment like `/home/` in the panel's text); closed (Overview "Closed", "You closed the task." first). Also assert keyboard: focus the selected tab, press ArrowRight, and the next tab is `aria-selected="true"` and focused. Stop the dev server.
- [ ] Manual (agent), served board: with `FACTORY_HOME` in a temporary directory, start `factory serve --listen 127.0.0.1:<free port>` over a project, `factory add` a task, open the served board with the Playwright MCP browser, open the task: tabs Overview, Activity, Logs; the side's "Activity" lists "Task added to the backlog." and no "History" heading. Stop the server and delete the temporary home.
