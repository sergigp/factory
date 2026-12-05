# Tasks

## Walking skeleton

- [x] Create every type and signature of design.md `## Types & Signatures` in the files it names, wired end to end: `Phase` gains `Review` (alias `published`), `Revise`, `Merging` and every existing match handles them; new domain types (`Complexity`, `RiskReport`, `ReportedRisk`, `Route*`, `ReviseReason`, `ReviewWait`, `review_comment` aggregate, `PullRequestReview`, `Mergeability`, `ChecksState`, `Approval`, `MergeMethod`, `ReviewVerdict`, `AutoMerge`, `ReviewConfig`, `MergingConfig`); new `Task`/`Finding`/`FactoryConfig` fields with serde defaults; port methods on `PullRequestRepository` and `WorktreeRepository` (real adapters return `Ok` with no effect or `None`) and new `CommentRepository` with `FileCommentRepository`; fakes (`FakePullRequestRepository::with_review/failing_merge/failing_reply` and recorders, fake worktree `rebase`/`push`, `FakeCommentRepository`); services `PullRequestWatcher`, `RouteDecider`, `CommentRecorder`, `CommentFinder`, `RouteSetter`, `TaskApprover` constructed in `wiring.rs` and returning the task or an empty list unchanged; `Command::Watch/Comment/Route/Approve`, `Report` risk, `Query::Comments`, `Reply::Comment/Comments`, views; HTTP routes `GET/POST …/comments[/{id}]`, verbs `route`/`approve`, DTOs; CLI verbs `comment`, `comments`, `route`, `approve` and `report` flags, `HttpTransport` arms; `Scheduler::watch_pull_requests` called by the server loop (doing nothing); `skills/factory-revise/SKILL.md` with a one-line body; desktop types, `Factory` methods in `http-factory.ts` and `fake-factory.ts`, `route-text.ts`, `comment-text.ts`, `RouteSection.tsx`, `CommentsPanel.tsx` rendering nothing; test data builders (`test_support.rs`, `fake-task.ts`) with a default for each new field. Done when `cargo build --workspace` succeeds and `scripts/run-tests.sh --lint --rust --web-ui --web` passes with no new test.

## Behaviour

