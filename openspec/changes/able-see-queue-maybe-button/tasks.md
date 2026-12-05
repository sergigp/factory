## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end, with trivial bodies and no new behaviour: `scheduler/queue_order.rs` (`QueueOrder`, declared in `scheduler/mod.rs`), `Pauses.queue_order` with its serde attributes and `with_queue_order`, `TaskKey` serde derives, `Scheduler::move_in_queue` (answers `self.status()`), `keep_places`/`forget_place` (do nothing), `MoveRequest`, the `move_in_queue` handler and its route `POST /scheduler/queue/move`; `Factory.moveInQueue` in `factory.ts`, `http-factory.ts` (the request) and `fake-factory.ts` (resolves); `DialogRequest` `{ name: "queue" }`; an empty `QueueDialog` rendered by `App.tsx` for it; `queueLabel` and `queuedTaskHeading` in `task-text.ts` (return `"Queue"` and the slug); `dragDropEnabled: false` in `src-tauri/tauri.conf.json`. Done when `cargo build` passes and every existing test passes.

## Behaviour

- [x] `it_should_move_a_task_to_a_place_in_the_queue`: `move_in_queue` keeps the moved order in `queue_order` and `queue()` arranges by it.
- [x] `it_should_start_the_task_moved_first`: passes start tasks in the moved order.
- [x] `it_should_put_a_task_moved_past_the_end_last`: a position past the end puts the task last.
- [x] `it_should_move_a_paused_task`: paused tasks move like the others.
- [x] `it_should_put_tasks_that_join_later_after_the_moved_ones`: tasks without a place follow the placed ones, by the usual rule.
- [x] `it_should_announce_a_move_in_the_queue`: a move publishes `changed` for the task.
- [x] `it_should_keep_the_queue_order_after_a_restart`: the order is saved and restored with `scheduler.json`.
- [x] `it_should_forget_the_place_of_a_task_once_it_starts`: `admit` forgets the place of the task it takes.
- [x] `it_should_forget_the_place_of_a_task_run_by_name`: `reserve` forgets the place too.
- [x] `it_should_forget_the_place_of_a_task_that_no_longer_waits_on_an_agent`: `queue()` keeps only the places of queued tasks and saves the change.
- [x] `it_should_forget_the_place_of_a_started_task_even_if_it_cannot_be_saved`: a forgotten place that cannot be saved holds in memory, said on stderr.
- [x] `it_should_fail_to_move_a_task_that_is_not_in_the_queue`: `not-found` "task '<task>' of '<project>' is not in the queue", nothing changed.
- [x] `it_should_fail_to_move_a_task_if_the_order_cannot_be_saved`: a move that cannot be saved fails and does not take effect.
- [x] `it_should_move_a_task_in_the_queue` (http): the route answers the reordered status.
- [x] `it_should_fail_to_move_a_task_that_is_not_in_the_queue` (http): 404 `not-found`.
- [x] `it_should_fail_to_move_to_a_negative_position` (http): 400 `invalid-input`.
- [x] `it("should show the status first, then the queue, the project menu and the actions")`: the Queue button sits between the status and the project menu.
- [x] `it("should show how many tasks wait in the queue on the queue button")`: the button reads "Queue · <n>".
- [x] `it("should name the queue button with how many tasks wait, or alone when unknown")`: `queueLabel` logic test.
- [x] `it("should open the queue from the top bar")`: the button asks for the queue dialog.
- [x] `it("should list the tasks at work and the queue in order, each with its project")`: the dialog's "At work" and "Waiting" lists, with titles from the board.
- [x] `it("should say which queued tasks are paused or could not start")`: "Paused" and "Not started: <problem>".
- [x] `it("should say no task waits if the queue is empty")`: "No task waits for an agent."
- [x] `it("should fail to show the queue if the scheduler cannot be read")`: "Could not read the queue: <message>".
- [ ] `it("should move a task where it is dropped")`: draggable rows, drop asks to move to the target's position.
- [ ] `it("should move a task up")`: "Move <task> up".
- [ ] `it("should move a task down")`: "Move <task> down".
- [ ] `it("should not move the first task up nor the last down")`: those buttons are disabled.
- [ ] `it("should show the refusal and keep the order if a move is refused")`: a refusal goes to the refusal banner.
- [ ] `it("should open the queue dialog from the board's top bar")`: the real app shows the dialog titled "Queue".

## Adapters

- [x] `it_should_find_the_queue_order_that_was_saved` (`file_pause_repository.rs`): exact JSON with `queue_order`.
- [x] `it_should_find_no_queue_order_in_a_file_of_an_earlier_version` (`file_pause_repository.rs`).
- [ ] `it("should move a task in the queue")` (`http-factory.test.ts`): the request sent.
- [ ] `it("should move a task in the queue")` (`fake-factory.test.ts`): the fake applies the order to the queue it answers.
- [ ] `it("should fail to move a task that is not in the queue")` (`fake-factory.test.ts`).

## End to end

- [ ] `test('the user drags a task to the front of the queue and the scheduler takes it first')` in `e2e-tests/tests/queue.spec.js`.

## Documentation

- [ ] `docs/server.md`: add `POST /scheduler/queue/move {project, task, position}` to the route table and the manual queue order to the scheduler bullets; `docs/how-it-works.md`: `scheduler.json` also keeps the queue order, and the board's Queue dialog reorders the queue.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] With `FACTORY_HOME` in a temporary directory, start `factory serve --listen 127.0.0.1:<free port>`, set up a project, `factory scheduler pause`, add and plan three tasks; open the served board with the Playwright MCP browser: the top bar reads "Queue · 3", the dialog lists the three tasks in order; drag the third onto the first and assert the request `POST /api/v1/scheduler/queue/move` with `{project, task, position: 0}`, the dialog's new order, `factory scheduler status` printing the same order and `scheduler.json` holding `queue_order`; take a screenshot; then stop the server and delete the temporary `FACTORY_HOME`.
