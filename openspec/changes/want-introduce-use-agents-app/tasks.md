## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end, with trivial bodies and no new behaviour or tests: `TaskTitle` (`domain/task/task_title.rs`, declared in `domain/task/mod.rs`), `Task.title` (`serde(default, skip_serializing_if)`, `None` in `Task::create`) and `Task::with_title`, `TaskError::Untitled` with code `title-failed`, the `AppAgent` port with `ClaudeAppAgent` and the `InMemoryAppAgent` fake (`infrastructure/repositories/claude_app_agent.rs`), `TaskTitler`/`TaskTitlerApi` (`domain/services/task_titler.rs`), `Command::Title` (in `Command::task()`) dispatched to `commands::title`, `Ports.app_agent` (`ClaudeAppAgent` from `[agent] command` in `MachineWiring`, `InMemoryAppAgent::failing("no title agent")` in `Ports::fake`) and `Services.titler`, `TaskView.title` (from `Task`), `Factory::title_untitled`/`title_soon`/`title` and the "titles" thread in `server::launch`, `title: string | null` on the desktop `Task` with `taskHeading` in `board/task-text.ts` and `title: null` in `fake-task.ts`/`fake-seed.ts`, `scriptTitle` in `e2e-tests/helpers/factory.js`. Add `title: None` (or `title: null`) to every existing literal of `Task`, `TaskView`, `Ports` and the desktop `Task` in tests and builders. Make the stand-in agent script of `crates/factory-cli/tests/agents_of_the_server.rs` start with `[ "$3" = "--output-format" ] && [ "$4" = "text" ] && exit 1`, so only phase sessions start it. Done when `cargo build` passes and `scripts/run-tests.sh --rust --web-ui --web` pass unchanged.

## Behaviour

- [x] `it_should_title_a_task` (`crates/factory-core/src/api/tests.rs`): `Title` asks the app agent with the title prompt and stores the title, leaving `updated_at` and history as they were.
- [x] `it_should_keep_the_first_non_empty_line_trimmed` (`domain/task/task_title.rs`): `TaskTitle::new` keeps the first non-empty line, trimmed.
- [ ] `it_should_strip_quotes_and_markdown_marks_from_the_ends` (`domain/task/task_title.rs`): quotes, backticks, `*` and `#` are stripped from the ends.
- [ ] `it_should_cut_the_title_to_ten_words` (`domain/task/task_title.rs`): only the first 10 words are kept.
- [ ] `it_should_fail_if_title_is_empty` (`domain/task/task_title.rs`): nothing left is `ValidationError("task title must not be empty")`.
- [ ] `it_should_skip_titling_if_the_task_has_a_title` (`api/tests.rs`): a titled task is answered as it is without asking the agent.
- [ ] `it_should_fail_to_title_if_the_agent_fails` (`api/tests.rs`): an agent error is `title-failed` and the task is unchanged.
- [ ] `it_should_fail_to_title_if_the_agent_answers_nothing` (`api/tests.rs`): a blank answer is `title-failed` and the task is unchanged.
- [ ] `it_should_fail_to_title_if_the_task_is_missing` (`api/tests.rs`): `not-found`, the agent not asked.
- [ ] `it_should_show_the_title_before_the_description` (`views/task_view.rs`): the task text has a `title:` line before `description:` only when titled.
- [ ] `it_should_title_an_added_task_soon_after` (`crates/factory-server/src/http/tests.rs`): after a `POST …/tasks` answered with no title, the server titles the task in the background and publishes `changed`.
- [ ] `it_should_keep_an_added_task_untitled_if_the_agent_fails` (`http/tests.rs`): a failing title agent leaves the add and the task as before, and says the failure on the error stream.
- [ ] `it_should_title_the_open_untitled_tasks_when_it_starts` (`http/tests.rs`): on start the server titles only the untitled tasks that are neither closed nor cancelled, one at a time.
- [ ] `it("should show the task's title in place of its description")` (`apps/desktop/src/board/TaskCard.test.tsx`): the card's button reads the title.
- [ ] `it("should head a task with its title")` (`board/task-text.test.ts`): `taskHeading` returns the title.
- [ ] `it("should head a task with its description if it has no title")` (`board/task-text.test.ts`): `taskHeading` falls back to the description.
- [ ] `it("should show the title of a waiting task")` (`board/WaitingStrip.test.tsx`): the strip card's button reads the title.
- [ ] `it("should head the task with its title and keep the description as tooltip")` (`task/TaskScreen.test.tsx`): header shows the title, tooltip and side the full description.
- [ ] `it("should name the task by its title in the subtitle")` (`dialogs/CancelDialog.test.tsx`): subtitle "<title> · in <Phase>".
- [ ] `it("should list a cancelled task by its title")` (`dialogs/CancelledDialog.test.tsx`): the list names the task by its title.

