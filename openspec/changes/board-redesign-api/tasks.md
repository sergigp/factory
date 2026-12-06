## Walking skeleton

- [ ] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end: `ReviewState`, `CheckResult`, `CiCheck`, `PullRequestStatus` (declared in `domain/pull_request/mod.rs`, serde derives on `PullRequestState`), `PullRequestReview.check_runs` (empty from `find_review`, `vec![]` in `some_review` and every hand-built review), `Task.pull_request_status` (`None` in `Task::create`) and `with_pull_request_status`; `BranchChanges` (declared in `domain/worktree/mod.rs`), `WorktreeRepository::find_changes` returning `Ok(None)` in the git and in-memory repositories, `InMemoryWorktreeRepository::with_changes`; `BranchChangesFinder` and `ActivityFinder` (declared in `domain/services/mod.rs`, built in `wiring.rs`, `find` returning `None` / an empty `Activity`); `ActivityPage` (accepting anything, limit 50), `Activity`, `ActivityEntry` (declared in `domain/task_log/mod.rs`); `TimelineFinderApi::find_without_usage` delegating to `find`; `Query::Activity` answered by `queries::activity`, `Reply::Activity` in `views!`; `ActivityView`, `PullRequestStatusView`, `BranchChangesView` (declared in `views/mod.rs`); `TaskView.{pull_request_status, changes, current_log}` as `None` (plus every hand-built `TaskView` in tests and `test_support.rs`); `RequestQuery.{before, limit, tail}`; `projects::activity` routed at `/projects/{project}/activity`; `log_stream::lines(…, tail)` and `follow(…, tail, …)` ignoring `tail`; in the app the new types in `api/factory.ts`, `Factory.activity` answering `[]` in the HTTP and fake factories, `followLog`'s `tail` ignored, `live-tail.ts` returning `[]`, `useLiveTail` returning `[]`, `LiveTail` rendering nothing and placed in `TaskCard` under the status line, `fake-task.ts`'s `activityOf` returning `[]`; the `tools-and-hold` behaviour in `e2e-tests/fakes/agent.mjs`. Done when `cargo build` and `scripts/run-tests.sh --rust --web-ui --web` pass with no new behaviour and no new tests.

## Behaviour

