# Design

## Review

- Decided (Q1): a moved place lasts only while the task stays queued; it is forgotten when a run takes the task or it stops waiting on an agent, not kept until the task closes.
- Decided (Q2): the dialog shows every project's queue and moves across projects (the scheduler's real order), not only the current project's tasks.
- Decided (Q3): native HTML5 drag and drop plus "Move up/down" buttons, Tauri `dragDropEnabled: false`; no `@dnd-kit` dependency.
- A move pins the whole queue as listed then (`queue_order`), not only the moved task: otherwise "position 2" could not be kept; tasks joining later go after the pinned ones, by the usual rule.
- The order lives in `Pauses` and `scheduler.json` (same atomic save as the pauses), not a new file and repository.
- New/changed types: `QueueOrder` (new), `Pauses.queue_order`, `TaskKey` (+serde), `Scheduler::move_in_queue`, `MoveRequest`; desktop `Factory.moveInQueue`, `QueueDialog`, `DialogRequest` `{name: "queue"}`.
- API: new `POST /api/v1/scheduler/queue/move {project, task, position}`. Stored file: optional `queue_order` in `scheduler.json`; older files read as no order. CLI: none.
- Out of scope: a CLI verb to reorder; opening a task from the Queue dialog; optimistic reordering (the dialog shows what the factory answers).
- Assumed: refusal of a task not queued is `not-found` "task '<task>' of '<project>' is not in the queue"; a GET of the status may save `scheduler.json` when it prunes places; forgetting a place that cannot be saved holds in memory and is said on stderr.
- Risks: two clients moving at once, last write wins; a forgotten place is saved under the state lock (as pauses are), a slow disk delays a pass.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types of the queue order
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Scheduler {
    +move_in_queue(key, position) Result~SchedulerView, ApiError~
  }
  class Pauses {
    +queue_order: QueueOrder
    +with_queue_order(queue_order) Pauses
  }
  class QueueOrder {
    +moved(queue, key, position) QueueOrder
    +arrange(waiting) Vec
    +kept(queued) QueueOrder
    +without(key) QueueOrder
  }
  class TaskKey {
    +project: String
    +task: String
  }
  class PauseRepository {
    <<trait>>
    +find() Pauses
    +save(pauses)
  }
  class MoveRequest {
    +project: String
    +task: String
    +position: usize
  }
  Scheduler --> Pauses
  Scheduler --> PauseRepository
  Pauses --> QueueOrder
  QueueOrder --> TaskKey
  MoveRequest ..> Scheduler
  class Scheduler:::changed
  class Pauses:::changed
  class QueueOrder:::new
  class TaskKey:::changed
  class MoveRequest:::new
```

```mermaid
---
title: Move a task in the queue
---
sequenceDiagram
  box rgb(212,245,212) New
    participant D as QueueDialog
    participant H as http move_in_queue
  end
  box rgb(255,241,194) Changed
    participant F as HttpFactory
    participant S as Scheduler
  end
  box Unchanged
    participant R as FilePauseRepository
    participant E as EventBus
  end
  D->>F: moveInQueue(project, task, position)
  F->>H: POST /scheduler/queue/move {project, task, position}
  H->>S: move_in_queue(TaskKey, position)
  S->>S: queue()
  alt task not in the queue
    S-->>H: Err(not-found)
    H-->>F: 404
    F-->>D: Refusal → refusal banner
  else queued
    S->>S: QueueOrder::moved(keys, key, position)
    S->>R: save(pauses with queue_order)
    alt cannot save
      S-->>H: Err(internal)
    else saved
      S->>E: publish(changed, project, task)
      S-->>H: Ok(SchedulerView)
      E-->>D: onChange → useScheduler reads the new order
    end
  end
```

## Types & Signatures

```rust
// crates/factory-server/src/scheduler/queue_order.rs
/// The tasks placed by a move, in queue order. Serialised as an array of `{project, task}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QueueOrder(Vec<TaskKey>);

