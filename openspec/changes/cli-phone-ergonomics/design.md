## Review

- The CLI becomes usable from a phone: `factory status 29` prints `#29 Phone CLI` / `planning · needs you · 18m` / `blocked: …` / open questions / last activity / `next: factory answer 29`, and `factory answer 29` walks each question in fzf; today it prints the whole task view, slug first, and answering needs `Q1=a` typed by hand.
- Short texts are rendered in the CLI crate from existing queries, not by changing core `Display` impls (`--json` and the desktop untouched); numbers resolve client-side from `GET /tasks` then archive pages, not through a new route (digits, `#` optional, since slugs start with a letter).
- fzf sits behind a `Picker` port found on the PATH, tested with the real `FzfPicker` over a fake `fzf` script, not a fake picker; interactive answering builds the same `Q1=a`/`F2=fix` arguments the argument path sends.
- `attach` reads the existing SSE log stream and the task's events in two threads merged through a channel, not polling; its transcript reader is a Rust port of `agent-transcript.ts`.
- Decided: Q1 `terminal_size` added to `[dependencies]` (width over SSH), not `COLUMNS`/80 nor no wrapping, and `chrono` moves to normal dependencies; Q2 short status lists only human next steps by number, `--full` all of them; Q3 fzf picking only where the task is the only required positional (`feedback`, `edit`, `route` keep a required task).
- New types and ports: `Console`, `Style`, `Tone`, `Picker`, `Choice`, `FzfPicker`, `Prompt`, `TerminalPrompt`, `TaskRef`, `Picked`, `StatusReport`, `StatusDetail`, `Doc`, `ShowView`, `Transcript`, `TranscriptLine`, `LogLine`, `LogLines`; `Transport::log_lines`; `TaskEvents` becomes `Send`.
- CLI changes: `list` open-only and `--all` = with ended (every-project listing dropped from the CLI), terse human verbs, new `show` and `attach`, `history`/`log --absolute`, hidden agent verbs; no HTTP API, storage or core view change. Out of scope: the Claude skill, cross-project inbox, stopping agents, new routes.
- Assumed: `list --json` follows the open-only default; Esc exits 130 with `cancelled` on stderr; `attach --json` prints raw log lines; `remove` keeps its one-line text; `attach` on a task with no log says so and exits 0.
- Risks: large PR (seven areas); fzf flags vary across versions (only `--header`, `--with-nth`, `--delimiter`, `--no-sort`); a dropped SSE stream ends `attach` with an error.
- Decided while building: `list::row_lines` takes the `Style` and clock instead of the `Console` (the picker lays rows out without a console); `Style::wrap_after` keeps a fixed prefix in front of wrapped text; `attach` prints the header only while an agent runs; the spec delta in this change is merged into `openspec/specs/cli` when the change is archived.
- Revised after verification (F3, F4, F27, human: "the decisions we made are the final, change the spec if needed"): the specs follow the built code, not the reverse: the waiting label of a blocked task counts from its last change (`updated_at`), not from its phase start (that would need the timeline per row of `list`); `status --full` prints the description once, under `description:`, not the head too; the delta now also modifies `cli` "Question and finding verbs", "Verbs that need no repository", "Run" and `task-lifecycle` "List tasks", "List text form", "Lists leave archived tasks out", and removes `task-lifecycle` "List every project". The added tests pin these scenarios and are expected to pass at once.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: CLI types for the phone
---
classDiagram
    class Console { picker; prompt; clock; style }
    class Style { width; colour }
    class Tone
    class Picker { <<port>> }
    class FzfPicker
    class Prompt { <<port>> }
    class TerminalPrompt
    class Transport { <<port>> log_lines() }
    class HttpTransport
    class Client
    class TaskRef
    class StatusReport
    class Doc
    class Transcript
    Console --> Style
    Style --> Tone
    Console --> Picker
    Console --> Prompt
    FzfPicker ..|> Picker
    TerminalPrompt ..|> Prompt
    HttpTransport ..|> Transport
    Client --> Transport
    TaskRef --> Client
    StatusReport --> Client
    class Console:::new
    class Style:::new
    class Tone:::new
    class Picker:::new
    class FzfPicker:::new
    class Prompt:::new
    class TerminalPrompt:::new
    class TaskRef:::new
    class StatusReport:::new
    class Doc:::new
    class Transcript:::new
    class Transport:::changed
    class HttpTransport:::changed
    class Client:::changed
    classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
    classDef changed fill:#fff1c2,stroke:#b58900,color:#000
    classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
