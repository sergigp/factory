## Review

- Decided (Q1): the title is made in the background after the add, not during it; the add answers at once with `title: null`.
- Decided (Q2): the title agent uses model `sonnet`, fixed, with no new config key (the answer named the model only); command is the project's `[agent] command`.
- Decided (Q3): on server start, every open (not closed, not cancelled) untitled task gets a title, one at a time; this is also the only retry of a failed title.
- A reusable app-agent port (prompt in, text out, no tools), not a titler-only adapter; the title is its first use. Plain `run_within` with a 2-minute timeout in the temp dir, not the phase runner's process group and host.
- A new API command `Title`, not a direct service call from the server: it goes through `Factory::execute`, so `changed` is published as for any command. No CLI verb or HTTP route for it.
- The agent runs with no lock held; only storing the title takes the task's lock, and a title given meanwhile wins.
- Making a title is not a move: `updated_at` and history unchanged, so the scheduler's recorded problems and the board's "ago" times are untouched.
- New types: `TaskTitle`, `TaskTitler`/`TaskTitlerApi`, port `AppAgent` with `ClaudeAppAgent` and `InMemoryAppAgent`, `Command::Title`, `TaskError::Untitled` (code `title-failed`); changed: `Task`, `TaskView`, `Ports`, `Services`, `Factory`.
- Stored format: `task.json` gets optional `title` (`serde(default)`, skipped when none), so old records read as untitled and untitled records are written as before. JSON task views gain `title`; CLI text gains a `title:` line; routes and verbs unchanged.
- Out of scope: humans typing or editing a title; a config key for the model; titles in `factory list` text; other app agents.
- Assumptions: output kept is first non-empty line, ends stripped of quotes/backticks/`*`/`#`, cut to 10 words; the task screen's side keeps the full description; failures go to the server's error stream only.
- Risks: every add spends one `sonnet` call; without a logged-in `claude` on the server's machine tasks keep showing their description; a title process outlives a server stop by at most its 2-minute limit.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types of the title agent (green = new, yellow = changed)
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Factory:::changed
  class Command:::changed
  class TaskTitler:::new
  class AppAgent:::new
  class ClaudeAppAgent:::new
  class InMemoryAppAgent:::new
  class Task:::changed
  class TaskTitle:::new
  class TaskView:::changed
  class TaskRepository
  Factory --> Command : execute Title
  Command --> TaskTitler : make, give
  TaskTitler --> AppAgent : ask(prompt)
  TaskTitler --> TaskRepository : find, save
  AppAgent <|.. ClaudeAppAgent
  AppAgent <|.. InMemoryAppAgent
  Task --> TaskTitle : title
  TaskView ..> Task : from
```

```mermaid
---
title: Adding a task, then titling it in the background
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Titler as TaskTitler
    participant Agent as ClaudeAppAgent
  end
  box rgb(255,241,194) Changed
    participant Factory
    participant Api as Api (commands)
  end
  box Unchanged
    participant Http as POST /projects/{p}/tasks
    participant Tasks as TaskRepository
  end
  Http->>Factory: execute(project, Add{description, slug})
  Factory->>Api: execute(Add)
  Api-->>Factory: Reply::Task(view, title null)
  Factory-->>Http: 200 task
  Factory->>Factory: title_soon (thread)
  Factory->>Api: execute(Title{task})
  Api->>Titler: make(slug)
  Titler->>Tasks: find(slug)
  Titler->>Agent: ask(prompt with description)
  alt agent fails, times out or answers nothing usable
    Agent-->>Titler: Err / empty
    Titler-->>Api: TaskError::Untitled
    Api-->>Factory: ApiError title-failed
    Factory->>Factory: eprintln, nothing published
  else title
    Agent-->>Titler: "Due dates for todos"
    Api->>Api: lock(slug)
    Api->>Titler: give(slug, title)
    Titler->>Tasks: find, save(task.with_title)
    Api-->>Factory: Reply::Task(view with title)
    Factory->>Factory: publish changed(project, task)
  end
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/task_title.rs
const MAX_WORDS: usize = 10;

/// A task's name at a glance, made from its description by the title agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskTitle(String);

impl TaskTitle {
    /// From what the title agent printed: its first non-empty line, trimmed,
    /// with `"`, `'`, `` ` ``, `*` and `#` stripped from its ends, cut to its
    /// first 10 words. Fails with "task title must not be empty".
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError>;
    pub fn as_str(&self) -> &str;
}

