## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names (`console.rs`, `style.rs`, `relative_time.rs`, `waiting_label.rs`, `fzf_picker.rs`, `terminal_prompt.rs` with `ScriptedPrompt`, `task_ref.rs`, `outcome_line.rs`, `show.rs`, `transcript.rs`, `attach.rs`, `Transport::log_lines` in both transports (in-process: the no-server error), `Client::log_lines`, `Send` on `TaskEvents`, `list::run(.., ended)` and `list::rows`, `status::report`/`text`, `answer::ask`/`text`, `history::text`, `log::text`); add `terminal_size` to factory-cli's `[dependencies]` and move `chrono` there from dev-dependencies; add the clap shape (`[TASK]` optional on the pickable verbs, `status --full --cost --all`, `show`, `attach`, `history|log --absolute`, `list --all` meaning with ended, agent verbs hidden) and wire main.rs (`Console::of_terminal`, `task_ref::pick_or_resolve` for every task argument, `Picked::NoPicker` → clap missing-argument error, `Cancelled` → exit 130, text printing beside `--json`); remove `list::run_all` and its tests; add `test_support::console` (width 60, no colour, `FixedClock`) and `test_support::fake_fzf`. Bodies return trivial values (`list::rows` → the current `Display`, `ask` → `Ok(None)`, etc.). Done when `cargo build` passes and every existing test passes.

## Behaviour

