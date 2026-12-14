## Walking skeleton

- [x] Create every type and signature of `## Types & Signatures` in the files it names: `GreenGate` (with `covers` and `skipped_detail` returning trivial values), `GreenGateRepository` + `FileGreenGateRepository` (find returns `None`, save writes nothing yet) with an in-memory fake, `HeavySlotRepository` + `HeavySlots` + `HeavySlotGuard` (acquire returns a guard at once, `is_queued` false) with a free-slots fake, `FactoryConfig::declared_checks_for` / `command_checks_for` replacing `checks_for` (same checks as today, split), `TaskStatus.green_gate` / `queued_for_slot`, `Wiring::heavy_slots` (1 in every wiring) and `MachineWiring::with_heavy_slots`, `ServerConfig.heavy_slots` (default 1). Wire the new ports into `GateChecker`, `PhaseInstructions`, `TaskStatusFinder` and `Services`; add `green_gate` (null) and `queued_for_slot` (false) to the task view; register `factory heavy <task> -- <program> [args…]` in the CLI, its file `cli/heavy.rs` only failing `not-found` or running nothing. Done when `cargo build` and every existing test pass.

## Behaviour

- [x] Gate skips the commands on a green commit: `it_should_skip_the_commands_on_the_commit_of_the_last_green_gate`, `it_should_run_the_commands_on_a_new_commit`, `it_should_run_the_commands_if_the_worktree_has_uncommitted_files`, `it_should_still_check_findings_on_the_green_commit`, `it_should_still_run_declared_checks_on_the_green_commit`, `it_should_run_the_commands_if_the_task_has_no_green_gate`; supported by `it_should_cover_a_clean_worktree_at_its_commit`, `it_should_not_cover_another_commit_or_uncommitted_files`.
- [x] Green gate recorded: `it_should_record_the_commit_of_a_passing_gate`, `it_should_keep_the_last_green_gate_if_the_gate_fails`, `it_should_record_no_green_gate_for_a_gate_without_commands`, `it_should_pass_a_verification_round_that_commits_nothing_without_running_the_commands`.
- [x] Gates wait for a heavy-work slot: `it_should_wait_for_a_slot_before_running_the_commands`, `it_should_not_wait_for_a_slot_if_the_commands_are_skipped`.
- [x] Status shows the green gate and the wait: `it_should_show_the_last_green_gate_in_the_status`, `it_should_say_a_task_waits_for_a_heavy_work_slot`.
- [x] `factory heavy`: `it_should_run_the_command_holding_a_slot`, `it_should_exit_with_the_status_of_the_command`, `it_should_wait_for_a_slot_held_by_another_task`, `it_should_fail_to_run_if_the_task_is_missing`; `serve` and the in-process CLI build their `MachineWiring` with `heavy_slots` from `server.toml`.
- [x] Verification brief: `it_should_name_the_green_gate_in_the_verification_brief`, `it_should_leave_the_brief_alone_without_a_green_gate`, `it_should_name_no_green_gate_outside_verification`, `it_should_tell_the_verification_agent_to_run_heavy_commands_through_factory_heavy` (edit `prompts/verify.md`: what the green gate line means, and run mutation testing and other long CPU-heavy commands through `factory heavy <task> -- <command>`).
- [x] `heavy_slots` in `server.toml`: `it_should_have_one_heavy_slot_by_default`, `it_should_have_as_many_heavy_slots_as_the_file_says`, `it_should_fail_to_read_zero_heavy_slots`.

## Adapters

- [x] `FileGreenGateRepository`: `it_should_save_and_find_a_green_gate`, `it_should_find_none_without_a_file`.
- [x] `HeavySlots`: `it_should_give_a_free_slot_at_once`, `it_should_wait_while_every_slot_is_held`, `it_should_give_as_many_slots_as_configured`, `it_should_free_a_slot_when_the_guard_drops`.

## Documentation

- [x] Document `factory heavy` in the CLI help and the README's command list, and `heavy_slots` wherever the README describes `server.toml`.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] Skipped gate, against the real binary with a temporary `FACTORY_HOME` and a scratch git repository whose `[commands] test` is `sleep 2 && true`: run `factory gate <task>` twice on a building task at the same commit; the second returns in well under 2 seconds and its JSON shows `build`/`test`/`lint` passing with a detail naming the commit and `building`; commit a change and the third runs `test` again.
- [ ] Slot wait, same setup: start `factory heavy <task-a> -- sleep 5` in the background, then `factory heavy <task-b> -- true`; while the first runs, `factory status <task-b> --json` shows `"queued_for_slot": true` and stderr of the second has the waiting line; after it ends, task B's run completes and `queued_for_slot` is false.
- [ ] Verification brief, same setup: after a green building gate, move the task to verification and run `factory instructions <task>`; the line after `Worktree:` names the full commit and `building`.