```

## Types & Signatures

```rust
// crates/factory-cli/src/cli/console.rs
/// What human output and interaction need: built once in main.rs.
pub struct Console {
    /// None off a terminal, with --json, or when fzf is not on the PATH.
    pub picker: Option<Box<dyn Picker>>,
    pub prompt: Box<dyn Prompt>,
    pub clock: Arc<dyn Clock>,
    pub style: Style,
}

impl Console {
    /// stdin/stdout terminals, --json, PATH, NO_COLOR, terminal width.
    pub fn of_terminal(json: bool) -> Self;
}
```

```rust
// crates/factory-cli/src/cli/style.rs
pub enum Tone {
    NeedsYou,
    Running,
    Failure,
}

pub struct Style {
    width: usize,
    colour: bool,
}

impl Style {
    pub fn new(width: usize, colour: bool) -> Self;
    /// `from_terminal` with stdout's facts: IsTerminal, NO_COLOR, terminal_size.
    pub fn of_stdout() -> Self;
    /// Width `columns` else 80; colour only on a terminal with NO_COLOR unset or empty.
    pub fn from_terminal(is_terminal: bool, no_color: Option<OsString>, columns: Option<u16>) -> Self;
    pub fn width(&self) -> usize;
    pub fn paint(&self, tone: Tone, text: &str) -> String;
    /// `text` cut with `…` to the width left after `used` columns.
    pub fn cut(&self, used: usize, text: &str) -> String;
    /// `text` wrapped at the width, continuation lines indented by `indent`.
    pub fn wrap(&self, indent: usize, text: &str) -> Vec<String>;
}
```

```rust
// crates/factory-cli/src/cli/relative_time.rs
/// `just now`, `18m ago`, `3h ago`, `yesterday`, `4d ago`, `Dec 2`.
pub fn ago(at: DateTime<Utc>, clock: &dyn Clock) -> String;
/// `<1m`, `18m`, `3h`, `2d`.
pub fn span(seconds: i64) -> String;
```

```rust
// crates/factory-cli/src/cli/waiting_label.rs
/// `needs you · 18m`, `agent · 4m`, `queued`, `on PR`, `-`, with its tone.
pub fn waiting_label(task: &TaskView, clock: &dyn Clock) -> (String, Option<Tone>);
```

```rust
// crates/factory-cli/src/cli/fzf_picker.rs
pub struct Choice {
    pub key: String,
    pub label: String,
}

pub trait Picker {
    /// The key of the choice picked; None when the human cancelled (Esc).
    fn pick(&self, header: &str, choices: &[Choice]) -> anyhow::Result<Option<String>>;
}

pub struct FzfPicker {
    program: PathBuf,
}

impl FzfPicker {
    pub fn new(program: PathBuf) -> Self;
    /// `fzf` in one of the directories of `path`, a PATH value.
    pub fn find(path: &OsStr) -> Option<Self>;
}
```

```rust
// crates/factory-cli/src/cli/terminal_prompt.rs
pub trait Prompt {
    /// The line typed after `question` (written on stderr); None when input ends.
    fn ask(&self, question: &str) -> anyhow::Result<Option<String>>;
}

pub struct TerminalPrompt;

#[cfg(test)]
pub struct ScriptedPrompt {
    lines: Mutex<VecDeque<String>>,
}
```

```rust
// crates/factory-cli/src/cli/task_ref.rs
pub enum TaskRef {
    Slug(String),
    Number(u32),
}

pub enum Picked<T> {
    Chosen(T),
    Cancelled,
    /// No picker: main.rs turns it into clap's missing-argument usage error.
    NoPicker,
}

impl TaskRef {
    pub fn parse(given: &str) -> Self;
}

