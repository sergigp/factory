# Tasks

## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, with trivial bodies, and wire them: `task/task-tabs.ts` (`tabsOf` returns `["overview", "logs"]`, `tabName`/`tabLabel` the capitalised tab, `openingTab` and `tabAfterUpdate` return `"overview"`/`selected`); `task/activity.ts` (`activityOf`, `groupFailures`, `activityItems` return `[]`, `byDay` `[]`, the text functions `""`, `actorOf` `"factory"`, `isFailed` `false`, `withoutAbsolutePaths` the text unchanged); `dayHeading` and `timeOfDay` in `app/time.ts` returning `""`; `answerText` in `board/task-text.ts` returning `undefined`; `PlanViewer`'s optional `chosen`/`onChoose`; `TaskTabs`, `ActivityList`, `QuestionsTab` rendering their props plainly. `TaskScreen` renders `TaskTabs` with the tabs of `tabsOf` (its "Task" tab gone: today's main content, "Change" section included, moves under Overview for now) and passes `activity` and `onSeeActivity` to `TaskAside`; `ChecksPanel` and `PlanGapPanel` take `{ task, onDone }` (their `sessions` prop dropped; `TaskScreen` renders `Sessions` under them until their behaviour tasks). Keep the side's "History", `Comment` and plan-gap box until their behaviour tasks. Done when `npm --prefix apps/desktop run typecheck` passes and `scripts/run-tests.sh --web` passes, adjusting only the existing tests that clicked the "Task" tab.

## Behaviour

