## Review

- A task can be created with **auto build**: when its plan passes the planning gate it goes straight to building, no approval. Example: `factory add "Add due dates" --auto-build` (or "Auto build" ticked in the New task dialog, then "Add and start planning") → the planner runs, reports done, the gate passes, and the history shows `auto build` planning → building; the build agent starts in the same scheduler run.
- One history entry `auto build` from planning to building, not `done` into ready-to-build followed by a second move: the task is never seen waiting in ready-to-build, so no "waits for you" row, notification or Build button flashes up.
- The move is decided in `Task::advance` (entity transition), not in the runner or scheduler: `factory advance` by hand and the scheduler behave the same.
- The note left on building is what `factory build` would leave (the revised-plan note only after a plan gap), not the planner's report note.
- The flag is set only at creation and never changed afterwards; it applies to every plan of the task, revisions after a plan gap included.
- Public types: `Task.auto_build`, `Task::with_auto_build`, `Command::Add.auto_build`, `TaskCreatorApi::add/create(…, auto_build)`, `TaskView.auto_build`; desktop `Factory.add(…, autoBuild)`, `Task.auto_build`.
- Storage: task files gain `auto_build` (written only when true); files without it read as false. API: `POST /projects/{p}/tasks` takes `auto_build?`. CLI: `factory add --auto-build`.
- Out of scope: turning auto build on or off after creation, a project-wide default, remembering the checkbox between dialogs, showing it on board cards.
- Assumptions (decided without asking): the name is "Auto build" (the brief's own pick); off by default; the checkbox applies to both add buttons; it is shown on the task screen and CLI status only while in backlog or planning; readiness is not re-checked at the auto move (the run already checked it, and a manual `advance` on an unready project leaves the task in building with its `problem`, as any other agent phase).
- Risks: a bad plan is built without a human look; the human still sees it in verification findings and the PR review route.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Leaving planning
---
stateDiagram-v2
    classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
    classDef changed fill:#fff1c2,stroke:#b58900,color:#000
    classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
    Planning --> ReadyToBuild: done, gate passed, auto_build false
    ReadyToBuild --> Building: approved (human)
    Planning --> Building: auto build (done, gate passed, auto_build true)
    class Planning changed
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/task.rs
pub(crate) const AUTO_BUILD: &str = "auto build";

pub struct Task {
    // … existing fields …
    /// Chosen at creation: a plan that passes its gate goes to building
    /// without approval. `#[serde(default, skip_serializing_if = "is_false")]`.
    pub auto_build: bool,
}

impl Task {
    /// Not a move: set once by the creator, right after `create`.
    pub fn with_auto_build(self, auto_build: bool) -> Self;
    /// Changed: a planning `done` with a passed gate on an auto-build task
    /// moves to Building with event `auto build` and the note `build` would
    /// leave, instead of to ReadyToBuild.
    pub fn advance(self, gate: &GateReport, now: DateTime<Utc>) -> Result<Self, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/task_creator.rs
pub trait TaskCreatorApi: Send + Sync {
    fn add(&self, slug: TaskSlug, description: TaskDescription, auto_build: bool) -> Result<Task, TaskError>;
    fn create(&self, slug: TaskSlug, description: TaskDescription, auto_build: bool) -> Result<Task, TaskError>;
}
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    Add {
        description: String,
        slug: Option<String>,
        /// `#[serde(default)]`
        auto_build: bool,
    },
    // … unchanged …
}
```

```ts
// apps/desktop/src/api/factory.ts
export interface Task {
  // … existing fields …
  readonly auto_build: boolean;
}
export interface Factory {
  add(project: string, description: string, slug: string | undefined, autoBuild: boolean): Promise<Task>;
}

// apps/desktop/src/app/moves.ts
export function addTask(factory: Factory, project: string, description: string, autoBuild: boolean): Promise<Task>;
```

## Call Stack

Add with auto build (CLI / HTTP):

```
factory add <desc> --auto-build            (crates/factory-cli/src/main.rs, cli/mod.rs: Add { auto_build })
  cli::add::run(client, description, slug, images, auto_build)
    client.execute(Command::Add { description, slug, auto_build })
POST /projects/{p}/tasks {description, slug?, auto_build?}   (factory-server http/tasks.rs::add, AddRequest)
  → Command::Add { description, slug, auto_build }
api::commands::add(services, description, slug, auto_build)
  TaskCreator::add(slug, description, auto_build)        [creation lock]
    TaskCreator::create(slug, description, auto_build)
      Task::create(slug, description, now).with_number(n).with_auto_build(auto_build)
      TaskRepository::save(&task)
  → TaskView { auto_build, … }
```

Add from the desktop:

```
NewTaskDialog add(start)        (autoBuild = "Auto build" checkbox)
  addTask(factory, project, description, autoBuild)
    factory.add(project, description, undefined, autoBuild)   (and addSuffixed retries keep autoBuild)
      http-factory: POST …/tasks {description, slug, auto_build}
      fake-factory: fakeTask.createTask(…, autoBuild)
  start ? startPlanning(factory, project, slug)
```

Plan passes on an auto-build task:

```
TaskRunner::drive(task in Planning)
  run_phase → agents.run(session) → settle(started, exit, log)
    TaskAdvancer::advance_held(slug)
      GateChecker::check(task) → GateReport (passed)
      Task::advance(&gate, now)
        to = phase.after(Done) = ReadyToBuild
        auto_build && to == ReadyToBuild → moved_to(Building, AUTO_BUILD, note as build(), now)
      TaskRepository::save(&advanced)
  loop: task.waits_on_agent() (Building) → run_phase(Building)
```

Desktop fake factory mirrors it: `fake-task.ts::planReady` records `auto build` into building when `task.auto_build`.

## Test Plan

1. Through the entry point

   **Add a task that builds by itself**
   - `crates/factory-core/src/api/tests/add.rs`
     - `it_should_add_a_task_that_builds_by_itself`: `Command::Add { auto_build: true }` stores and answers a backlog task with `auto_build` true.
     - `it_should_add_a_task_that_waits_for_approval_by_default`: `auto_build: false` → stored and answered with false.
   - `crates/factory-server/src/http/tests.rs`
     - `it_should_add_a_task_that_builds_by_itself`: body `{"description":…,"auto_build":true}` → 200 task with `auto_build` true.
     - `it_should_add_a_task_that_waits_for_approval_if_auto_build_is_absent`: no field → `auto_build` false.
     - `it_should_fail_to_add_if_auto_build_is_not_a_boolean`: `"yes"` → 400 `invalid-input` "invalid body: …", no task stored.
   - `crates/factory-cli/src/cli/add.rs`
     - `it_should_add_a_task_that_builds_by_itself`: `run(…, auto_build: true)` → view with `auto_build` true, stored task has it.
   - `apps/desktop/src/dialogs/NewTaskDialog.test.tsx`
     - `should offer auto build unchecked`: checkbox "Auto build" unchecked, hint shown.
     - `should add and plan a task that builds by itself`: checked + "Add and start planning" → fake got `add` with autoBuild true, then `plan`; dialog closes.
     - `should add to the backlog a task that builds by itself`: checked + "Add to backlog" → `add` with true, no `plan`.
     - `should add a task that waits for approval if auto build is unchecked`: → `add` with false.
     - `should lock auto build once planning is refused`: added state shows the checkbox checked and disabled.
   - `apps/desktop/src/api/factory-contract.ts` (run over fake and HTTP)
     - `should answer an added task that builds by itself`: `add(…, true)` answers `auto_build` true; `add(…, false)` answers false.

   **Plan passes on an auto-build task**
   - `crates/factory-core/src/api/tests/advance.rs`
     - `it_should_build_a_planned_task_by_itself_if_it_builds_by_itself`: planning + done + passed gate → Building, note None, last history `auto build` planning→building, no `done` entry.
     - `it_should_carry_the_revised_plan_into_building_if_it_builds_by_itself`: a task built before, back from a plan gap → Building with `plan revised after: <reason>`.
     - `it_should_keep_a_task_that_builds_by_itself_in_planning_if_its_gate_fails`: failed gate → stays in Planning, failed_gates 1.
     - `it_should_wait_for_approval_if_the_task_does_not_build_by_itself`: auto_build false → ReadyToBuild with `done` (existing behaviour kept).
   - `crates/factory-core/src/api/tests/run.rs`
     - `it_should_run_on_into_building_if_the_task_builds_by_itself`: one run runs the planning then the building agent; the task ends where building's scripted report leaves it.
   - `apps/desktop/src/api/fake-factory.test.ts`
     - `should build a planned task by itself if it builds by itself`: the fake's planning of an auto-build task ends in building with an `auto build` entry.

   **Say that a task builds by itself**
   - `crates/factory-cli/src/cli/status.rs`
     - `it_should_say_a_planning_task_builds_by_itself`: short status prints `auto build: builds once the plan is ready, without approval` after the phase line.
     - `it_should_not_say_auto_build_once_building`: same task in building → no such line.
   - `apps/desktop/src/task/TaskScreen.test.tsx`
     - `should say a backlog task builds by itself`: side shows "Auto build · builds once the plan is ready, without your approval".
     - `should not say auto build once building`: no "Auto build" line.
     - `should say building starts by itself while planning a task that builds by itself`: agent running card ends with "You'll be asked only if the planner has questions: building starts by itself."

2. Real adapters

   **File task repository** (`crates/factory-core/src/infrastructure/repositories/file_task_repository.rs`)
   - `it_should_read_a_task_stored_before_auto_build_as_waiting_for_approval`: a task file without `auto_build` reads with false.
   - `it_should_store_auto_build_only_when_it_is_on`: saving a false task writes no `auto_build` key; a true one round-trips.

3. Below the entry point
   - `apps/desktop/src/board/history-sentence.test.ts` · `should say the plan went to building by auto build` (supports "Say that a task builds by itself"): with and without a note.
   - `apps/desktop/src/board/activity-rows.test.ts` · `should say an auto build move with its note` (supports "Say that a task builds by itself"): Planning → Building, note "auto build".
   - `apps/desktop/src/task/state-card-text.test.ts` · `should say when you will be asked while planning a task that builds by itself` (supports "Say that a task builds by itself").

4. End to end
   - `e2e-tests/tests/auto-build.spec.js` · `a task added with auto build is planned and built without approval`: in the page, New task, tick "Auto build", "Add and start planning"; the planner's scripted `plan` reports done; the task reaches Done recently with no "Needs you" in between, `factory.status(slug)` has `auto_build` true, and `factory.cli('history', slug, '--json')` has an `auto build` entry from planning to building and no `approved` or `ready-to-build`.