/// The slug of a number (task list, then archive pages); a slug as given.
pub fn slug_of(client: &Client, given: &str) -> Result<String, CliError>;
/// `given` resolved, or the open task picked with fzf when it is None.
pub fn pick_or_resolve(
    client: &Client,
    console: &Console,
    given: Option<String>,
) -> Result<Picked<String>, CliError>;
```

```rust
// crates/factory-cli/src/cli/transport.rs
pub type TaskEvents = Box<dyn Iterator<Item = Result<Event, CliError>> + Send>;
pub type LogLines = Box<dyn Iterator<Item = Result<LogLine, CliError>> + Send>;

pub enum LogLine {
    Line(String),
    End,
}

pub trait Transport {
    // … existing methods …
    /// `GET …/logs?follow=true&tail=<tail>`: the followed log's lines, then End.
    fn log_lines(&self, project: &ProjectSelector, task: &str, tail: usize)
        -> Result<LogLines, CliError>;
}
```

```rust
// crates/factory-cli/src/cli/client.rs
impl Client {
    pub fn log_lines(&self, task: &str, tail: usize) -> Result<LogLines, CliError>;
}
```

```rust
// crates/factory-cli/src/cli/list.rs
/// Open tasks only, unless `ended`.
pub fn run(client: &Client, waiting: bool, ended: bool) -> Result<TaskListView, CliError>;
pub fn rows(list: &TaskListView, console: &Console) -> String;
// run_all is removed.
```

```rust
// crates/factory-cli/src/cli/status.rs
pub struct StatusDetail {
    pub full: bool,
    pub cost: bool,
}

pub struct StatusReport {
    pub task: TaskView,
    pub questions: Vec<QuestionView>,
    pub findings: Vec<FindingView>,
    pub timeline: TimelineView,
}

pub fn run(client: &Client, task: String) -> Result<TaskView, CliError>; // unchanged, for --json
pub fn report(client: &Client, task: String) -> Result<StatusReport, CliError>;
pub fn text(report: &StatusReport, detail: StatusDetail, console: &Console) -> String;
```

```rust
// crates/factory-cli/src/cli/outcome_line.rs
/// `#29 plan approved · building · queued` (+ `  blocked: …`).
pub fn outcome_line(event: &str, task: &TaskView, console: &Console) -> String;
```

```rust
// crates/factory-cli/src/cli/answer.rs
/// Asks every open question and undecided finding, then a comment: the
/// arguments `run` takes (`Q1=a`, `F2=fix`, comment). None when cancelled.
pub fn ask(client: &Client, console: &Console, task: &str) -> Result<Option<Vec<String>>, CliError>;
/// `#29 answered Q1, Q2 · planning resumes` / `· still blocked: <reason>`.
pub fn text(task: &TaskView, said: &[String], console: &Console) -> String;
```

```rust
// crates/factory-cli/src/cli/show.rs
pub enum Doc {
    Request,
    Proposal,
    Design,
    Specs,
    Tasks,
    Questions,
    Findings,
    Pr,
}

pub struct ShowView {
    pub task: String,
    pub doc: String,
    pub markdown: String,
}

impl Doc {
    pub fn parse(name: &str) -> Result<Self, CliError>;
}

/// The documents the task has, in the order above.
pub fn available(client: &Client, task: &str) -> Result<Vec<Doc>, CliError>;
pub fn run(client: &Client, task: String, doc: Doc) -> Result<ShowView, CliError>;
```

```rust
// crates/factory-cli/src/cli/transcript.rs
pub enum TranscriptLine {
    Said(String),
    Tool { name: String, summary: String },
    Failed(String),
    Ended(String),
    Raw(String),
}

pub struct Transcript {
    /// Tool names by tool_use id, to name a failing result.
    tools: HashMap<String, String>,
}

impl Transcript {
    pub fn new() -> Self;
    pub fn read(self, line: &str) -> (Self, Vec<TranscriptLine>);
}
```

```rust
// crates/factory-cli/src/cli/attach.rs
/// Follows the task's session log and events until the log ends.
pub fn run(client: &Client, console: &Console, task: String, json: bool, out: &mut dyn Write)
    -> Result<(), CliError>;