impl QueueOrder {
    /// The tasks of `queue` in order, `key` taken out and put back at `position`, or last.
    pub fn moved(queue: &[TaskKey], key: &TaskKey, position: usize) -> Self;
    /// `waiting` (already in the usual order) with the placed tasks first, in this order;
    /// the others keep their order.
    pub fn arrange(&self, waiting: Vec<(TaskKey, String)>) -> Vec<(TaskKey, String)>;
    /// Only the places of the tasks in `queued`.
    pub fn kept(self, queued: &[TaskKey]) -> Self;
    /// Without the place of `key`.
    pub fn without(self, key: &TaskKey) -> Self;
    pub fn is_empty(&self) -> bool;
}
```

```rust
// crates/factory-server/src/scheduler/pauses.rs
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pauses {
    #[serde(rename = "paused", default)]
    pub all: bool,
    #[serde(rename = "paused_projects", default)]
    pub projects: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_limit_resets_at: Option<DateTime<Utc>>,
    /// The tasks placed by a move. Absent in files of earlier versions, and when none is.
    #[serde(default, skip_serializing_if = "QueueOrder::is_empty")]
    pub queue_order: QueueOrder,
}

impl Pauses {
    pub fn with_queue_order(self, queue_order: QueueOrder) -> Self;
}
```

```rust
// crates/factory-server/src/scheduler/mod.rs
pub mod queue_order;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskKey {
    pub project: String,
    pub task: String,
}

const NOT_FOUND: &str = "not-found";

impl Scheduler {
    /// Puts a queued task at `position` of the whole queue, or last, keeping that order;
    /// saved before it takes effect. Publishes `changed` for the task and answers with
    /// the status. `not-found` if the task is not in the queue.
    pub fn move_in_queue(&self, key: TaskKey, position: usize) -> Result<SchedulerView, ApiError>;
}

impl Scheduler {
    /// Keeps only the places of `queued`; saves when that changed, saying on stderr if it
    /// cannot. Called from `queue()` under the state's lock.
    fn keep_places(&self, state: &mut State, queued: &[TaskKey]);
    /// Forgets the place of a task a run takes; saved like `keep_places`. Called from
    /// `admit` and `reserve`.
    fn forget_place(&self, state: &mut State, key: &TaskKey);
}
```

```rust
// crates/factory-server/src/http/dto.rs
/// `POST /scheduler/queue/move`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveRequest {
    pub project: String,
    pub task: String,
    /// The 0-based place in the whole queue; past the end is last.
    pub position: usize,
}
```

```rust
// crates/factory-server/src/http/scheduler.rs
/// `POST /scheduler/queue/move`: puts a queued task at a place of the queue.
pub async fn move_in_queue(
    State(scheduler): State<Scheduler>,
    Body(request): Body<MoveRequest>,
) -> Answer;

// crates/factory-server/src/http/mod.rs (router)
.route("/scheduler/queue/move", post(scheduler::move_in_queue))
```

```ts
// apps/desktop/src/api/factory.ts
export interface Factory {
  /** Puts a queued task at `position` (0-based) of the scheduler's whole queue, or last. */
  moveInQueue(project: string, task: string, position: number): Promise<void>;
}
```

```ts
// apps/desktop/src/api/http-factory.ts  (in createHttpFactory's object)
moveInQueue: (project, task, position) => Promise<void>; // POST /scheduler/queue/move {project, task, position}

// apps/desktop/src/api/fake-factory.ts  (in createFakeFactory's object)
// keeps a manual order applied to the queue it answers (computed or set by setScheduler);
// refuses with Refusal("task '<task>' of '<project>' is not in the queue"); calls changed()
moveInQueue: (project, task, position) => Promise<void>;
```

```ts
// apps/desktop/src/app/app-context.ts
export type DialogRequest =
  | { name: "new-task" }
  | { name: "cancel"; slug: string }
  | { name: "settings" }
  | { name: "log"; slug: string; log: string }
  | { name: "queue" };