impl fmt::Display for TaskTitle;
```

```rust
// crates/factory-core/src/domain/task/task.rs
pub struct Task {
    pub slug: TaskSlug,
    /// A short name, made by the title agent. Absent until it is made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<TaskTitle>,
    pub description: TaskDescription,
    // … every other field unchanged
}

impl Task {
    /// `title: None`.
    pub fn create(slug: TaskSlug, description: TaskDescription, now: DateTime<Utc>) -> Self;
    /// Names the task. Not a move: neither `updated_at` nor the history change.
    pub fn with_title(self, title: TaskTitle) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task/errors.rs
pub enum TaskError {
    // … existing variants
    /// code `title-failed`
    #[error("no title could be made: {0}")]
    Untitled(anyhow::Error),
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/claude_app_agent.rs
const MODEL: &str = "sonnet";
const TIMEOUT: Duration = Duration::from_secs(120);

/// An agent the factory asks for itself: a prompt in, text out, no tools.
pub trait AppAgent: Send + Sync {
    /// Fails if the agent could not be started, exited with an error (its
    /// last lines in the message) or ran past its time.
    fn ask(&self, prompt: &str) -> anyhow::Result<String>;
}

/// `<command> --print <prompt> --output-format text --model sonnet
/// --permission-mode dontAsk`, run in the temp dir, killed after the timeout.
pub struct ClaudeAppAgent {
    command: String,
    timeout: Duration,
}

impl ClaudeAppAgent {
    pub fn new(command: impl Into<String>) -> Self;
    pub fn with_timeout(self, timeout: Duration) -> Self;
}

impl AppAgent for ClaudeAppAgent {
    fn ask(&self, prompt: &str) -> anyhow::Result<String>;
}

#[cfg(any(test, feature = "test-support"))]
pub struct InMemoryAppAgent {
    answer: Result<String, String>,
    prompts: std::sync::Mutex<Vec<String>>,
}

#[cfg(any(test, feature = "test-support"))]
impl InMemoryAppAgent {
    pub fn answering(answer: &str) -> Self;
    pub fn failing(problem: &str) -> Self;
    /// The prompts it was asked, in order.
    pub fn prompts(&self) -> Vec<String>;
}

#[cfg(any(test, feature = "test-support"))]
impl AppAgent for InMemoryAppAgent {
    fn ask(&self, prompt: &str) -> anyhow::Result<String>;
}
```

```rust
// crates/factory-core/src/domain/services/task_titler.rs
/// Asks for a title of at most 10 words, grammar optional, the title only on
/// one line, followed by the description.
const TITLE_PROMPT: &str = "…";

pub struct TaskTitler {
    tasks: Arc<dyn TaskRepository>,
    agent: Arc<dyn AppAgent>,
}

impl TaskTitler {
    pub fn new(tasks: Arc<dyn TaskRepository>, agent: Arc<dyn AppAgent>) -> Self;
}

pub trait TaskTitlerApi: Send + Sync {
    /// A title for the task from the title agent, or `None` if it has one
    /// already (the agent is not asked). Takes seconds: hold no lock.
    fn make(&self, slug: &TaskSlug) -> Result<Option<TaskTitle>, TaskError>;
    /// Gives the task the title, unless it got one meanwhile. The caller
    /// holds the task's lock.
    fn give(&self, slug: &TaskSlug, title: TaskTitle) -> Result<Task, TaskError>;
}

impl TaskTitler {
    fn prompt(description: &TaskDescription) -> String;
}
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    // … existing variants
    /// Give a task a short title made by the title agent, unless it has one.
    Title { task: String },
}
// Command::task(): Self::Title { task } => Some(task)
```

```rust
// crates/factory-core/src/api/commands.rs
/// Asks for the title with no lock held, then stores it under the task's lock.
fn title(services: &Services, task: String) -> Result<Reply, ApiError>;
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Ports {
    // … existing fields
    pub app_agent: Arc<dyn AppAgent>,
}
pub struct Services {
    // … existing fields
    pub titler: TaskTitler,
}
// MachineWiring::ports: app_agent = ClaudeAppAgent::new(<[agent] command>)
// Ports::fake: app_agent = InMemoryAppAgent::failing("no title agent")
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    pub slug: String,
    pub title: Option<String>,
    pub description: String,
    // … every other field unchanged
}
// Display: "  title:        <title>" before "  description:  …", only when set
```

```rust
// crates/factory-server/src/factory.rs
impl Factory {
    /// As before; after an `Add` that succeeds it also titles the new task
    /// on a thread of its own.
    pub fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, ApiError>;
    /// Titles, one at a time, every task of every project that has no title
    /// and is neither closed nor cancelled. Blocks until done.
    pub fn title_untitled(&self);
}