- [ ] `it('should open on the overview with the questions of a task waiting on you')` (`apps/desktop/src/task/TaskScreen.test.tsx`): tabs shown by `tabsOf`, labelled by `tabLabel`, Overview selected with the questions panel.
- [ ] `it('should list only the tabs a task has')` (`task/task-tabs.test.ts`): Plan only with plan files, Questions only with questions, Activity only with items.
- [ ] `it('should label the questions tab with its count')` (`task-tabs.test.ts`): "Questions · <n>".
- [ ] `it('should label the questions tab with the open count if some are open')` (`task-tabs.test.ts`): "Questions · <k> open".
- [ ] `it('should open on the overview if anything else waits on you')` (`task-tabs.test.ts`): `openingTab` for questions, findings, plan-gap, blocked, not-ready, agent-idle.
- [ ] `it('should open on the overview if nothing waits on you')` (`task-tabs.test.ts`).
- [ ] `it('should open on the plan of a task waiting for approval')` (`TaskScreen.test.tsx`): Plan selected with the plan viewer at full width, verdict in the side.
- [ ] `it('should open on the plan if the plan waits for approval')` (`task-tabs.test.ts`).
- [ ] `it('should show only the tabs a task has')` (`TaskScreen.test.tsx`): a backlog task shows Overview, Activity, Logs.
- [ ] `it('should show the plan of a task at work in its tab')` (`TaskScreen.test.tsx`): the plan viewer only in the Plan tab; remove the "Change" section and the tests "should show the change below the questions|findings|checks" and "should say a backlog task has no plan files yet".
- [ ] `it('should keep the plan file chosen when the task's need changes')` (rewritten, `TaskScreen.test.tsx`): `planFile` held by `TaskScreen` through `PlanViewer`'s `chosen`/`onChoose`.
- [ ] `it('should show where a task stands while an agent works on it')` (rewritten, `TaskScreen.test.tsx`): the status paragraph and latest 5 activity items; no plan and no questions in the Overview; remove `Sessions` and the answered questions from the Overview. Keep `it('should not head the overview with the status line')` passing.
- [ ] `it('should merge history and sessions newest first')` (`task/activity.test.ts`).
- [ ] `it('should pair a session with the agent events of its run')` (`activity.test.ts`): move the agent-start pairing of `history-lines.ts` here.
- [ ] `it('should pair sessions of the same second in order')` (`activity.test.ts`).
- [ ] `it('should keep an agent event that has no session')` (`activity.test.ts`).
- [ ] `it('should keep the reason the task stopped as its own entry')` (`activity.test.ts`).
- [ ] `it('should say how a session ended')` (`activity.test.ts`): `sessionEnding` for running, each report, usage limit, exit status, killed, timed out, "the agent ended", no end recorded.
- [ ] `it('should mark a session failed if it is over and reported nothing')` (`activity.test.ts`).
- [ ] `it('should say who acted')` (`activity.test.ts`).
- [ ] `it('should write the full and short text of each item')` (`activity.test.ts`).
- [ ] `it('should drop absolute paths from notes')` (`activity.test.ts`).
- [ ] `it('should take the log a note names out of its sentence')` (`activity.test.ts`).
- [ ] `it('should cut a note longer than 140 characters')` (`activity.test.ts`).
- [ ] `it('should keep a note of 140 characters whole')` (`activity.test.ts`).
- [ ] `it('should show where a task stands once closed')` (`TaskScreen.test.tsx`): Overview sentence starts with "Closed", latest activity starts with "You closed the task.".
- [ ] `it('should show the findings of a task verified')` (kept, `TaskScreen.test.tsx`): findings table still in the Overview.
- [ ] `it('should list every question with its answer')` (`TaskScreen.test.tsx`): Questions tab rows with `answerText` or "Not answered yet".
- [ ] `it('should list the activity of a task by day')` (`TaskScreen.test.tsx`): Activity tab with day headings, times and who-acted labels, a session as one entry.
- [ ] `it('should split the items by day')` (`activity.test.ts`): `byDay`.
- [ ] `it('should head a day as today, yesterday or its date')` (`apps/desktop/src/app/time.test.ts`): `dayHeading`, and `timeOfDay`.
- [ ] `it('should head a day of an earlier year with its year')` (`time.test.ts`).
- [ ] `it('should show failed attempts in a row as one group')` (`TaskScreen.test.tsx`): add the todo-cli `import-from-csv` sample task to `api/fake-seed.ts`; one collapsed danger group, no absolute path in the panel.
- [ ] `it('should group consecutive failures of the same phase and ending')` (`activity.test.ts`).
- [ ] `it('should not group failures with a different ending')` (`activity.test.ts`).
- [ ] `it('should not group failures of a different phase')` (`activity.test.ts`).
- [ ] `it('should not group failures with another entry between them')` (`activity.test.ts`).
- [ ] `it('should not group a single failure')` (`activity.test.ts`).
- [ ] `it('should expand a group of failed attempts')` (`TaskScreen.test.tsx`).
- [ ] `it('should say the reason of a plan gap once in the activity')` (`TaskScreen.test.tsx`).
- [ ] `it('should cut a long note in the activity behind more')` (`TaskScreen.test.tsx`).
- [ ] `it('should open a session log in the logs tab')` (`TaskScreen.test.tsx`): "Open log" selects Logs and opens the "Agent session" dialog.
- [ ] `it('should open the log a note names')` (`TaskScreen.test.tsx`).
- [ ] `it('should open all the activity from the side')` (`TaskScreen.test.tsx`): the side's Activity section and "See all activity".
- [ ] `it("should show the task's details and its latest activity")` (rewritten, `apps/desktop/src/task/TaskAside.test.tsx`): 3 newest in short form; remove the "History" section, `HistoryList.tsx`, `history-lines.ts` and `history-lines.test.ts`, the TaskAside tests "should show the reason of a plan gap once in the history", "should cut a long note in the history behind more" and "should open the log of the session an agent started from the history"; update the tests and helpers that waited for "History" (`test-support/render-app.tsx`, `TaskScreen.test.tsx`, `dialogs/CancelDialog.test.tsx`, `App.notifications.test.tsx`) to wait for "Activity"; rename "should show the usage of each phase above the history, with a total" to "…above the activity…" and make `it('should edit the description of a backlog task')` read the side's Activity.
- [ ] `it('should date an activity entry from another day')` (rewritten, `TaskAside.test.tsx`).
- [ ] `it('should keep the selected tab while the task updates')` (`TaskScreen.test.tsx`).
- [ ] `it('should keep the selected tab if the need does not change')` (`task-tabs.test.ts`).
- [ ] `it('should keep the selected tab if the task stops waiting on you')` (`task-tabs.test.ts`).
- [ ] `it('should select the plan when the plan is written')` (`TaskScreen.test.tsx`).
- [ ] `it('should select the opening tab if the task starts waiting on you')` (`task-tabs.test.ts`).
- [ ] `it('should select the overview when the task starts waiting on you')` (`TaskScreen.test.tsx`).
- [ ] `it('should fall back to the overview if the selected tab is gone')` (`task-tabs.test.ts`).
- [ ] `it('should move between tabs with the arrow keys')` (`TaskScreen.test.tsx`): ARIA roles, roving tabindex, arrows wrapping, Home/End, panel named by `tabName`; delete `it('should switch between the task and its logs')`.
- [ ] `it('should answer a blocked task from the overview')` (`TaskScreen.test.tsx`): the answer form (with images) moves into `ChecksPanel`; remove `Sessions` and its four tests from `ChecksPanel`, and `sessionRow`/`SessionRow` and their tests from `board/task-text.ts`; move the TaskAside tests "should answer a blocked task with the images picked", "should keep the comment and the images if an image is refused" and "should fail to answer a blocked task if the factory refuses" to `TaskScreen.test.tsx` unchanged, and delete "should answer a blocked task with a comment and resume its phase".
- [ ] `it('should show a plan gap as the question to decide')` (kept, `TaskScreen.test.tsx`): "Your decision" moves under `PlanGapPanel`, which loses `Sessions`; move the TaskAside tests "should send the decision on a plan gap to the planner" and "should fail to send a decision on a plan gap if none is written" to `TaskScreen.test.tsx` unchanged.
- [ ] `it('should not offer the answer to a blocked task or the decision on a plan gap beside it')` (`TaskAside.test.tsx`): remove `Comment` and the plan-gap box from the side.