```

```rust
// crates/factory-cli/src/cli/history.rs and crates/factory-cli/src/cli/log.rs
pub fn text(view: &HistoryView, console: &Console) -> String;  // history.rs
pub fn text(view: &TimelineView, console: &Console) -> String; // log.rs
```

## Call Stack

Resolving a task argument (every verb with a task):
- `main::execute` → `task_ref::pick_or_resolve(&client, &console, task)`
  - `Some(given)` → `slug_of(client, given)` → `TaskRef::parse(given)`; `Number(n)` → `client.query(Query::List { waiting: false })`, then `client.query(Query::Archive { offset, limit: Some(200), .. })` page by page until found or `!more` → `Picked::Chosen(slug)` or `not-found`.
  - `None` + `console.picker` → `client.query(Query::List { waiting: false })` → open tasks → `list` row per task as `Choice { key: slug, label }` → `picker.pick("", choices)` → `Chosen` / `Cancelled`.
  - `None` + no picker → `NoPicker` → `Cli::command().error(MissingRequiredArgument, …).exit()` (exit 2).
- `Cancelled` → stderr `cancelled`, exit 130.

Short status:
- `main` → `status::report(client, slug)` → `Query::Status`, `Query::Timeline`, and only when counts > 0 `Query::QuestionList { open: true }`, `Query::FindingList { markdown: false }` → `status::text(report, detail, console)` (uses `waiting_label`, `relative_time::ago`, `style.wrap`). `--json` → `status::run` as today.

Interactive answer:
- `main` (no answers, no images, picker present) → `answer::ask(client, console, slug)` → `Query::QuestionList { open: true }` → per question `picker.pick(header, choices)` (+ `prompt.ask` on `own`) → `Query::FindingList` → per needs-decision finding `picker.pick` → `prompt.ask("comment (enter for none): ")` → `Some(said)` → `answer::run(client, slug, said, vec![])` → `answer::text(task, said, console)`.

Show:
- `main` → `Doc::parse(doc)` or, with no doc, `show::available` + `picker.pick` → `show::run(client, slug, doc)` → `Query::Status` (request, pr url) / `Query::Plan` (proposal, design, tasks, specs) / `Query::QuestionList` / `Query::FindingList { markdown: true }` / `Query::Comments` → `ShowView`.

Attach:
- `main` → `attach::run(client, console, slug, json, stdout)` → `Query::Status` (header) → `client.events(slug)` and `client.log_lines(slug, 20)`, each drained in its own thread into one `mpsc` channel → per `LogLine::Line` `Transcript::read` → rendered line cut to width; per event `Query::Status` and `→ …` line when phase or label changed; `LogLine::End` → `Query::Status` → end line. `log-not-found` from `log_lines` → `no agent has worked on #n yet`.
- `HttpTransport::log_lines` → `GET …/logs?follow=true&tail=20` → SSE `data:` lines → `LogLine::Line`, `event: end` → `LogLine::End`.

## Test Plan

### 1. Through the entry point

Tests in `crates/factory-cli/src/cli/<command>.rs`, in-process (`test_support::client`), with a test `Console` (width 60, no colour, `FixedClock`) and, for picking, the real `FzfPicker` over a fake `fzf` script that picks scripted keys (`test_support::fake_fzf`).

Task numbers (`task_ref.rs`)
- `it_should_resolve_a_task_by_number`: `29` and `#29` give the slug of task 29.
- `it_should_resolve_an_archived_task_by_number`: a task closed 2 weeks ago is found in the archive.
- `it_should_pass_a_slug_as_given`: a slug resolves to itself with no task on record.
- `it_should_fail_to_resolve_an_unknown_number`: `not-found` `no task #99 in this project`.

Picking the task (`task_ref.rs`)
- `it_should_pick_an_open_task_with_fzf`: fake fzf sees the open tasks as list rows and the picked slug is returned.
- `it_should_offer_only_open_tasks`: a closed task is not among the choices.
- `it_should_cancel_if_the_pick_is_escaped`: `Picked::Cancelled`.
- `it_should_say_there_is_no_picker_off_a_terminal`: `Picked::NoPicker` with `picker: None`.
- `it_should_fail_to_pick_if_no_task_is_open`: `not-found` `no open task to pick`.