- [x] `it_should_store_the_risk_reported_with_done_once_the_gate_passes` (api/tests.rs): `factory report done --complexity …` in publishing moves the task to review with its `ReportedRisk`; drives `RiskReport::from_flags`, `Task::report` with risk and `advance` storing it.
- [x] `it_should_fail_to_report_a_risk_outside_publishing_and_revise`: `risk-not-reportable` and `Phase::reports_risk`.
- [x] `it_should_fail_to_report_a_complexity_without_its_reason`.
- [x] `it_should_parse_every_complexity` and `it_should_fail_if_complexity_is_unknown` (complexity.rs).
- [x] `it_should_fail_to_report_risk_flags_without_a_complexity`.
- [x] `it_should_move_a_task_back_to_review_when_revise_is_done`: revise + done → review in the transition table, risk appended.
- [x] `it_should_allow_only_the_transitions_in_the_table` and `it_should_cap_rounds_only_where_an_agent_works` (phase.rs, changed for review/revise/merging).
- [x] `it_should_pass_the_revise_gate_once_work_is_pushed_and_comments_answered`: revise gate contents in `GateChecker`, `checks_for` Revise.
- [x] `it_should_fail_work_pushed_if_the_head_is_not_on_the_pull_request`: `work pushed` check, `PullRequest.head`.
- [x] `it_should_fail_comments_answered_while_a_comment_of_the_round_waits`: `comments answered` check.
- [x] `it_should_record_a_comment_outcome_and_post_its_reply`: `CommentRecorder::record`, reply stored as a factory comment, history.
- [x] `it_should_accept_ids_of_each_kind` and `it_should_fail_if_the_id_is_malformed` (comment_id.rs).
- [x] `it_should_create_a_linked_backlog_task_for_a_follow_up`: follow-up task with `follow_up_of`, derived free slug.
- [x] `it_should_create_the_follow_up_once_if_its_outcome_is_recorded_again`.
- [x] `it_should_record_a_finding_outcome_naming_its_finding`.
- [x] `it_should_fail_to_record_a_question_outcome_without_its_question`.
- [x] `it_should_fail_to_record_an_outcome_for_an_unknown_comment`: `comment-not-found`.
- [x] `it_should_fail_to_record_a_comment_outcome_outside_revise`: `illegal-move`.
- [x] `it_should_record_nothing_if_the_reply_cannot_be_posted`.
- [ ] `it_should_list_the_comments_of_a_task_without_the_factory_s_replies`: `CommentFinder`, `CommentListView`.
- [ ] `it_should_force_the_route_to_human`: `RouteSetter`, `Route::forced_human`, label.
- [ ] `it_should_set_the_route_back_to_auto_if_no_rule_applies`: `RouteDecider::set_auto`.
- [ ] `it_should_fail_to_set_the_route_to_auto_if_a_hard_rule_applies`: `human-route-required`.
- [ ] `it_should_refuse_auto_while_a_rule_applies` (route.rs).
- [ ] `it_should_match_human_paths_across_folders_only_with_double_star` (review_config.rs, `glob` dependency).
- [ ] `it_should_fail_to_set_the_route_to_auto_above_the_project_limit`: `AutoMerge::allows`.
- [ ] `it_should_post_an_approve_comment`: `TaskApprover`.
- [ ] `it_should_fail_to_approve_a_task_outside_review`.
- [ ] `it_should_record_a_finding_in_revise`: findings allowed in revise, `asked_human`.
- [ ] `it_should_fail_to_decide_plan_on_a_finding_in_revise`: `plan-not-allowed`.
- [ ] `it_should_ask_a_question_in_revise`.
- [ ] `it_should_give_the_revise_round_s_reasons_and_comments_in_the_instructions`: `PhaseInstructions` for revise; write the full `skills/factory-revise/SKILL.md` (outcome table, `factory comment … --reply`, report with complexity; never merge, approve or dismiss).
- [ ] `it_should_show_the_route_and_next_steps_of_a_task_in_review`: `TaskView` review fields, `waits_on` `pull-request`/`human`, next steps.
- [ ] `it_should_close_a_task_in_review_whose_pull_request_is_merged`: `Task::close` from review/merging, `TaskCloser::clean_up`.
- [ ] `it_should_leave_a_task_unchanged_while_ci_runs` (pull_request_watcher.rs): watch skeleton, `ReviewVerdict::of` waiting on checks.
- [ ] `it_should_send_a_task_to_revise_for_a_comment_waiting_for_an_outcome`: unseen comments stored, `send_to_revise`.
- [ ] `it_should_send_a_task_to_revise_for_changes_requested`.
- [ ] `it_should_send_a_task_to_revise_for_conflicts`.
- [ ] `it_should_send_a_task_to_revise_for_red_ci`.
- [ ] `it_should_send_a_task_to_revise_once_for_several_reasons`: history `revise: rebase, ci, comments`, round stamping.
- [ ] `it_should_order_revise_reasons_rebase_ci_comments` (review_verdict.rs).
- [ ] `it_should_rebase_and_push_a_task_that_is_only_behind`: `Behind` verdict, `Task::rebased`.
- [ ] `it_should_send_a_task_to_revise_if_its_rebase_stops`.
- [ ] `it_should_not_wait_on_a_comment_with_an_outcome_or_a_factory_reply`.
- [ ] `it_should_wait_on_a_new_comment_in_an_answered_thread`.
- [ ] `it_should_decide_the_route_when_it_first_sees_the_task`: `RouteDecider::decide`, `with_route`, label.
- [ ] `it_should_decide_auto_if_no_rule_applies` (route.rs).
- [ ] `it_should_decide_human_for_touched_human_paths_and_failing_human_checks`.
- [ ] `it_should_decide_human_for_each_hard_rule` and `it_should_decide_human_above_the_limit_or_with_never` (route.rs).
- [ ] `it_should_keep_a_human_route_human_when_a_rule_stops_applying`.
- [ ] `it_should_keep_a_human_route_and_add_its_new_reasons` and `it_should_start_afresh_after_a_person_set_auto` (route.rs).
- [ ] `it_should_decide_human_for_a_task_stored_as_published_without_complexity`.
- [ ] `it_should_merge_a_ready_task_on_an_auto_route`: `start_merging`, `merge` pinned to head, `clean_up`, `merged`.
- [ ] `it_should_merge_with_the_repository_s_method_if_none_is_set`.
- [ ] `it_should_wait_for_approval_on_a_human_route`: `await_review`, `waits_on` human.
- [ ] `it_should_merge_a_human_route_approved_on_github_after_the_last_push`.
- [ ] `it_should_merge_a_human_route_approved_with_an_approve_comment`.
- [ ] `it_should_read_an_approve_command_from_the_first_line` (review_comment.rs).
- [ ] `it_should_count_an_approve_comment_only_after_the_head_and_the_review_entry` (review_verdict.rs).
- [ ] `it_should_ignore_an_approval_before_the_last_push`.
- [ ] `it_should_ignore_an_approval_from_a_bot`.
- [ ] `it_should_block_a_task_in_review_if_the_merge_fails`: `fail_merge`, one merge call.
- [ ] `it_should_postpone_the_merge_if_the_task_is_not_ready_any_more`.
- [ ] `it_should_close_a_task_merged_outside_the_factory`.
- [ ] `it_should_close_a_task_whose_pull_request_was_closed_even_if_blocked`.
- [ ] `it_should_block_a_merged_task_whose_worktree_has_uncommitted_files`.
- [ ] `it_should_block_a_task_in_review_at_the_round_cap`: `max_rounds`.
- [ ] `it_should_start_a_round_again_once_a_capped_task_is_answered`.
- [ ] `it_should_fail_a_watch_and_change_nothing_if_gh_fails`.
- [ ] `it_should_run_every_phase_until_the_pull_request_is_open` (task_runner.rs, changed to end in review after one watch).
- [ ] `it_should_watch_a_task_in_review_and_run_its_revise_agent`: `drive` loop with `waits_on_pull_request`.
- [ ] `it_should_watch_a_task_in_review_when_its_watch_is_due` (scheduler/tests.rs).
- [ ] `it_should_not_watch_a_task_watched_less_than_poll_secs_ago`.
- [ ] `it_should_start_a_revise_agent_after_a_watch_sends_a_task_to_revise`.
- [ ] `it_should_record_a_failed_watch_as_the_task_s_problem`.
- [ ] `it_should_watch_pull_requests_while_paused`.
- [ ] `it_should_send_the_risk_of_a_pull_request` (cli/report.rs).
- [ ] `it_should_record_the_outcome_of_a_comment` (cli/comment.rs).
- [ ] `it_should_print_each_comment_with_its_outcome` (cli/comments.rs).
- [ ] `it_should_print_the_task_with_its_route` and `it_should_fail_if_the_route_is_unknown` (cli/route.rs).
- [ ] `it_should_approve_a_task_in_review` (cli/approve.rs).
- [ ] `it_should_watch_a_task_in_review_at_once` (cli/run.rs).
- [ ] `it_should_follow_a_task_through_review_until_it_is_closed` (cli/run.rs).
- [ ] `it_should_show_the_review_and_merging_config` (cli/config.rs, `ConfigView` fields).
- [ ] `it_should_answer_every_command_as_the_api_does` (http_transport.rs, extended with comment, comments, route, approve, report risk).
- [ ] `should show the review, revise and merging columns` (Board.test.tsx): `PHASES`.
- [ ] `should derive the needs of review, revise and merging tasks` (task-text.test.ts).
- [ ] `should show the route and offer only the pull request on a review card` (TaskCard.test.tsx).
- [ ] `should ask to review a pull request that waits for approval` (WaitingStrip.test.tsx).
- [ ] `should say the status of review needs` (task-text.test.ts): `reviewStatus`.
- [ ] `should list who moves a task in each phase` (EmptyProject.test.tsx, changed).
- [ ] `should show the route with its reasons and complexity` (TaskAside.test.tsx): `RouteSection`.
- [ ] `should name the route and the move that changes it` (route-text.test.ts).
- [ ] `should force a person on an auto route` (TaskAside.test.tsx).
- [ ] `should show a refused auto route as a notice` (TaskAside.test.tsx).
- [ ] `should approve a pull request waiting for approval` (TaskAside.test.tsx).
- [ ] `should check a task in review now` (TaskAside.test.tsx).
- [ ] `should close a task blocked in merging if merged` (TaskAside.test.tsx).
- [ ] `should list the comments of the pull request with their outcomes` (TaskScreen.test.tsx): `CommentsPanel`.
- [ ] `should say each comment outcome` (comment-text.test.ts).
- [ ] `should open the follow-up task of a comment` (TaskScreen.test.tsx).
- [ ] `should say the review history events` (task-text.test.ts): `historySentence` for revise, rebased, route, ready to merge, merged, merge failed, merged outside, pull request closed, comment outcomes.