## End to end

- [ ] `e2e-tests/tests/happy-path.spec.js` — `test('a task goes from the board to a published pull request and is closed')`: read the plan in the "Plan" tabpanel; replace the side's history checks with the side's "Activity" ("Moved to Published."), "See all activity" (Activity tab lists "You approved the plan.", "Task added to the backlog.", a "Planning agent ·" entry under "Today"), the "Questions · 1" tab with the answer "In a table of their own", and "Open log" showing the "Agent session" dialog over Logs.
- [ ] `e2e-tests/tests/findings.spec.js` — both tests: the Plan tab instead of the "Change" region; the Activity tab instead of the side's History (reason once, "Verification agent ·" entry's "Open log" opens the `-verification` log); the plan read in the "Plan" tabpanel.
- [ ] `e2e-tests/tests/build-progress.spec.js`: the Plan tab's file tabs instead of the "Change" region's.
- [ ] `e2e-tests/tests/titles.spec.js` — `test('the board shows a task by the title the agent made')`: wait for the side's "Activity" heading instead of "History".
- [ ] `e2e-tests/tests/attachments.spec.js`, `live-updates.spec.js`, `refusals.spec.js`, `plan-viewer.spec.js`: scope each `page.getByRole('tabpanel')` that reads the plan to `page.getByRole('tabpanel', { name: 'Plan' })`.

## Documentation

- [ ] Update `docs/desktop-app.md`: S5 (the task screen's tabs Overview, Plan, Questions, Activity, Logs, and which opens; the side's Activity section instead of the history), S7 (the Questions tab), S12 (day headings and times in the Activity tab, no agent sessions list) and the `src/task/` row of the layout table (tabs, activity, the side's Activity section).

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass. Confirm `git diff main --stat -- apps/desktop/src/board/` lists only `task-text.ts` and `task-text.test.ts` (`answerText` added, `sessionRow` removed).
- [ ] Manual (agent), fake factory: run `npm --prefix apps/desktop run dev:fake`, open it with the Playwright MCP browser and, for each of these sample tasks, open it from the board and assert, with a screenshot each: waiting with open questions, `config-file-support` (Overview selected, "Questions · 3 open"); plan waiting for approval, `add-due-dates` (Plan selected, verdict in the side); agent running, `export-list-as-json` (Overview paragraph "Agent is building · …", latest activity, side box "Agent is building"); queued for an agent, `undo-last-command` (Overview, "Waiting for an agent" in the side); failed several times in a row, `import-from-csv` (Activity tab: one danger group "3 failed attempts in Building · …", then expanded to three entries; no `/home/` in the panel's text); closed (Overview sentence starting "Closed", "You closed the task." first). Also assert keyboard: focus the selected tab, press ArrowRight, and the next tab is `aria-selected="true"` and focused. Stop the dev server.
- [ ] Manual (agent), served board: with `FACTORY_HOME` in a temporary directory, start `factory serve --listen 127.0.0.1:<free port>` over a project, `factory add` a task, open the served board with the Playwright MCP browser, open the task: tabs Overview, Activity, Logs; the side's "Activity" lists "Task added to the backlog." and no "History" heading. Stop the server and delete the temporary home.
