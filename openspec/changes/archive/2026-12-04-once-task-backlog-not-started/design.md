## Review

- Decided (Q1): only the description is editable; the edit clears the title and the server asks the title agent for a new one, as after an add. Not a human-typed title, not a slug rename.
- Decided (Q2): offered on the CLI (`factory edit`), HTTP (`POST …/edit`) and the board's task screen.
- The edit is a transition on `Task` (`Task::edit`), refused outside `backlog` with `illegal-move`, not a check in the service; history event `edited`, note null, `updated_at` bumped.
- A stale title is guarded in `TaskTitler::give`: it stores a title only if the task still has the description it was made from (`MadeTitle.from`), not by cancelling the agent run.
- `Factory::execute` titles in the background after `Edit` as after `Add`; an unchanged task keeps its title, so the agent is not asked.
- New types: `TaskEditor`/`TaskEditorApi`, `Command::Edit`, `MadeTitle`, `EditRequest`; changed: `Task`, `TaskTitlerApi` (`make` returns `MadeTitle`, `give` takes it), `Services`, `Factory`, CLI `Commands`, desktop `Factory`.
- Public API: new verb `factory edit <TASK> <DESCRIPTION>` and route `POST /projects/{p}/tasks/{t}/edit` `{description}`; stored format unchanged (`edited` is one more history event string).
- Out of scope: editing title or slug; editing after planning starts; listing `factory edit` in `next_steps` (they keep `factory plan <slug>` only, as `remove` is not listed either).
- Assumptions: an edit to the same text (trimmed) is a silent no-op, not a refusal; the old description is not kept in the history note; the board edits in place in the side, no dialog.
- Risks: a title for the old description already stored a moment before the edit is cleared by the edit itself, so no stale title survives; a second agent call per edit.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types of the edit (green = new, yellow = changed)
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Command:::changed
  class EditRequest:::new
  class Factory:::changed
  class Services:::changed
  class TaskEditor:::new
  class Task:::changed
  class TaskTitler:::changed
  class MadeTitle:::new
  class TaskRepository
  class TaskDescription
  EditRequest ..> Command : Edit
  Factory --> Command : execute Edit, then Title
  Services --> TaskEditor : editor
  TaskEditor --> Task : edit(description, now)
  TaskEditor --> TaskRepository : find, save
  TaskTitler --> MadeTitle : make / give
  MadeTitle --> TaskDescription : from
  TaskTitler --> TaskRepository : find, save
```

```mermaid
---
title: Editing a backlog task, then titling it again
---
sequenceDiagram
  participant Http as POST …/tasks/{t}/edit
  participant Factory
  participant Api as commands::edit
  participant Editor as TaskEditor
  participant Tasks as TaskRepository
  participant Titler as TaskTitler
  participant Agent as AppAgent
  Http->>Factory: execute(project, Edit{task, description})
  Factory->>Api: execute(Edit) under the task's lock
  Api->>Editor: edit(slug, TaskDescription)
  Editor->>Tasks: find(slug)
  alt not in backlog
    Editor-->>Api: TaskError::IllegalMove "cannot edit a task in planning"
    Api-->>Http: error illegal-move
  else same description
    Editor-->>Api: task unchanged
  else new description
    Editor->>Tasks: save(task.edit(description, now))
    Editor-->>Api: task, title None
  end
  Api-->>Factory: Reply::Task
  Factory-->>Http: 200 task; publish changed
  Factory->>Factory: title_soon (thread)
  Factory->>Titler: execute(Title{task}) → make(slug)
  Titler->>Agent: ask(prompt with new description)
  Titler->>Tasks: give(slug, MadeTitle{title, from}) under lock
  alt task titled meanwhile or description changed since
    Titler-->>Factory: task unchanged
  else
    Titler->>Tasks: save(task.with_title(title))
  end
  Factory->>Factory: publish changed
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/task.rs
pub(crate) const EDITED: &str = "edited";