## Adapters

- [ ] `it_should_find_the_head_of_the_pull_request` (github_pull_request_repository.rs, script `gh`).
- [ ] `it_should_read_the_review_of_a_pull_request` (recorded JSON fixtures of `pr view`, compare, reviews, pulls/comments, issues/comments).
- [ ] `it_should_read_checks_as_failed_pending_or_passed`.
- [ ] `it_should_read_bots_from_their_github_type_login_and_the_configured_list`.
- [ ] `it_should_merge_pinned_to_the_head_commit`.
- [ ] `it_should_find_the_first_merge_method_the_repository_allows`.
- [ ] `it_should_create_the_route_label_and_swap_it`.
- [ ] `it_should_reply_in_an_inline_thread_and_return_its_id`.
- [ ] `it_should_reply_to_a_conversation_comment_quoting_it`.
- [ ] `it_should_post_a_comment`.
- [ ] `it_should_fail_to_merge_if_gh_refuses`.
- [ ] `it_should_rebase_a_branch_onto_its_fetched_base_and_push_it` (git_worktree_repository.rs, local bare `origin`).
- [ ] `it_should_abort_a_rebase_that_conflicts`.
- [ ] `it_should_refuse_to_rebase_a_worktree_with_uncommitted_files`.
- [ ] `it_should_store_comments_and_read_them_back_oldest_first` (file_comment_repository.rs).
- [ ] `it_should_read_no_comments_for_a_task_without_the_file`.
- [ ] `it_should_read_a_task_stored_as_published_as_in_review` (file_task_repository.rs).
- [ ] `it_should_read_a_finding_stored_before_asked_human_as_not_asked` (file_finding_repository.rs).
- [ ] `it_should_read_the_review_and_merging_tables` (toml_config_repository.rs).
- [ ] `it_should_refuse_an_unknown_auto_merge`.
- [ ] `it_should_hint_revise_review_and_merging_in_a_fresh_config`: `[revise]`, `[review]`, `[merging]` init hints.