- [ ] `it_should_list_the_activity_of_every_task_newest_first` (`factory-core/src/api/tests.rs`): `ActivityFinder` reads every task's timeline without usage and `Activity::of` merges them newest first with slug and title.
- [ ] `it_should_list_the_activity_older_than_before` (`api/tests.rs`): `Activity::of` drops entries at or after `page.before()`.
- [ ] `it_should_list_at_most_limit_activity_entries` (`api/tests.rs`): `Activity::of` keeps `page.limit()` entries.
- [ ] `it_should_list_sessions_in_the_activity_without_usage` (`api/tests.rs`): `find_without_usage` reads no log tail.
- [ ] `it_should_fail_activity_if_limit_is_out_of_range` (`api/tests.rs`): `ActivityPage::new` refuses 0 with "limit must be between 1 and 200, not 0".
- [ ] `it_should_take_a_page_with_a_limit_from_1_to_200` (`domain/task_log/activity_page.rs`): 1 and 200 accepted, absent gives 50.
- [ ] `it_should_reject_a_limit_outside_1_to_200` (`activity_page.rs`): 0 and 201 refused with their messages.
- [ ] `it_should_fail_activity_if_before_is_not_a_time` (`api/tests.rs`): `ActivityPage::new` refuses `yesterday` with "before must be an RFC 3339 time, not 'yesterday'".
- [ ] `it_should_reject_a_before_that_is_not_rfc_3339` (`activity_page.rs`): a date without time and free text refused; `2026-01-01T00:00:00Z` accepted.
- [ ] `it_should_show_what_a_task_s_branch_changes` (`api/tests.rs`): `BranchChangesFinder` asks `find_changes` for a task with a worktree; the status carries `changes`.
- [ ] `it_should_show_no_changes_for_a_task_without_a_worktree` (`api/tests.rs`): `BranchChangesFinder` answers `None` without asking git.
- [ ] `it_should_show_the_pull_request_status_of_a_watched_task` (`api/tests.rs`): `TaskView` maps `pull_request_status` with kebab-case `state`, `review` and `result`.
- [ ] `it_should_record_the_pull_request_status_a_watch_reads` (`domain/services/pull_request_watcher.rs`): `watch` stamps `PullRequestStatus::of(&review)` before acting, no history, no `updated_at` (update the expected tasks of the existing watcher tests with the status their review gives).
- [ ] `it_should_record_changes_requested_if_a_reviewer_s_latest_decision_requests_them` (`pull_request_watcher.rs`): `ReviewState::of` takes each reviewer's latest decision.
- [ ] `it_should_record_the_pull_request_status_of_a_watch_that_changes_nothing_else` (`pull_request_watcher.rs`): a status-only change is saved.
- [ ] `it_should_record_the_merged_status_of_a_task_merged_outside` (`pull_request_watcher.rs`): the closed task keeps `state: Merged`.
- [ ] `it_should_answer_the_activity_of_a_project` (`factory-server/src/http/tests.rs`): `GET /projects/{p}/activity?limit=1` answers the activity view.
- [ ] `it_should_fail_activity_if_limit_is_not_a_number` (`http/tests.rs`): `limit=many` → 400 "invalid query: …".
- [ ] `it_should_follow_the_last_lines_of_a_session_at_work` (`http/tests.rs`): `follow` passes its first read through `last(lines, tail)`.
- [ ] `it_should_follow_the_last_lines_of_a_log_that_is_over` (`http/tests.rs`): an `Ended` source sends its last `tail` lines.
- [ ] `it_should_follow_only_new_lines_with_a_tail_of_zero` (`http/tests.rs`): `tail=0` skips everything written before.
- [ ] `it_should_carry_the_log_of_the_session_at_work_in_task_views` (`http/tests.rs`): `with_problem` sets `current_log` from the run's log, in status, list and `/tasks`.
- [ ] `it_should_carry_no_current_log_if_no_session_is_at_work` (`http/tests.rs`): idle task → `current_log: null`.
- [ ] `it_should_say_a_watch_that_only_changes_the_pull_request_status` (`factory-server/src/scheduler/tests.rs`): `Scheduler::watch` publishes `changed` when only `pull_request_status` differs.
- [ ] `it("should read the activity of a project")` (`apps/desktop/src/api/http-factory.test.ts`): `activity` reads `GET …/activity` and returns its `entries`.
- [ ] `it("should ask for the activity before a time and up to a limit")` (`http-factory.test.ts`): `before` and `limit` go in the query.
- [ ] `it("should follow only the last lines of a log if told a tail")` (`http-factory.test.ts`): `followLog` adds `tail` to the stream URL when given, nothing otherwise.
- [ ] `it("should follow only the last lines of a fake log if told a tail")` (`apps/desktop/src/api/fake-factory.test.ts`): the fake's `followLog` sends only the last `tail` lines first.
- [ ] `it("should give a running fake task its current log")` (`fake-factory.test.ts`): the fake's task view has `current_log` while its agent runs, null after.
- [ ] `it("should list the fake activity of a project newest first")` (`fake-factory.test.ts`): `activityOf` over every fake task, merged newest first, honouring `before` and `limit`.
- [ ] `it("should show the last tool calls and messages of a running agent")` (`apps/desktop/src/board/TaskCard.test.tsx`): `useLiveTail` follows with tail 50, `LiveTail` lists `liveTailLines` and a cursor.
- [ ] `it("should give the last five entries one line each")` (`apps/desktop/src/board/live-tail.test.ts`).
- [ ] `it("should give a message's first line only")` (`live-tail.test.ts`).
- [ ] `it("should give a tool call as its name and what it works on")` (`live-tail.test.ts`).
- [ ] `it("should show no live tail while no agent runs")` (`TaskCard.test.tsx`).
- [ ] `it("should stop following the log once the agent stops")` (`TaskCard.test.tsx`): unmounting `LiveTail` stops the stream.
- [ ] `it("should follow the new log when the current log changes")` (`TaskCard.test.tsx`): keyed by `current_log`.
- [ ] `it("should show no live tail if the log cannot be followed")` (`TaskCard.test.tsx`): `listener.fail` clears the lines, no notice.

## Adapters

GitHub:
- [ ] `it_should_read_each_check_with_its_result` (`github_pull_request_repository.rs`): `find_review` fills `check_runs` from `statusCheckRollup`, in order.
- [ ] `it_should_read_the_review_of_a_pull_request` (existing, same file): its expected review carries `check_runs`.

Git:
- [ ] `it_should_count_the_files_and_lines_a_branch_changes` (`git_worktree_repository.rs`): `find_changes` sums `git diff --numstat <base>...HEAD`, uncommitted edits left out.
- [ ] `it_should_count_a_binary_file_without_lines` (same file).
- [ ] `it_should_find_no_changes_if_the_worktree_is_missing` (same file).

Task files:
- [ ] `it_should_read_a_task_stored_without_a_pull_request_status` (`file_task_repository.rs`).

## End to end

- [ ] `a running agent's card shows its live tail` (`e2e-tests/tests/live-tail.spec.js`): planning scripted `tools-and-hold`; the Planning card shows the Read and Bash lines; after `release('planning')` the tail is gone.

## Documentation

- [ ] `docs/server.md`: the activity route, `tail` on `logs?follow=true`, and `pull_request_status`, `changes`, `current_log` in the task view; `docs/desktop-app.md`: the live tail on running cards.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] With `FACTORY_HOME` in a temporary directory and a temporary git repository set up with `factory init`, start `factory serve --listen 127.0.0.1:<free port>`; add two tasks, plan one, commit two files on its branch in its worktree; `curl` `GET /api/v1/projects/<p>/activity?limit=3` and assert three entries newest first with `task` and `title`; `curl` the planned task's status and assert `changes` `{"files": 2, …}`, `current_log` null and `pull_request_status` null; `curl` `…/activity?limit=0` and assert 400 `invalid-input`; stop the server and delete both temporary directories.
- [ ] On the fake board (`npm run dev:fake` in `apps/desktop`), driven with the Playwright MCP browser: start an agent on a task, assert its card shows the live tail lines ("Read openspec/changes/<slug>/tasks.md", "Bash cargo test") with the cursor, and that the tail goes once the agent ends; screenshot the card.