- [x] Task numbers: `it_should_resolve_a_task_by_number`, `it_should_resolve_an_archived_task_by_number`, `it_should_pass_a_slug_as_given`, `it_should_fail_to_resolve_an_unknown_number`.
- [x] Picking the task: `it_should_pick_an_open_task_with_fzf`, `it_should_offer_only_open_tasks`, `it_should_cancel_if_the_pick_is_escaped`, `it_should_say_there_is_no_picker_off_a_terminal`, `it_should_fail_to_pick_if_no_task_is_open`.
- [x] List: `it_should_list_open_tasks_as_short_rows`, `it_should_leave_ended_tasks_out_unless_asked`, `it_should_label_who_each_task_waits_on`, `it_should_cut_a_long_title_to_the_width`; existing empty-list tests kept; supporting `relative_time.rs` tests `it_should_give_short_spans` and `style.rs` tests `it_should_cut_with_an_ellipsis`, `it_should_paint_each_tone`, `it_should_colour_only_a_terminal_without_no_color`, `it_should_fall_back_to_80_columns`.
- [x] Short status: `it_should_show_a_blocked_task_in_short`, `it_should_show_only_the_first_lines_of_the_description`, `it_should_show_the_last_five_activity_entries`, `it_should_list_only_human_next_steps_by_number`, `it_should_offer_attach_while_an_agent_runs`, `it_should_wrap_a_long_blocked_reason`; supporting `style.rs` `it_should_wrap_with_a_hanging_indent`.
- [x] Status details: `it_should_show_paths_and_every_next_step_with_full`, `it_should_show_cost_per_phase`; existing `status::run` tests kept.
- [x] Interactive answer: `it_should_answer_every_question_with_its_recommendation`, `it_should_answer_a_question_in_own_words`, `it_should_decide_findings_interactively`, `it_should_send_the_comment_typed_last`, `it_should_send_nothing_if_cancelled`; existing argument tests kept unchanged.
- [x] Terse output: `it_should_say_what_a_move_did_in_one_line`, `it_should_add_the_blocked_reason_on_a_second_line`, `it_should_say_the_task_resumes_after_an_answer`, `it_should_say_the_task_is_still_blocked_after_a_partial_answer`, `it_should_name_a_task_without_number_by_slug`; wire it for `add`, `edit`, `plan`, `build`, `feedback`, `approve`, `route`, `run <task>`, `close`, `cancel`.
- [x] Show: `it_should_show_the_request`, `it_should_show_a_plan_file`, `it_should_show_every_spec_under_its_path`, `it_should_show_the_questions_as_markdown`, `it_should_show_the_findings_report`, `it_should_show_the_pull_request_and_its_comments`, `it_should_list_only_the_documents_the_task_has`, `it_should_fail_to_show_a_document_the_task_does_not_have`, `it_should_fail_to_show_an_unknown_document`.
- [x] Attach: `it_should_follow_the_agent_until_its_session_ends`, `it_should_print_when_the_task_moves_while_attached`, `it_should_show_the_last_session_if_no_agent_runs`, `it_should_say_no_agent_has_worked_on_the_task`, `it_should_print_raw_lines_as_json`; supporting `transcript.rs` tests `it_should_read_the_first_line_of_assistant_text`, `it_should_summarise_each_known_tool`, `it_should_summarise_an_unknown_tool_by_its_input`, `it_should_print_only_failed_results`, `it_should_summarise_the_session_end`, `it_should_keep_a_line_that_is_not_json`, `it_should_skip_other_messages`.
- [x] Relative times in history and log: `it_should_show_history_with_relative_times`, `it_should_show_the_log_with_relative_times`; existing absolute history test kept; supporting `relative_time.rs` tests `it_should_say_minutes_and_hours_ago`, `it_should_say_yesterday`, `it_should_say_days_ago_within_a_week`, `it_should_give_the_date_after_a_week`.
- [x] Help: `it_should_hide_agent_verbs_from_the_top_level_help`, `it_should_keep_every_verb_summary_short` (short first paragraph per human verb's doc comment, long text after it).
- [x] Revised specs (F3, F27, F4 terse run), regression tests expected to pass at once: `it_should_count_a_blocked_span_from_the_last_change`, `it_should_print_the_whole_description_once_with_full`, `it_should_say_a_run_started_in_one_line`.

## Adapters

- [x] FzfPicker: `it_should_find_fzf_on_the_path`, `it_should_find_nothing_if_fzf_is_missing`, `it_should_return_the_key_of_the_line_picked`, `it_should_return_none_if_fzf_is_cancelled`.
- [x] HttpTransport log stream: `it_should_read_a_followed_log_until_its_end`, `it_should_fail_to_follow_a_task_with_no_log`.

## End to end

- [x] `exit_codes.rs` `it_should_fail_without_a_task_off_a_terminal_as_a_usage_error`.
- [x] `exit_codes.rs` `it_should_fail_to_list_archived_with_all_as_a_usage_error` still passes with the new `--all`.
- [x] `phone_flows.rs` `it_should_list_show_status_and_answer_a_task_by_number`.
- [x] `phone_flows.rs` `it_should_hide_agent_verbs_from_help`.
- [x] `outside_a_repository.rs` `it_should_fail_to_list_with_all_outside_a_repository`.
- [x] `exit_codes.rs` `it_should_list_a_named_projects_tasks_with_all`.
- [x] `exit_codes.rs` `it_should_fail_to_list_questions_without_a_task_off_a_terminal_as_a_usage_error`.

## Documentation

- [x] Update the README command table (numbers, optional `[TASK]` with fzf, `list` default and `--all`, `status` flags, `show`, `attach`, `history|log --absolute`, agent verbs listed apart), `docs/server.md` (`GET /tasks` is the desktop's; `list --all` now means with ended tasks), and check the skills under `skills/` still only use slugs, explicit `answer` arguments and `--json` (no change expected).

## Verification

- [x] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [x] Manual (agent), numbers and list/status/show: start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temp dir and a temp git repository initialised with a fake agent command (a script printing stream-json lines); add three tasks, run `factory list`, `factory status 1`, `factory status 1 --all`, `factory show 1 request`, `factory history 1` with stdout piped (width 80); assert the rows, sections, relative times and no escape sequences in the captured output.
- [x] Manual (agent), fzf on a terminal: with a fake `fzf` script first on `PATH`, run `script -qec "factory status" /dev/null` and `script -qec "factory answer 1" /dev/null` (a task blocked with a question) and assert the task is picked, the answer sent (`factory question list 1 --json`) and the terse line printed; run `factory --json status` under `script` and assert exit 2.
- [x] Manual (agent), attach: start the task's agent (`factory run 1`) with the fake agent printing tool calls slowly, run `factory attach 1`, assert the header, `Bash: …` lines, a `failed:` line, and the end line naming where the task is; run it again after the session and assert `no agent runs #1 now`. Stop the server and delete the temp `FACTORY_HOME`.
- [x] After the revised-spec tests: run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