impl Task {
    /// A human rewrites the description of a backlog task. A new description
    /// clears the title and records `edited`; the same one changes nothing.
    /// Fails with `IllegalMove { action: "edit", .. }` outside the backlog.
    pub fn edit(self, description: TaskDescription, now: DateTime<Utc>) -> Result<Self, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/task_editor.rs
pub struct TaskEditor {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskEditor {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self;
}

pub trait TaskEditorApi: Send + Sync {
    /// Gives a backlog task a new description, which clears its title. The
    /// caller holds the task's lock. Saves only when the task changed.
    fn edit(&self, slug: &TaskSlug, description: TaskDescription) -> Result<Task, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/task_titler.rs
/// A title the agent made, with the description it was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeTitle {
    pub title: TaskTitle,
    pub from: TaskDescription,
}

pub trait TaskTitlerApi: Send + Sync {
    /// A title for the task from the title agent, or `None` if it has one
    /// already (the agent is not asked). Takes seconds: hold no lock.
    fn make(&self, slug: &TaskSlug) -> Result<Option<MadeTitle>, TaskError>;
    /// Gives the task the title, unless it got one meanwhile or its
    /// description is no longer the one the title was made from. The caller
    /// holds the task's lock.
    fn give(&self, slug: &TaskSlug, made: MadeTitle) -> Result<Task, TaskError>;
}
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    // … existing variants
    /// Rewrite the description of a backlog task. Its title is made again.
    Edit { task: String, description: String },
}
// Command::task(): Self::Edit { task, .. } => Some(task)
```

```rust
// crates/factory-core/src/api/commands.rs
// execute(): Command::Edit { task, description } => on_task(services, task, |slug| edit(services, slug, description))
fn edit(services: &Services, slug: &TaskSlug, description: String) -> Result<TaskView, ApiError>;
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Services {
    // … existing fields
    pub editor: TaskEditor,
}
// editor: TaskEditor::new(tasks.clone(), clock.clone())
```

```rust
// crates/factory-server/src/http/dto.rs
/// `POST …/edit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditRequest {
    pub description: String,
}
// crates/factory-server/src/http/tasks.rs, command(): "edit" => Command::Edit { task, description: request.description }
```

```rust
// crates/factory-server/src/factory.rs
impl Factory {
    /// As before; after an `Add` or an `Edit` that succeeds it also titles
    /// the task on a thread of its own.
    pub fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, ApiError>;
}
```

```rust
// crates/factory-cli/src/cli/mod.rs
pub enum Commands {
    // … existing variants
    /// Rewrite the description of a task in the backlog. Its title is made again.
    Edit { task: String, description: String },
}

// crates/factory-cli/src/cli/edit.rs
pub fn run(client: &Client, task: String, description: String) -> Result<TaskView, CliError>;

// crates/factory-cli/src/main.rs: Commands::Edit { task, description } => show(json, &edit::run(&client, task, description)?)
// crates/factory-cli/src/cli/http_transport.rs: Command::Edit { task, description } => send::<TaskView>(on(&task, "/edit"), Some(&EditRequest { description }))
```

```ts
// apps/desktop/src/api/factory.ts
export interface Factory {
  // … existing methods
  /** Rewrites the description of a backlog task; the factory makes its title again. */
  edit(project: string, slug: string, description: string): Promise<void>;
}

// apps/desktop/src/api/http-factory.ts
// edit: (project, slug, description) => act(project, slug, "edit", { description })

// apps/desktop/src/api/fake-task.ts
/** Refuses outside the backlog and a blank description; the same text changes nothing. */
export function edit(fake: FakeTask, description: string, now: Date): FakeTask;

// apps/desktop/src/api/fake-factory.ts
// edit: (project, slug, description) => answerLater("edit", () => change(project, slug, (task) => fakeTask.edit(task, description, now())))

// apps/desktop/src/task/TaskAside.tsx
/** The description of the task; in the backlog, with "Edit description". Private to TaskAside. */
function Description({ task }: { task: Task }): JSX.Element;