## Adapters

- [ ] `FileTaskRepository`: `it_should_read_a_task_record_without_a_title`: a record without `title` reads as untitled, and an untitled task is saved without a `title` key.
- [ ] `ClaudeAppAgent`: `it_should_ask_the_agent_with_no_tools_and_return_what_it_prints`: it runs `<command> --print <prompt> --output-format text --model sonnet --permission-mode dontAsk` in the temp dir and returns stdout.
- [ ] `ClaudeAppAgent`: `it_should_fail_if_the_agent_exits_with_an_error`: the error carries what it printed on stderr.
- [ ] `ClaudeAppAgent`: `it_should_fail_if_the_agent_runs_past_its_timeout`: killed after `with_timeout`, with an error saying so.
- [ ] `ClaudeAppAgent`: `it_should_fail_if_the_agent_cannot_be_started`: the error names the command.
- [ ] `ClaudeAppAgent`: `claude_contract_tests::it_should_answer_with_a_short_title`, `#[ignore]`d: the real `claude` answers a line `TaskTitle::new` accepts. Written and compiled only; it is not run here (it needs a logged-in `claude`).

## End to end

- [ ] Give `e2e-tests/fakes/agent.mjs` its title mode (before reading any task: started with `--output-format text`, it prints `$E2E_STATE/title` or exits 1 when the file is missing), then add `e2e-tests/tests/titles.spec.js` `the board shows a task by the title the agent made`: `factory.scriptTitle("Due dates and overdue filter")`, add a three-sentence task through the New task dialog, the Backlog card's button reads "Due dates and overdue filter" without a reload, and the task screen's side shows the full description. Passes with `scripts/run-tests.sh --e2e`, as do the existing specs.

## Documentation

- [ ] Say in `docs/server.md` (and the task record in `docs/how-it-works.md`, where `task.json` fields are described) that the server titles each task with the title agent (`[agent] command`, model `sonnet`) after an add and for open untitled tasks on start, that a failure only leaves the description, and that `title` is an optional field of the record and of task views.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent), CLI: with `FACTORY_HOME` in a temp dir, a temp git repository initialised for the factory whose `[agent] command` is a stand-in script that, when its 3rd and 4th arguments are `--output-format text`, prints "Due dates and overdue filter" (and appends its arguments to a file), start `factory serve --listen 127.0.0.1:<free port>`; run `factory add "<three-sentence description>"` and assert its output has no `title:` line; within a few seconds `factory status <slug>` shows `  title:        Due dates and overdue filter` before `description:`, and `factory status <slug> --json` has `"title"` and the `updated_at` the add showed; the arguments file shows `--model sonnet --permission-mode dontAsk` and no `--allowedTools`.
- [ ] Manual (agent), server start: make the stand-in script `exit 1` in title mode, `factory add` a second task and assert it stays untitled and the server's stderr says "no title for <project>/<slug>"; restore the script, restart the server and assert the second task gets its title with no command sent.
- [ ] Manual (agent), board: with the server of the CLI check, open its page in the Playwright browser, add a long task through the New task dialog and assert the Backlog card's button shows the title once it arrives (screenshot), that the task screen header shows the title with the description as its `title` attribute and the side shows the full description; then stop the server and delete the temp `FACTORY_HOME` and repository.