```

```ts
// apps/desktop/src/dialogs/QueueDialog.tsx
/** The scheduler's runs and queue, across every project; queued rows reorder by drag and drop or buttons. */
export function QueueDialog({ projects, onClose }: { projects: ProjectBoard[]; onClose(): void }): JSX.Element;
```

```ts
// apps/desktop/src/board/task-text.ts
/** "Queue · <n>", or "Queue" while the scheduler's status is not known. */
export function queueLabel(status: SchedulerStatus | null): string;
/** The title of a task of the board, or its slug when the board does not know it. */
export function queuedTaskHeading(projects: readonly ProjectBoard[], project: string, slug: string): string;
```

```json
// apps/desktop/src-tauri/tauri.conf.json  (app.windows[0])
{ "title": "Factory", "width": 1100, "height": 720, "dragDropEnabled": false }
```

## Call Stack

Move:
1. `QueueDialog` row `onDrop` (target row index i) or "Move <task> up/down" (index ∓ 1) → `app.act(() => factory.moveInQueue(project, task, position))`.
2. `createHttpFactory.moveInQueue` → `ask("POST", { path: "/scheduler/queue/move", query: {} }, { project, task, position })`.
3. `http::scheduler::move_in_queue(State<Scheduler>, Body<MoveRequest>)` → `run_blocking(move || scheduler.move_in_queue(TaskKey { project, task }, position))`.
4. `Scheduler::move_in_queue` → `self.queue()?` → task absent → `Err(ApiError::new(NOT_FOUND, "task '<task>' of '<project>' is not in the queue"))`.
5. → `QueueOrder::moved(&keys, &key, position)` → `self.change_pauses(|pauses| pauses.with_queue_order(order))?` (saves, then applies) → `self.publish(&key, EventKind::Changed)` → `self.status()`.
6. Event → `factory.onChange` → `useScheduler` reloads → `QueueDialog` and the top bar show the new order.

Pass (and status):
1. `Scheduler::schedule` / `status` → `queue()`: tasks sorted by the usual rule, those with a run filtered out → `self.keep_places(&mut state, &queued_keys)` → `state.pauses.queue_order.arrange(waiting)` → `QueuedTaskView`s.
2. `schedule` → `admit(&key)` → `Admission::Admitted` → `self.forget_place(&mut state, &key)`.
3. `run(project, task)` → `reserve(&key, &slug)` → `self.forget_place(&mut state, &key)`.

## Test Plan

1. Through the entry point

   Rust, `crates/factory-server/src/scheduler/tests.rs` (the scheduler, as the server calls it):
   - `it_should_move_a_task_to_a_place_in_the_queue`: a-first, b-second, c-third wait; moving c-third to 1 answers `Ok` status with queue a-first, c-third, b-second.
   - `it_should_start_the_task_moved_first`: `max_agents` 1, c-third moved to 0; a pass starts only c-third.
   - `it_should_put_a_task_moved_past_the_end_last`: moving a-first to 9 of two lists b-second, a-first.
   - `it_should_move_a_paused_task`: everything paused; the move answers the reordered queue, rows still `paused: true`.
   - `it_should_put_tasks_that_join_later_after_the_moved_ones`: after a move, d-old (changed before all) starts waiting; queue is c-third, a-first, b-second, d-old.
   - `it_should_announce_a_move_in_the_queue`: the move publishes exactly `changed` for c-third.
   - `it_should_keep_the_queue_order_after_a_restart`: after a move, a new scheduler over the same home lists the moved order.
   - `it_should_forget_the_place_of_a_task_once_it_starts`: b-second moved first, `max_agents` 1, its run fails to start; status lists a-first before b-second.
   - `it_should_forget_the_place_of_a_task_run_by_name`: b-second moved first, run by name and its run fails; status lists a-first before b-second.
   - `it_should_forget_the_place_of_a_task_that_no_longer_waits_on_an_agent`: a moved task blocked on a human; after `status()`, the saved `queue_order` lists only the tasks still queued.
   - `it_should_forget_the_place_of_a_started_task_even_if_it_cannot_be_saved`: `scheduler.json` made unwritable after a move; the started task's place is still forgotten.
   - `it_should_fail_to_move_a_task_that_is_not_in_the_queue`: a running task; `Err(ApiError::new("not-found", "task '<t>' of 'repository' is not in the queue"))`, status unchanged.
   - `it_should_fail_to_move_a_task_if_the_order_cannot_be_saved`: `scheduler.json` is a directory; the move fails and the queue keeps its order.

   Rust, `crates/factory-server/src/http/tests.rs` (through the router):
   - `it_should_move_a_task_in_the_queue`: `POST /scheduler/queue/move` answers 200 with the reordered scheduler status.
   - `it_should_fail_to_move_a_task_that_is_not_in_the_queue`: 404 `not-found`.
   - `it_should_fail_to_move_to_a_negative_position`: 400 `invalid-input`.

   Frontend, `apps/desktop/src/board/Board.test.tsx`:
   - `it("should show the status first, then the queue, the project menu and the actions")` (the existing layout test, extended): order is status, "Queue · n", project menu, Settings, New task.
   - `it("should show how many tasks wait in the queue on the queue button")`: three queued tasks of two projects → "Queue · 3".
   - `it("should open the queue from the top bar")`: clicking the Queue button asks for `{ name: "queue" }`.

   Frontend, `apps/desktop/src/dialogs/QueueDialog.test.tsx`:
   - `it("should list the tasks at work and the queue in order, each with its project")`.
   - `it("should say which queued tasks are paused or could not start")`: "Paused", "Not started: <problem>".
   - `it("should say no task waits if the queue is empty")`.
   - `it("should fail to show the queue if the scheduler cannot be read")`: "Could not read the queue: <message>".
   - `it("should move a task where it is dropped")`: dragStart on c-third, dragOver + drop on a-first → list c-third, a-first, b-second.
   - `it("should move a task up")`.
   - `it("should move a task down")`.
   - `it("should not move the first task up nor the last down")`: those buttons are disabled.
   - `it("should show the refusal and keep the order if a move is refused")`.

   Frontend, `apps/desktop/src/App.test.tsx`:
   - `it("should open the queue dialog from the board's top bar")`: the real app shows the dialog titled "Queue".

2. Real adapters

   Rust, `crates/factory-server/src/scheduler/file_pause_repository.rs`:
   - `it_should_find_the_queue_order_that_was_saved`: round trip, and the exact pretty JSON with `queue_order` as `[{"project", "task"}]`.
   - `it_should_find_no_queue_order_in_a_file_of_an_earlier_version`: a file without `queue_order` reads as `QueueOrder::default()`.

   Frontend, `apps/desktop/src/api/http-factory.test.ts`:
   - `it("should move a task in the queue")`: one `POST http://lab:7777/api/v1/scheduler/queue/move` with `{ project, task, position }`.

   Frontend, `apps/desktop/src/api/fake-factory.test.ts`:
   - `it("should move a task in the queue")`: the fake's scheduler answers the new order.
   - `it("should fail to move a task that is not in the queue")`.

3. Below the entry point

   Frontend, `apps/desktop/src/board/task-text.test.ts`:
   - `it("should name the queue button with how many tasks wait, or alone when unknown")`.

4. End to end

   `e2e-tests/tests/queue.spec.js`:
   - `test('the user drags a task to the front of the queue and the scheduler takes it first')`: scheduler paused through the CLI, two tasks planned; on the board "Queue · 2" opens the dialog, the second row is dragged onto the first, the dialog lists it first, and `factory scheduler status` prints it first.