// apps/desktop/src/board/task-text.ts, historySentence(): case "edited": "You edited the description."
```

## Call Stack

Edit:

1. CLI `factory edit <task> <description>` → `edit::run` → `Client::execute(Command::Edit)` → `HttpTransport` → `POST …/tasks/{t}/edit` `{description}`; board `factory.edit` → same route.
2. `http::tasks::act` → `command("edit", task, body)` → `parse::<EditRequest>` → `Command::Edit` → `change` → `Factory::execute(project, Command::Edit { task, description })`.
3. `Api::execute` → `commands::execute` → `on_task(services, task, …)` (`TaskSlug::new`, `services.lock(&slug)`) → `commands::edit(services, slug, description)`
   1. `TaskDescription::new(description)?` (`invalid-input` when blank)
   2. `services.editor.edit(slug, description)` → `finder.find(slug)` (`not-found`) → `task.clone().edit(description, clock.now())` (`illegal-move` outside backlog) → `tasks.save(&edited)` when `edited != task` → `edited`
   3. `shown(services, task)` → `Reply::Task(view)`
4. `Factory::announce` publishes `changed`; `Factory::execute` → `title_soon(project, &reply)` → thread → `Factory::title` → `execute(Command::Title)`.

Title (changed):

1. `commands::title` → `titler.make(&slug)` → `find` → titled: `None`; else `ask(&task.description)` → `Some(MadeTitle { title, from: task.description })`.
2. `Some(made)` → `services.lock(&slug)?` → `titler.give(&slug, made)` → `find` → `task.title.is_some() || task.description != made.from` → `Ok(task)`; else `task.with_title(made.title)` → `tasks.save`.

## Test Plan

1. Through the entry point
   - `crates/factory-core/src/api/tests.rs`
     - `it_should_edit_a_backlog_task`: `Edit` on a titled backlog task with `"  Add due dates and an overdue filter "` answers the task view with the trimmed description and no title; the stored task equals the seeded one with that description, `title: None`, an `edited` history entry (backlog → backlog, note `None`) at the fake clock's time and that `updated_at`.
     - `it_should_leave_the_task_as_it_was_if_the_description_is_the_same`: the current description with spaces around it → the task view as seeded; stored task unchanged (title, history, `updated_at`).
     - `it_should_fail_to_edit_a_task_that_started_planning`: a planning task → `ApiError` code `illegal-move`, message "cannot edit a task in planning"; stored task unchanged.
     - `it_should_fail_to_edit_if_description_is_blank`: `"  "` → code `invalid-input`, message "task description must not be empty".
     - `it_should_fail_to_edit_a_missing_task`: code `not-found`.
   - `crates/factory-cli/src/cli/edit.rs`
     - `it_should_edit_a_backlog_task`: through the client, the task view with the new description and no title; the stored task likewise.
   - `crates/factory-cli/src/cli/http_transport.rs`
     - `it_should_answer_every_command_as_the_api_does` (existing): `commands()` and `commands_on()` gain `Command::Edit` on a backlog task, before it is planned; HTTP and in-process answers are equal.
   - `crates/factory-server/src/http/tests.rs`
     - `it_should_title_an_edited_task_again`: a titled backlog task, `InMemoryAppAgent::answering("Due dates and overdue filter")`; `POST /projects/-/tasks/add-due-dates/edit` `{"description": "Add due dates and an overdue filter"}` answers 200 with `title: None`; two `changed` events follow; the stored task has the new description, the new title and the edit's `updated_at`; the agent's one prompt contains the new description.
   - `apps/desktop/src/task/TaskAside.test.tsx`
     - `it("should edit the description of a backlog task")`: open the archive task, "Edit description", replace the text, "Save description" → status "Description saved.", the Task section reads the new description, the latest history line "You edited the description.", and `boardTask("archive-done-todos")` has the new description.
     - `it("should not save a blank or unchanged description")`: "Save description" disabled with the text untouched and with it cleared.
     - `it("should discard the changes")`: type, "Discard changes" → the description as it was, the task unchanged in the fake.
     - `it("should fail to edit if the factory refuses, and keep what was typed")`: `theFake().refuse("edit", new Refusal("cannot edit a task in planning"))` → the alert says it, the text box keeps the typed text.
     - `it("should not offer to edit a task past the backlog")`: the ready-to-build task has no "Edit description".
   - `apps/desktop/src/api/http-factory.test.ts`
     - `it("should edit a task")`: `POST /api/v1/projects/todo-cli/tasks/archive-done-todos/edit` with body `{"description": "…"}`.
3. Below the entry point
   - `crates/factory-core/src/domain/services/task_titler.rs`
     - `it_should_skip_giving_a_title_made_from_an_older_description`: `make` with an answering agent, then the stored task is edited (`Task::edit`), then `give(slug, made)` → `Ok(edited task)`; the stored task is the edited one, untitled. (Behaviour test: the race cannot be reached through `Title`.)
   - `apps/desktop/src/board/task-text.test.ts`
     - `it("should say the description was edited")`: `historySentence` of `edited` → "You edited the description."
4. End to end
   - `e2e-tests/tests/titles.spec.js`
     - `editing a backlog task gives it a new title`: `scriptTitle("Due dates")`, add a task through the New task dialog, its card reads "Due dates"; `scriptTitle("Due dates and overdue filter")`, open the task, "Edit description", type a new description, "Save description"; the side shows it and "You edited the description."; back on the board the Backlog card reads "Due dates and overdue filter" without a reload.