List (`list.rs`)
- `it_should_list_open_tasks_as_short_rows`: whole text with `needs you · 18m`, `agent · 4m`, padding, titles.
- `it_should_leave_ended_tasks_out_unless_asked`: `run(.., false, false)` vs `run(.., false, true)` task lists.
- `it_should_label_who_each_task_waits_on`: queued, on PR, `-`, and the slug for an untitled task.
- `it_should_cut_a_long_title_to_the_width`: row ends in `…` at 60 columns.
- `it_should_count_a_blocked_span_from_the_last_change` (`waiting_label.rs`): blocked task, `phase_clock.since` null, entered planning 26h ago, `updated_at` 1h ago → `needs you · 1h`.
- `it_should_list_nothing_if_there_are_no_tasks` / `it_should_say_nothing_is_waiting_if_no_task_waits_on_a_human`: existing, kept.

Short status (`status.rs`)
- `it_should_show_a_blocked_task_in_short`: whole text: header, phase line, blocked, description head, `open:`, `activity:`, `next:`.
- `it_should_show_only_the_first_lines_of_the_description`: 3 lines then `…`.
- `it_should_show_the_last_five_activity_entries`: 7 timeline entries → last 5, relative times padded.
- `it_should_list_only_human_next_steps_by_number`: ready-to-build → `factory build 29`, `factory feedback 29 "<text>"`.
- `it_should_offer_attach_while_an_agent_runs`: run lock held → `factory attach 29`, no `report`.
- `it_should_wrap_a_long_blocked_reason`: second line indented 9 at width 60.

Status details (`status.rs`)
- `it_should_show_paths_and_every_next_step_with_full`.
- `it_should_print_the_whole_description_once_with_full`: whole text with `--full`: no description head after the `blocked:` line, the description only under `description:`.
- `it_should_show_cost_per_phase`: sessions in two phases → per-phase lines and total.
- Existing `it_should_show_a_task_with_its_next_steps` … `it_should_show_where_the_plan_is_if_the_project_says_where_plans_go`: kept on `run` (JSON view unchanged).

Interactive answer (`answer.rs`)
- `it_should_answer_every_question_with_its_recommendation`: fake fzf picks first entries → `Q1=a`, `Q2=<rec>`; the header has the question and `why:`; task resumes.
- `it_should_answer_a_question_in_own_words`: `own` + `ScriptedPrompt` text.
- `it_should_decide_findings_interactively`: F2 → `fix`.
- `it_should_send_the_comment_typed_last`.
- `it_should_send_nothing_if_cancelled`: Esc on Q2 → None, task still blocked.
- Existing argument tests (`it_should_answer_questions_by_id_and_resume_the_task` …): kept unchanged.

Terse output (`outcome_line.rs`, `answer.rs`, verb files)
- `it_should_say_what_a_move_did_in_one_line`: build → `#29 plan approved · building · queued`.
- `it_should_add_the_blocked_reason_on_a_second_line`.
- `it_should_say_the_task_resumes_after_an_answer`: `#29 answered Q1, Q2 · planning resumes`.
- `it_should_say_the_task_is_still_blocked_after_a_partial_answer`.
- `it_should_name_a_task_without_number_by_slug`.
- `it_should_say_a_run_started_in_one_line`: `run 29` on a task in review whose PR was merged → `#29 agent started · closed · -`.

Show (`show.rs`)
- `it_should_show_the_request`.
- `it_should_show_a_plan_file`: proposal, design, tasks as stored.
- `it_should_show_every_spec_under_its_path`.
- `it_should_show_the_questions_as_markdown`.
- `it_should_show_the_findings_report`.
- `it_should_show_the_pull_request_and_its_comments`.
- `it_should_list_only_the_documents_the_task_has`.
- `it_should_fail_to_show_a_document_the_task_does_not_have` / `it_should_fail_to_show_an_unknown_document`.