impl Factory {
    fn title_soon(&self, project: &ProjectSelector, reply: &Reply);
    /// Executes `Title`; a failure goes to the error stream as
    /// "factory server: no title for <project>/<task>: <message>".
    fn title(&self, project: &ProjectSelector, task: String);
}
```

```rust
// crates/factory-server/src/server.rs
// launch(): builds one `Factory`, spawns a thread named "titles" running
// `factory.title_untitled()`, then hands the factory to the router.
```

```ts
// apps/desktop/src/api/factory.ts
export interface Task {
  slug: string;
  /** A short name made by the factory's title agent; null until made. */
  title: string | null;
  description: string;
  // … unchanged
}

// apps/desktop/src/board/task-text.ts
/** What a task is called on screen: its title, or its description while it has none. */
export function taskHeading(task: Task): string;

// apps/desktop/src/api/fake-task.ts, apps/desktop/src/api/fake-seed.ts
// createTask and seeded() give `title: null`.
```

```js
// e2e-tests/fakes/agent.mjs
// Title mode, before anything else: started with `--output-format text`
// (argv after `--print <prompt>`), it prints `$E2E_STATE/title` and exits 0,
// or exits 1 when that file is missing.

// e2e-tests/helpers/factory.js
/** What the title agent answers from now on. */
scriptTitle(title)
```

```sh
# crates/factory-cli/tests/agents_of_the_server.rs, the stand-in agent script
# first line: [ "$3" = "--output-format" ] && [ "$4" = "text" ] && exit 1
```

## Call Stack

Add, then title in the background:

1. `http::tasks::add` → `Factory::execute(project, Command::Add { description, slug })`
2. → `Api::execute` → `commands::add` → `TaskCreator::create` → `Task::create` (title `None`) → `Reply::Task(view)`; `Factory::announce` publishes `changed`; the handler answers 200.
3. `Factory::execute` → `title_soon(project, &reply)` → `thread::spawn` → `Factory::title(project, view.slug)`
4. → `Factory::execute(project, Command::Title { task })` → `Api::execute` → `commands::title(services, task)`
   1. `TaskSlug::new(task)?`
   2. `services.titler.make(&slug)` → `tasks.find(slug)` (`NotFound` if absent) → `Some(title)` already → `Ok(None)`; else `agent.ask(&prompt(description))` → `TaskTitle::new(answer)`; agent error or `ValidationError` → `TaskError::Untitled`.
   3. `None` → `shown(services, services.finder.find(&slug)?)`
   4. `Some(title)` → `services.lock(&slug)?` → `services.titler.give(&slug, title)` → `tasks.find` → unchanged if it has a title, else `task.with_title(title)` → `tasks.save` → `shown(services, task)`
5. `Factory::announce` publishes `changed` for the task; on `Err`, `Factory::title` writes "factory server: no title for <project>/<task>: <message>" to stderr and nothing is published.

Server start:

1. `server::launch` → `Factory::new(api, events)` → `thread::Builder::new().name("titles").spawn(move || factory.title_untitled())`
2. `title_untitled` → `api.query(<no project>, Query::ListAll { waiting: false })` → every project's tasks with `title == None` and phase not `closed`/`cancelled` → for each, in order: `Factory::title(<project named>, slug)` (step 4 above).

## Test Plan

1. Through the entry point
   - `crates/factory-core/src/api/tests.rs`
     - `it_should_title_a_task`: `Title` on an untitled task with `InMemoryAppAgent::answering("Due dates for todos")` answers the task view with that title; the stored task equals the seeded one `with_title`, same `updated_at` and history; the agent was asked one prompt containing the description.
     - `it_should_skip_titling_if_the_task_has_a_title`: a titled task is answered as it is and the agent's `prompts()` is empty.
     - `it_should_fail_to_title_if_the_agent_fails`: `InMemoryAppAgent::failing("not logged in")` → `ApiError` with code `title-failed` and message "no title could be made: not logged in"; the stored task unchanged.
     - `it_should_fail_to_title_if_the_agent_answers_nothing`: answer `"\n  \n"` → code `title-failed`; the stored task unchanged.
     - `it_should_fail_to_title_if_the_task_is_missing`: code `not-found`; the agent not asked.
   - `crates/factory-core/src/views/task_view.rs`
     - `it_should_show_the_title_before_the_description`: the text of a titled task has `  title:        Due dates for todos` between the slug line and `  description:  …`; an untitled task has no `title:` line.
   - `crates/factory-server/src/http/tests.rs`
     - `it_should_title_an_added_task_soon_after`: with `InMemoryAppAgent::answering("Due dates for todos")`, `POST /projects/-/tasks` answers 200 with `title: None`; a `changed` event for the task follows; then `GET …/tasks/add-due-dates` shows the title with the add's `updated_at`.
     - `it_should_keep_an_added_task_untitled_if_the_agent_fails`: with a failing agent the add answers 200 as before; once the agent was asked, the stored task is `some_task()`.
     - `it_should_title_the_open_untitled_tasks_when_it_starts`: seeded untitled backlog, titled planning, untitled closed and untitled cancelled tasks; after start the agent was asked exactly once and the backlog task gets the title; the others are unchanged.
   - `apps/desktop/src/board/TaskCard.test.tsx`
     - `it("should show the task's title in place of its description")`: a seed task spread with `title: "Archive done todos"` renders a card button named "Archive done todos" and no button named by its description.
   - `apps/desktop/src/board/WaitingStrip.test.tsx`
     - `it("should show the title of a waiting task")`
   - `apps/desktop/src/task/TaskScreen.test.tsx`
     - `it("should head the task with its title and keep the description as tooltip")`: header text is the title, its `title` attribute the full description, and the side still shows the description.
   - `apps/desktop/src/dialogs/CancelDialog.test.tsx`
     - `it("should name the task by its title in the subtitle")`: "Archive done todos · in Backlog".
   - `apps/desktop/src/dialogs/CancelledDialog.test.tsx`
     - `it("should list a cancelled task by its title")`
2. Real adapters
   - `FileTaskRepository` (`crates/factory-core/src/infrastructure/repositories/file_task_repository.rs`)
     - `it_should_read_a_task_record_without_a_title`: a record written without `title` is read with `title: None`, and saving an untitled task writes no `title` key.
   - `ClaudeAppAgent` (`crates/factory-core/src/infrastructure/repositories/claude_app_agent.rs`, stand-in scripts as in `claude_agent_runner.rs`)
     - `it_should_ask_the_agent_with_no_tools_and_return_what_it_prints`: a script echoing its arguments → `--print`, the prompt, `--output-format`, `text`, `--model`, `sonnet`, `--permission-mode`, `dontAsk`, one per line.
     - `it_should_fail_if_the_agent_exits_with_an_error`: `echo broken >&2; exit 3` → error message containing "broken".
     - `it_should_fail_if_the_agent_runs_past_its_timeout`: `sleep 30` with a 50 ms timeout → error saying it ran past its time.
     - `it_should_fail_if_the_agent_cannot_be_started`: a missing command → error naming the command.
   - `mod claude_contract_tests` (same file, `#[ignore]`d, needs a logged-in `claude`)
     - `it_should_answer_with_a_short_title`: the real `claude` given the title prompt of a long description answers a line that `TaskTitle::new` accepts.
3. Below the entry point
   - `crates/factory-core/src/domain/task/task_title.rs`
     - `it_should_keep_the_first_non_empty_line_trimmed`
     - `it_should_strip_quotes_and_markdown_marks_from_the_ends`
     - `it_should_cut_the_title_to_ten_words`
     - `it_should_fail_if_title_is_empty`: `""`, blank lines, `"\"\""` and `"**"` → `ValidationError("task title must not be empty")`.
   - `apps/desktop/src/board/task-text.test.ts`
     - `it("should head a task with its title")`
     - `it("should head a task with its description if it has no title")`
4. End to end
   - `e2e-tests/tests/titles.spec.js`
     - `the board shows a task by the title the agent made`: `scriptTitle("Due dates and overdue filter")`, add a task with a three-sentence description through the New task dialog, the Backlog card's button reads "Due dates and overdue filter" without a reload; the task screen's side shows the full description.