## End to end

- [ ] Teach the e2e fakes the review calls (`e2e-tests/fakes/bin/gh`: `pr view` with head/mergeable/checks/files/labels, compare, reviews, comments, `pr merge`, `label`, replies; `fakes/agent.mjs`: a revise round that records comment outcomes and reports with complexity; `helpers/factory.js`: seed a review comment or approval); then `happy-path.spec.js` (changed) passes: the task goes from Publishing through Review to Closed, merged by the factory on route auto.
- [ ] `review.spec.js` `a review comment sends the pull request to revise and it merges after`.
- [ ] `review.spec.js` `a pull request that needs a person merges once approved from the task screen`.

## Documentation

- [ ] Update `README.md` (phases, `comment`/`comments`/`route`/`approve`, report flags), `docs/phases.md` (review, revise, merging, route rules, round cap), `docs/playbooks.md` (revise playbook and checks, `[review]`/`[merging]` keys, divergences from sergigp/factory-playbooks#3: `--reply` replaces steps 7–8, `rebase` only for conflicts), `docs/how-it-works.md` (scheduler watch) and every doc or help text naming `published` or `factory close` as the normal end; verify with `grep -rn "published" README.md docs/` showing only the legacy alias note.

## Verification

- [ ] Run `cargo build --workspace` and `scripts/run-tests.sh --lint --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent), report risk and route: with `FACTORY_HOME` in a temp dir, a throwaway git repo with a bare `origin`, `PATH` holding the e2e fake `gh`, start `factory serve --listen 127.0.0.1:<free port>`; drive a task to publishing, run `factory report <t> done --complexity low --complexity-reason "one file"`, then `factory status <t>`: assert phase `review`, `route: auto`, fake `gh` log shows `label` `route:auto`; `factory route <t> human --reason "touches billing"` prints `route: human (forced by a person: touches billing)`; `factory route <t> auto` with a `human_paths` match fails with `human-route-required`. Stop the server, delete the temp dir.
- [ ] Manual (agent), revise loop: same setup; seed an inline comment `r12` in the fake `gh`; wait one watch (`poll_secs = 1`): `factory status` shows `revise`, `factory comments <t>` lists `r12` round 1; `factory comment <t> r12 done --note renamed --reply "Renamed."` then fake `gh` log shows the reply call; `factory comment <t> r12 follow-up --note "split later"` creates a backlog task with `follow_up_of`. Stop and clean up.
- [ ] Manual (agent), board: same setup with a human-route task waiting for approval; open the served board with the Playwright MCP browser: Review column holds the card with "Needs a person" and "Open pull request"; the task screen shows the route reasons and "Approve"; click it and assert the `POST …/approve` request and the fake `gh` log's `/approve` comment; after the next watch the card is gone from Review and the task is Closed; take a screenshot of each step. Stop and clean up.