Attach (`attach.rs`, through a real server: `test_support::serve` with an `InMemoryAgentRunner` script writing stream-json to its session log)
- `it_should_follow_the_agent_until_its_session_ends`: header, `Bash: cargo test`, `session ended · …`, `session over · #n now planning · needs you · <1m`.
- `it_should_print_when_the_task_moves_while_attached`: script reports needs-human over HTTP after the test sees the tool line → `→ planning · needs you · <1m`.
- `it_should_show_the_last_session_if_no_agent_runs`: ended log → its lines then `no agent runs #n now · …`.
- `it_should_say_no_agent_has_worked_on_the_task`: no log → one line.
- `it_should_print_raw_lines_as_json`.

Relative times and history/log (`history.rs`, `log.rs`)
- `it_should_show_history_with_relative_times`.
- `it_should_show_the_log_with_relative_times`.
- Existing `it_should_show_everything_that_happened_to_a_task`: kept (absolute view).

Help (`mod.rs`)
- `it_should_hide_agent_verbs_from_the_top_level_help`: `Cli::command().render_help()` lists no `report`, `gate`, `advance`, `instructions`, `comment`; `question`/`finding` help list no `add`/`fixed`.
- `it_should_keep_every_verb_summary_short`: every visible subcommand's `about` ≤ 45 chars, one line.

### 2. Real adapters

FzfPicker (`fzf_picker.rs`, against a fake `fzf` script in a temp dir)
- `it_should_find_fzf_on_the_path` / `it_should_find_nothing_if_fzf_is_missing`.
- `it_should_return_the_key_of_the_line_picked`: the script receives `<key>\t<label>` lines and `--header`.
- `it_should_return_none_if_fzf_is_cancelled`: exit 130 → `None`.

HttpTransport (`http_transport.rs`, against a real server)
- `it_should_read_a_followed_log_until_its_end`: ended log with 3 lines and `tail` 2 → 2 `Line`s then `End`.
- `it_should_fail_to_follow_a_task_with_no_log`: `log-not-found`.

### 3. Below the entry point

- `transcript.rs` (supports Attach): `it_should_read_the_first_line_of_assistant_text`, `it_should_summarise_each_known_tool`, `it_should_summarise_an_unknown_tool_by_its_input`, `it_should_print_only_failed_results`, `it_should_summarise_the_session_end`, `it_should_keep_a_line_that_is_not_json`, `it_should_skip_other_messages`.
- `relative_time.rs` (supports Relative times): `it_should_say_minutes_and_hours_ago`, `it_should_say_yesterday`, `it_should_say_days_ago_within_a_week`, `it_should_give_the_date_after_a_week`, `it_should_give_short_spans`.
- `style.rs` (supports Width and Colour): `it_should_wrap_with_a_hanging_indent`, `it_should_cut_with_an_ellipsis`, `it_should_paint_each_tone`, `it_should_colour_only_a_terminal_without_no_color`, `it_should_fall_back_to_80_columns`.

### 4. End to end

Process tests (real `factory` binary against a real `factory serve`), `crates/factory-cli/tests/`:
- `exit_codes.rs` `it_should_fail_without_a_task_off_a_terminal_as_a_usage_error`: `factory status` piped → exit 2.
- `exit_codes.rs` `it_should_fail_to_list_archived_with_all_as_a_usage_error`: existing, kept (`--all` now means with ended tasks), still exit 2.
- `phone_flows.rs` `it_should_list_show_status_and_answer_a_task_by_number`: `list`, `status 1`, `show 1 request`, `answer 1 Q1=a` print the short texts.
- `phone_flows.rs` `it_should_hide_agent_verbs_from_help`: `factory --help` / `factory report --help`.
- `outside_a_repository.rs` `it_should_fail_to_list_with_all_outside_a_repository`: `factory --json list --all` outside a repository → `not-in-repository`, exit 1.
- `exit_codes.rs` `it_should_list_a_named_projects_tasks_with_all`: `factory list --all --project <name>` from outside its repository → exit 0, its rows.
- `exit_codes.rs` `it_should_fail_to_list_questions_without_a_task_off_a_terminal_as_a_usage_error`: `factory question list --open` piped → exit 2.
