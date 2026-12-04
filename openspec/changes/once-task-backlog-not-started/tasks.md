## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end, with trivial bodies and no new behaviour or tests: `EDITED` and `Task::edit` (returns `Ok(self)`), `TaskEditor`/`TaskEditorApi` in `domain/services/task_editor.rs` (declared in `domain/services/mod.rs`; `edit` returns the found task), `MadeTitle` with `TaskTitlerApi::make` returning it and `give` taking it (keep today's behaviour: store unless titled), `Command::Edit` (in `Command::task()`) dispatched to `commands::edit`, `Services.editor` built in `wiring.rs`, `EditRequest` and the `"edit"` arm of `tasks::command`, the `Edit` case in `Factory::execute`'s doc only (no titling yet), CLI `Commands::Edit`, `cli/edit.rs`, its `main.rs` arm and the `HttpTransport` mapping to `POST …/edit`; on the desktop `Factory.edit`, its HTTP implementation, `fakeTask.edit` (returns the task unchanged) and the fake factory's `edit`, and the private `Description` component in `TaskAside.tsx` rendering the description as today. Done when `cargo build` passes and `scripts/run-tests.sh --rust --web-ui --web` pass unchanged.

## Behaviour

- [x] `it_should_edit_a_backlog_task` (`crates/factory-core/src/api/tests.rs`): `Edit` trims the description, clears the title, records `edited` and bumps `updated_at`.
- [x] `it_should_leave_the_task_as_it_was_if_the_description_is_the_same` (`api/tests.rs`): the same text once trimmed changes nothing.
- [x] `it_should_fail_to_edit_a_task_that_started_planning` (`api/tests.rs`): `illegal-move` "cannot edit a task in planning", task unchanged.
- [x] `it_should_fail_to_edit_if_description_is_blank` (`api/tests.rs`): `invalid-input` "task description must not be empty".
- [x] `it_should_fail_to_edit_a_missing_task` (`api/tests.rs`): `not-found`.
- [x] `it_should_edit_a_backlog_task` (`crates/factory-cli/src/cli/edit.rs`): the verb edits through the client.
- [x] `it_should_answer_every_command_as_the_api_does` (`crates/factory-cli/src/cli/http_transport.rs`): add `Command::Edit` on a backlog task, before it is planned, to `commands()` and `commands_on()`; HTTP answers as the API does.
- [ ] `it_should_title_an_edited_task_again` (`crates/factory-server/src/http/tests.rs`): `POST …/edit` answers untitled, then the server titles the task from its new description and publishes `changed`.
- [ ] `it_should_skip_giving_a_title_made_from_an_older_description` (`crates/factory-core/src/domain/services/task_titler.rs`): `give` drops a title whose `from` is no longer the task's description.
- [ ] `it("should edit the description of a backlog task")` (`apps/desktop/src/task/TaskAside.test.tsx`): "Edit description", "Save description" edits the task, says "Description saved." and shows the new description.
- [ ] `it("should say the description was edited")` (`apps/desktop/src/board/task-text.test.ts`): `historySentence` of `edited` is "You edited the description."
- [ ] `it("should not save a blank or unchanged description")` (`TaskAside.test.tsx`): "Save description" disabled when blank or unchanged.
- [ ] `it("should discard the changes")` (`TaskAside.test.tsx`): "Discard changes" restores the description and sends nothing.
- [ ] `it("should fail to edit if the factory refuses, and keep what was typed")` (`TaskAside.test.tsx`): the refusal in the banner, the typed text kept.
- [ ] `it("should not offer to edit a task past the backlog")` (`TaskAside.test.tsx`): no "Edit description" outside the backlog.
- [ ] `it("should edit a task")` (`apps/desktop/src/api/http-factory.test.ts`): `edit` posts `{description}` to `…/tasks/<slug>/edit`.

## End to end

- [ ] `e2e-tests/tests/titles.spec.js` `editing a backlog task gives it a new title`: add a task titled "Due dates", script the next title "Due dates and overdue filter", edit its description on the task screen, and see "You edited the description." and the new title on the Backlog card without a reload. Passes with `scripts/run-tests.sh --e2e`, as do the existing specs.

## Documentation

- [ ] Add `factory edit <task> "<description>"` to the verb table of `docs/implementation-notes.md` (backlog only; clears the title, which is made again) and to the Backlog row of `docs/phases.md`; say in `docs/server.md` that the title is also made again after an edit.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent), CLI: with `FACTORY_HOME` in a temp dir and a temp git repository initialised for the factory whose `[agent] command` is a stand-in script that, when its 3rd and 4th arguments are `--output-format text`, prints the contents of a file `title.txt` next to it, start `factory serve --listen 127.0.0.1:<free port>`; with `title.txt` "Due dates", `factory add "Add due dates"` and wait until `factory status <slug>` shows `title:        Due dates`; set `title.txt` to "Due dates and overdue filter", run `factory edit <slug> "Add due dates and an overdue filter"` and assert its output shows the new description and no `title:` line; within a few seconds `factory status <slug>` shows `title:        Due dates and overdue filter`; `factory history <slug>` ends with `edited`; `factory edit <slug> "  "` on a backlog task fails with `task description must not be empty`.
- [ ] Manual (agent), board: with the server of the CLI check, open its page in the Playwright browser, open a backlog task, click "Edit description", type a new description and "Save description"; assert the status line "Description saved.", the side's new description, the history line "You edited the description." (screenshot), and the request `POST …/edit` with `{"description": …}` in the network log; open a non-backlog task and assert there is no "Edit description"; then stop the server and delete the temp `FACTORY_HOME` and repository.
