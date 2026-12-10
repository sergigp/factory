## MODIFIED Requirements

### Requirement: Task and project verbs
The binary SHALL be named `factory` and SHALL accept these verbs: `init [--repository <PATH>]`, `projects`, `config`, `add <DESCRIPTION> [--slug <SLUG>] [--image <PATH>]...`, `edit <TASK> <DESCRIPTION>`, `list [--waiting] [--all] [--archived [--offset <N>] [--limit <N>]]`, `status [TASK] [--full] [--cost] [--all]`, `show [TASK] [DOC]`, `attach [TASK]`, `history|log [TASK] [--absolute]`, `plan|build|close|remove|approve|comments [TASK]`, `instructions|gate|advance <TASK>`, `feedback <TASK> <TEXT> [--image <PATH>]...`, `report <TASK> <OUTCOME> [--reason <REASON>] [--complexity <LEVEL> --complexity-reason <TEXT> [--deploy-steps] [--manual-rollback]]`, `route <TASK> <ROUTE> [--reason <REASON>]`, `cancel [TASK] [--force]`, `answer [TASK] [ANSWERS]... [--image <PATH>]...`, `run [TASK] [--follow]` and `scheduler status|pause|resume`. Every `<TASK>` and `[TASK]` SHALL accept the task's number or its slug (see "Task numbers as task arguments"); a `[TASK]` left out is picked as "Picking the task" says.

#### Scenario: Help and version
- **WHEN** the user runs `factory --help`, `factory <verb> --help` or `factory --version`
- **THEN** the help or `factory <version>` (e.g. `factory 0.1.0`) is printed and the exit status is 0

#### Scenario: Outcome validated by the server
- **WHEN** the user runs `factory report t finished`
- **THEN** the outcome `finished` is sent as typed and the server's refusal is reported (outcomes are `done`, `plan-gap`, `needs-human`; see `phase-gates`)

#### Scenario: Complexity validated by the server
- **WHEN** the user runs `factory report t done --complexity huge --complexity-reason "x"`
- **THEN** `huge` is sent as typed and the server's `invalid-input` refusal is reported

#### Scenario: Route validated by the server
- **WHEN** the user runs `factory route t sometimes`
- **THEN** it fails with code `invalid-input` and message `unknown route 'sometimes'; expected one of: auto, human`

#### Scenario: Follow needs a task
- **WHEN** the user runs `factory run --follow`
- **THEN** it fails as a usage error because `<TASK>` is required

#### Scenario: Log of a task
- **WHEN** the user runs `factory log add-due-dates --absolute`
- **THEN** the task's timeline is printed in its text form (see `task-timeline`), or as its JSON view with `--json`

#### Scenario: Edit needs a description
- **WHEN** the user runs `factory edit add-due-dates`
- **THEN** it fails as a usage error because `<DESCRIPTION>` is required

#### Scenario: Edit prints the task
- **WHEN** the user runs `factory edit add-due-dates "Add due dates and an overdue filter"` on backlog task number 4
- **THEN** stdout is `#4 description edited · backlog · needs you · <1m`, or the task view as JSON with `--json` (see `task-lifecycle`)

### Requirement: Success output
On success a verb SHALL print its result on stdout and nothing on stderr (except `run --follow` progress, the prompts of an interactive `answer`, and the note of `run`/`scheduler resume` on a project that stays paused, see "Resuming one project while everything is paused"). Without `--json` it SHALL print the human-readable text; with `--json` the result as indented, multi-line JSON and a newline, with the fields the HTTP API returns for it (see `http-api`).

#### Scenario: JSON success
- **WHEN** the user runs `factory init --json` in an initialised repository
- **THEN** stdout is an indented JSON object with `created: false`, `base_branch` and `config_file`, and the exit status is 0

#### Scenario: Lists as arrays
- **WHEN** the user runs `factory list --json`, `factory list --all --json` or `factory projects --json`
- **THEN** stdout is a JSON array (of the open tasks, of the open and recently ended tasks, of `{ "name", "repository", "readiness" }`)

#### Scenario: JSON of a terse verb
- **WHEN** the user runs `factory build 29 --json`
- **THEN** stdout is the whole task view as JSON, as before this change

### Requirement: Task view text
The full task view text (printed by `report` and at the end of `run --follow`) SHALL be a line `<slug>  [<phase>]` followed by indented lines with labels padded to 14 characters, each only when it has a value, ending with `waits on:` and one `next:` line per legal command.

#### Scenario: New task
- **WHEN** the full view is printed for a task just added with `Add due dates to todos`
- **THEN** it is `add-due-dates-todos  [backlog]`, `  description:  Add due dates to todos`, `  waits on:     human`, `  next:         factory plan add-due-dates-todos`

#### Scenario: Optional lines in order
- **WHEN** a task has values for them
- **THEN** `title:` comes before `description:`, and after `description:` come `note:`, `comment:`, `blocked:`, `reported:`, `failed gates: <n> (a human is needed at <cap+1>)`, `failed on:`, `pull request:`, `worktree:`, `branch:`, `task files:`, one `attachment:` line per attachment, `plan:`, `playbook:` (or `playbook:     none, the phase cannot run: <problem>`), `waits on:`, `agent:        running`, `problem:`, then the `next:` lines

#### Scenario: Titled task
- **WHEN** the full view is printed for a task titled "Due dates for todos"
- **THEN** the line after `add-due-dates-todos  [<phase>]` is `  title:        Due dates for todos`, followed by `  description:  <description>`

#### Scenario: Attachments in the status
- **WHEN** an agent runs `factory report add-due-dates needs-human --reason "x"` on a task with `01-screenshot.png`
- **THEN** after `  task files:   <task dir>` comes `  attachment:   <task dir>/attachments/01-screenshot.png`

### Requirement: List text
`list` SHALL print one row per task: `#<number>` (the slug when the task has no number) padded to the widest, two spaces, the phase padded to the longest shown, two spaces, the waiting label (see "Waiting label") padded to the longest shown, two spaces, then the title (the slug when untitled) cut with `…` to fit the width (see "Width and wrapping"). Without `--all` only open tasks (neither closed nor cancelled) are listed, in text and in JSON; `--all` adds the tasks ended in the last 7 days.

#### Scenario: Default rows
- **WHEN** a project has task 29 "Phone CLI" in planning, blocked since 18 minutes, task 30 "Due dates" in building with an agent started 4 minutes ago, and task 27 "Old work" closed yesterday
- **THEN** `factory list` prints `#29  planning  needs you · 18m  Phone CLI` and `#30  building  agent · 4m       Due dates`, and no row for task 27

#### Scenario: Ended tasks with --all
- **WHEN** the same project is listed with `factory list --all`
- **THEN** a row `#27  closed    -                Old work` is printed too

#### Scenario: Empty lists
- **WHEN** a project has no open task
- **THEN** `list` prints `no tasks; add one with \`factory add "<description>"\`` and `list --waiting` prints `no task is waiting on you`

#### Scenario: Unreadable project in --all
- **WHEN** the user runs `factory list --all` and another project's tasks cannot be read
- **THEN** only this project's tasks are listed, with no heading: other projects are not read

#### Scenario: No projects
- **WHEN** the factory has no project
- **THEN** `projects` prints `no projects; run \`factory init\` inside a repository`

#### Scenario: Every project is no longer a list flag
- **WHEN** the user runs `factory list --all` outside any repository without `--project`
- **THEN** it fails as `list` does outside a repository (see "Project from the working directory"); `GET /tasks` of the HTTP API is unchanged

### Requirement: Scheduler, history and project text
`scheduler` verbs SHALL print `scheduler:  paused|running|running, paused for <names>`, then, while the scheduler waits for the usage limit, `limit:      the Claude usage limit was reached; agents start again at <usage_limit_resets_at>`, then `agents:     <n> at work, <max> at once`, then `  running:  <project>/<task>` per agent and `  waiting:  <project>/<task>` per queued task, suffixed `  not started: <problem>` or `  paused`. `history` SHALL print one line per entry, oldest first, starting with its relative time (see "Relative times"), or with its absolute stamp under `--absolute`; `log` likewise. `projects` SHALL print `<name>  <repository>` per project, names padded to the longest.

#### Scenario: History line
- **WHEN** the user runs `factory history t --absolute` on a task just added
- **THEN** stdout is one line like `2026-12-02 08:15:11  [backlog]  created`, with `[<from>] -> [<to>]` for a move and `: <note>` appended when the entry has a note

#### Scenario: Relative history line
- **WHEN** the user runs `factory history t` on a task added 5 minutes ago
- **THEN** stdout is `5m ago  [backlog]  created`

#### Scenario: Relative log line
- **WHEN** the user runs `factory log t` and a gate failed 2 hours ago in building
- **THEN** its line is `2h ago  [building]  gate failed`, followed by its checks as `task-timeline` says

#### Scenario: Scheduler paused
- **WHEN** the scheduler is paused and nothing runs, with 3 agents allowed
- **THEN** stdout is `scheduler:  paused` and `agents:     0 at work, 3 at once`

#### Scenario: Scheduler waiting for the usage limit
- **WHEN** the scheduler runs, waits for the usage limit until 2026-12-04T19:30:00Z and nothing runs, with 3 agents allowed
- **THEN** stdout is `scheduler:  running`, `limit:      the Claude usage limit was reached; agents start again at 2026-12-04T19:30:00Z` and `agents:     0 at work, 3 at once`

### Requirement: Agent line of the task view text
In the full task view text, the `agent:` line SHALL read `running since <agent_started_at>` while an agent runs the task and its start is known, and `running` when it is not known.

#### Scenario: Agent at work
- **WHEN** an agent started on a task at 2026-12-03T18:02:00Z, still runs it, and reports with `factory report <task> needs-human --reason "x"`
- **THEN** the printed view shows `  agent:        running since 2026-12-03T18:02:00+00:00`

### Requirement: Images on add, answer and feedback
`--image <PATH>`, repeatable, SHALL attach each image to the task (see `task-attachments`), in the order given, its media type taken from the file's extension (`.png`, `.jpg`, `.jpeg`, `.gif`, `.webp`, any case) and its given name from the file name. Every image SHALL be read and checked before anything is sent, so a bad image changes nothing. `add` SHALL attach after adding the task; `answer` and `feedback` SHALL attach before their move. What is printed is the verb's usual one-line text (see "Terse output of human verbs").

#### Scenario: Add with a screenshot
- **WHEN** the user runs `factory add "Fix the overflowing list" --image ~/shots/bug.png`
- **THEN** the task is added, `bug.png` is attached as `01-bug.png`, and the add line is printed

#### Scenario: Answer and feedback with images
- **WHEN** the user runs `factory answer add-due-dates Q1=b --image mockup.jpg` on a blocked task, or `factory feedback add-due-dates "match this" --image mockup.jpg` on a task in `ready-to-build`
- **THEN** `mockup.jpg` is attached, then the task is answered or sent back, and its line is printed

#### Scenario: Not an image
- **WHEN** the user runs `factory add "Fix it" --image notes.txt`
- **THEN** it fails with `invalid-input` "'notes.txt' is not a PNG, JPEG, GIF or WebP image" and no task is added

#### Scenario: Image that cannot be read
- **WHEN** the user runs `factory add "Fix it" --image missing.png` and there is no such file
- **THEN** it fails with `invalid-input` "could not read the image 'missing.png': <reason>" and no task is added

#### Scenario: Image too large
- **WHEN** the user runs `factory feedback add-due-dates "see this" --image huge.png` and the file has more than 10 MiB
- **THEN** it fails with `invalid-input` "an image must be at most 10 MiB, not <n> bytes" and the task stays in `ready-to-build`

### Requirement: Route and approve text
`route` and `approve` SHALL print their one-line text (see "Terse output of human verbs"), or the task view as JSON with `--json`. `comments` SHALL print the comments as `pull-request-review` says.

#### Scenario: Route printed
- **WHEN** the user runs `factory route 29 human` on task 29 in review
- **THEN** stdout is `#29 route human · review · on PR`

### Requirement: Question and finding verbs
The command line SHALL accept `question add <TASK> --question <Q> [--context <C>] [--option <O>]... --recommendation <R>`, `question list [TASK] [--open]`, `finding add <TASK> --severity <S> --category <C> --location <L> --summary <S> --status <S> [--risk <R>] [--recommendation <R>]`, `finding fixed <TASK> <ID>...`, `finding list [TASK] [--markdown]` and `comment <TASK> <COMMENT_ID> <OUTCOME> --note <NOTE> [--reply <TEXT>] [--finding <ID>] [--question <ID>]`, sending every value as typed for the server to validate (see `questions`, `findings`, `pull-request-review`). The `[TASK]` of `question list` and `finding list` left out is picked as "Picking the task" says; the `<TASK>` of the other verbs is always required.

#### Scenario: Options in order
- **WHEN** an agent runs `factory question add t --question "Where?" --option "In the file" --option "In a table" --recommendation a`
- **THEN** the server receives the two options in that order, lettered `a` and `b`

#### Scenario: Finding fixed without ids
- **WHEN** the user runs `factory finding fixed add-due-dates`
- **THEN** it fails as a usage error

#### Scenario: Comment needs a note
- **WHEN** the user runs `factory comment add-due-dates r12 done`
- **THEN** it fails as a usage error because `--note` is required

#### Scenario: Comment prints the comment
- **WHEN** an agent records `done` for `r12` with note `renamed`
- **THEN** it prints `r12  done: renamed`, or the comment as JSON with `--json`

#### Scenario: Question list without a task off a terminal
- **WHEN** a script runs `factory question list --open` with stdout piped
- **THEN** it fails as a usage error because `<TASK>` is required

### Requirement: Verbs that need no repository
`projects`, `scheduler status|pause|resume`, `run` without a task and `init --repository <PATH>` SHALL work from any directory. `list`, with or without `--all`, is project-scoped: it needs the repository's project or `--project`.

#### Scenario: Projects outside a repository
- **WHEN** the user runs `factory projects --json` outside any repository on a server with no project
- **THEN** stdout is `[]` and the exit status is 0

#### Scenario: All with project
- **WHEN** the user runs `factory list --all --project todo-cli`
- **THEN** the open and recently ended tasks of `todo-cli` are listed and the exit status is 0

### Requirement: Run
`run <TASK>` SHALL ask the server to drive the task now and, once its run holds it, print the terse line of the task (see "Terse output of human verbs"), or the task view with `--json`: to start its agent, or, for a task in `review` or `merging`, to watch its pull request at once whatever `[review] poll_secs` says (see `pull-request-review`). `run` without a task SHALL resume the scheduler as `scheduler resume` does (only the project named with `--project`, or every project without it) and print the scheduler view. Its help SHALL say that with `--project` only that project is resumed.

#### Scenario: Nothing to run
- **WHEN** the user runs `factory run t` on a task in ready-to-build
- **THEN** it fails with code `no-agent-works` and message `no agent works in ready-to-build: there is nothing to run`

#### Scenario: Watch now
- **WHEN** the user runs `factory run 29` on a task in review whose pull request was just merged on GitHub
- **THEN** stdout is `#29 agent started · closed · -`, and with `--json` the task is printed `closed`, with `merged outside` in its history

#### Scenario: Resume
- **WHEN** the user runs `factory run` while the scheduler is paused for every project
- **THEN** the scheduler is resumed and its view is printed with `paused: false`

#### Scenario: Help names the project scope
- **WHEN** the user runs `factory run --help`
- **THEN** the help says that without a task it resumes the scheduler, for the project named with `--project` only when one is named

## ADDED Requirements

### Requirement: Task numbers as task arguments
A task argument that is digits, optionally after `#` (`29`, `#29`), SHALL name the project's task with that number; any other argument is a slug, sent as typed. The number SHALL be looked up among the project's open and recently ended tasks, then in its archive. No task with that number SHALL fail with `not-found` and message `no task #<n> in this project`, before anything is sent.

#### Scenario: By number
- **WHEN** task `add-due-dates` has number 29 and the user runs `factory status 29` or `factory status '#29'`
- **THEN** it shows `add-due-dates` as `factory status add-due-dates` would

#### Scenario: Archived task by number
- **WHEN** task 3 was closed two weeks ago and the user runs `factory show 3 request`
- **THEN** its description is printed

#### Scenario: Unknown number
- **WHEN** no task has number 99 and the user runs `factory build 99`
- **THEN** it fails with `not-found` `no task #99 in this project` and no command reaches the server

#### Scenario: Agents keep slugs
- **WHEN** an agent runs `factory report add-due-dates done`
- **THEN** the slug is sent as typed, with no lookup

### Requirement: Picking the task
When `[TASK]` is left out of `status`, `show`, `attach`, `answer`, `plan`, `build`, `approve`, `close`, `cancel`, `remove`, `history`, `log`, `comments`, `question list` or `finding list`, and stdin and stdout are terminals, `--json` is not given and `fzf` is on the `PATH`, the CLI SHALL open fzf over the project's open tasks, one list row each (see "List text"), and act on the task picked. Otherwise leaving it out SHALL be a usage error. With no open task it SHALL fail with `not-found` `no open task to pick`.

#### Scenario: Picked with fzf
- **WHEN** the user runs `factory status` on a terminal with fzf installed and picks `#29  planning  needs you · 18m  Phone CLI`
- **THEN** the status of task 29 is printed

#### Scenario: Not a terminal
- **WHEN** a script runs `factory status` with stdout piped
- **THEN** it fails as a usage error because `<TASK>` is required, and the exit status is 2

#### Scenario: JSON never picks
- **WHEN** the user runs `factory --json status` on a terminal with fzf installed
- **THEN** a plain-text usage error is printed on stderr and the exit status is 2

#### Scenario: Verbs with a second positional
- **WHEN** the user runs `factory feedback "use UTC"`
- **THEN** `use UTC` is taken as the task and it fails as a usage error because `<TEXT>` is required; `feedback`, `edit`, `route` and the agent verbs always need their task

### Requirement: Cancelling a pick
Esc in any fzf the CLI opens (a task, a document, an answer) SHALL cancel the verb: nothing is sent, stdout is empty, stderr is `cancelled` and the exit status is 130.

#### Scenario: Esc while picking a task
- **WHEN** the user runs `factory build` and presses Esc in fzf
- **THEN** no task moves, stderr is `cancelled` and the exit status is 130

#### Scenario: Esc during an interactive answer
- **WHEN** the user answers Q1 then presses Esc on Q2
- **THEN** nothing is sent and the task stays blocked

### Requirement: Waiting label
Human text SHALL say who a task waits on with a label: `needs you · <span>` when it waits on a human, `agent · <span>` when an agent runs it (span since the agent started), `queued` when it waits on an agent none runs, `on PR` when it waits on its pull request, `-` when it waits on nobody. Without an agent, the span is since the task's phase clock last started (`phase_clock.since`) when it is running, else since the task last changed (`updated_at`): a blocked task's span counts from its last change (being blocked, a partial answer), not from when its phase started. A span is `<1m`, `<n>m` under an hour, `<n>h` under a day, else `<n>d`.

#### Scenario: Blocked since its last change
- **WHEN** a task entered planning 26 hours ago and was blocked 1 hour ago, with no change since
- **THEN** its label is `needs you · 1h`

#### Scenario: Blocked for long
- **WHEN** a blocked task last changed 26 hours ago
- **THEN** its label is `needs you · 1d`

#### Scenario: Agent at work
- **WHEN** an agent started on the task 4 minutes ago
- **THEN** its label is `agent · 4m`

### Requirement: Short status
Without flags, `status` SHALL print, each part only when it has content: `#<n> <title or slug>`; `<phase> · <waiting label>`; `blocked: <reason>`; `PR: <url>`; a blank line and the first 3 lines of the description, then `…` when it has more; `open:` with `  Q<n>  <question>` per open question and `  F<n>  <summary>` per finding awaiting a decision; `activity:` with the last 5 timeline entries, oldest first, as `  <relative time>  <phase>: <what>`, the time padded to the longest shown; `next:` with the next commands (see "Next commands in the short status").

#### Scenario: Blocked task
- **WHEN** task 29 "Phone CLI" in planning is blocked with "1 question(s)", has open question Q1 "Add terminal_size?", and its agent reported 18 minutes ago
- **THEN** `factory status 29` prints `#29 Phone CLI`, `planning · needs you · 18m`, `blocked: 1 question(s)`, the description's first lines, `open:`, `  Q1  Add terminal_size?`, `activity:` with its last entries, `next:` and `  factory answer 29`

#### Scenario: Long description
- **WHEN** the description has 10 lines
- **THEN** only its first 3 are printed, then a line `…`

#### Scenario: Activity lines
- **WHEN** the timeline's last entries are a session that ended 20 minutes ago in planning and a gate that failed 2 hours ago in building
- **THEN** they read `  2h ago   building: gate failed` and `  20m ago  planning: session ended, reported needs-human`

#### Scenario: JSON unchanged
- **WHEN** the user runs `factory status 29 --json`
- **THEN** stdout is the task view as JSON, as before this change

### Requirement: Status details
`status --full` SHALL replace the short status's description head with the whole description, printed after the short status's other parts under `description:`, then `worktree:`, `branch:`, `task files:`, one `attachment:` per attachment, `plan:`, `playbook:` and `route:` when they have a value, then every next step the server gives, unchanged, under `all next steps:`. `status --cost` SHALL add `cost:` with one line per phase that had sessions, `<phase>  <n> session(s)  <span>  $<dollars>.<cents>`, and `total  $<dollars>.<cents>`. `--all` SHALL add both.

#### Scenario: Cost per phase
- **WHEN** task 29 had 2 planning sessions of 14 minutes in all costing $2.26 and 1 building session of 1 hour costing $5.00
- **THEN** `factory status 29 --cost` ends with `cost:`, `  planning  2 sessions  14m  $2.26`, `  building  1 session   1h   $5.00`, `  total     $7.26`

#### Scenario: Full details
- **WHEN** the user runs `factory status 29 --full` on a task with a worktree
- **THEN** the description's first lines are not printed after the `blocked:`/`PR:` lines; the whole description is printed once, under `description:` after `next:`, then a `worktree:` line, and `all next steps:` lists the server's next steps with the slug

### Requirement: Next commands in the short status
The short status SHALL list, under `next:`, only the server's next steps whose verb is not an agent's (`report`, `gate`, `advance`, `instructions`, `comment`, `question add`, `finding add`, `finding fixed`), with the task's slug replaced by its number, plus `factory attach <n>` while an agent runs the task. With none, `next:` is left out.

#### Scenario: Ready to build
- **WHEN** task 29 is in ready-to-build
- **THEN** `next:` lists `factory build 29` and `factory feedback 29 "<text>"`, as the server's next steps say with the number

#### Scenario: Agent at work
- **WHEN** an agent runs task 29 in building
- **THEN** `next:` lists `factory attach 29` and no `factory report` line

### Requirement: Interactive answer
`answer <TASK>` with no answers and no images, on a terminal with fzf (as "Picking the task" requires), SHALL ask each open question in fzf, its id, question and `why:` as the header, its recommended option first marked `(recommended)`, then the other options, then `own answer…`, which prompts for text on stderr; an open-ended question offers its recommendation then `own answer…`. Then each finding awaiting a decision likewise, with `fix`, `leave` and `plan`. Then it SHALL prompt `comment (enter for none): ` and send everything in one answer.

#### Scenario: Recommended answers
- **WHEN** task 29 has open questions Q1 (recommended `a`) and Q2, the user picks the first entry of each and enters no comment
- **THEN** the server receives `Q1`→`a` and `Q2`→its recommendation, and stdout is `#29 answered Q1, Q2 · planning resumes`

#### Scenario: Own answer
- **WHEN** the user picks `own answer…` on Q1 and types `only on weekdays`
- **THEN** `Q1` is answered `only on weekdays`

#### Scenario: Findings to decide
- **WHEN** task 29 in verification has F2 awaiting a decision, recommended `fix`, and the user picks its first entry
- **THEN** the server receives decision `F2`→`fix`

#### Scenario: Answers given as arguments
- **WHEN** the user runs `factory answer 29 Q1=a "store in UTC"`
- **THEN** nothing is asked and the arguments are sent as "Answer arguments" says

### Requirement: Terse output of human verbs
Without `--json`, `add`, `edit`, `plan`, `build`, `feedback`, `approve`, `route` and `run <TASK>` (without `--follow`) SHALL print `#<n> <event> · <phase> · <waiting label>`, where the event is `added`, `description edited`, `plan started`, `plan approved`, `sent back`, `approved`, `route <route>` and `agent started`, followed by `  blocked: <reason>` when the task is blocked. `close` and `cancel` SHALL print `#<n> closed` and `#<n> cancelled`. `answer` SHALL print `#<n> answered <ids, comma-separated>` then ` · <phase> resumes`, or ` · still blocked: <reason>` while blocked.

#### Scenario: Build
- **WHEN** the user runs `factory build 29` on a task ready to build
- **THEN** stdout is `#29 plan approved · building · queued`

#### Scenario: Comment-only answer
- **WHEN** the user runs `factory answer 29 "try again"` on a task blocked in building
- **THEN** stdout is `#29 answered · building resumes`

#### Scenario: Partial answer
- **WHEN** the user answers Q1 of a task with Q2 still open
- **THEN** stdout is `#29 answered Q1 · still blocked: <reason>`

### Requirement: Show documents
`show <TASK> <DOC>` SHALL print one of the task's documents as Markdown on stdout: `request` (the description), `proposal`, `design`, `tasks` (the plan's files of that name), `specs` (each `specs/**/spec.md` of the plan, after a line `# <path>`), `questions`, `findings` (the `finding list --markdown` report) or `pr` (the pull request's url and its comments). With `[DOC]` left out on a terminal with fzf, fzf SHALL pick among the documents the task has; otherwise it is a usage error. `--json` SHALL print `{ "task", "doc", "markdown" }`.

#### Scenario: Design
- **WHEN** task 29's plan has `design.md` and the user runs `factory show 29 design | glow`
- **THEN** `design.md` is printed as it is in the plan, without colour

#### Scenario: Questions
- **WHEN** task 29 asked Q1 with options a and b, recommended a, answered b
- **THEN** `factory show 29 questions` prints `## Q1 (answered)`, the question, `Why: <context>`, `- a) <text> (recommended)`, `- b) <text>` and `Answer: b`

#### Scenario: Pull request
- **WHEN** task 29 has a pull request with a comment by `ana` on `src/x.rs` line 4
- **THEN** `factory show 29 pr` prints the url, then `## ana · src/x.rs:4` and the comment's body

#### Scenario: Document the task does not have
- **WHEN** task 29 has no plan and the user runs `factory show 29 design`
- **THEN** it fails with `not-found` `#29 has no design`

#### Scenario: Unknown document
- **WHEN** the user runs `factory show 29 notes`
- **THEN** it fails with `invalid-input` `unknown document 'notes'; expected one of: request, proposal, design, specs, tasks, questions, findings, pr`

#### Scenario: Picking the document
- **WHEN** the user runs `factory show 29` on a terminal with fzf, on a task with a request and a proposal only
- **THEN** fzf offers `request` and `proposal`, and the one picked is printed

### Requirement: Attach to an agent
`attach <TASK>` SHALL print `#<n> <title or slug>` and `<phase> · <waiting label>`, then follow the session log through `GET …/logs?follow=true&tail=20`: the last 20 lines, then live, each read as "Attach transcript lines" says. On each task event it SHALL re-read the task and print `→ <phase> · <waiting label>` when its phase or who it waits on changed. When the log ends it SHALL print `session over · #<n> now <phase> · <waiting label>`. It starts and stops nothing; Ctrl-C only detaches.

#### Scenario: Agent at work
- **WHEN** an agent runs task 29 and writes a tool call `Bash` with command `cargo test`, then the session ends with the task blocked
- **THEN** `factory attach 29` prints the header, `Bash: cargo test`, the session's end line, then `session over · #29 now planning · needs you · <1m`

#### Scenario: Task moves while attached
- **WHEN** the agent reports `needs-human` while `attach` follows
- **THEN** a line `→ planning · needs you · <1m` is printed

#### Scenario: No agent runs
- **WHEN** no agent runs task 29 and it had sessions
- **THEN** the last 20 lines of its newest session are printed, then `no agent runs #29 now · <phase> · <waiting label>`

#### Scenario: No session yet
- **WHEN** task 29 never had an agent session
- **THEN** stdout is `no agent has worked on #29 yet` and the exit status is 0

#### Scenario: Raw lines as JSON
- **WHEN** the user runs `factory attach 29 --json`
- **THEN** the log's lines are printed as they are, one per line, with no header and no end line

### Requirement: Attach transcript lines
Each stream-json line SHALL be printed as at most one line cut to the width: assistant text as its first non-empty line; a tool call as `<Tool>: <summary>`, the summary being the `command` of `Bash`, the `file_path` of `Read`, `Write`, `Edit` and `MultiEdit`, the `pattern` of `Grep` and `Glob`, the `url` of `WebFetch`, the `description` of `Task` and `Agent`, else the input as JSON, first line only; a tool result only when it is an error, as `  failed: <first line>`; the `result` message as `session ended · <m>m <s>s · <n> turns · $<cost>` (plus ` · ended in an error`). Other JSON lines are skipped; a line that is not JSON is printed as it is.

#### Scenario: Tool call and its failure
- **WHEN** the log has a `Bash` call `cargo test --locked` and its result with `is_error: true` and content `error[E0425]: cannot find value`
- **THEN** `attach` prints `Bash: cargo test --locked` then `  failed: error[E0425]: cannot find value`

#### Scenario: Successful result
- **WHEN** a tool result is not an error
- **THEN** nothing is printed for it

#### Scenario: End of session
- **WHEN** the log's `result` message has `duration_ms` 75000, `num_turns` 52 and `total_cost_usd` 1.84
- **THEN** `attach` prints `session ended · 1m 15s · 52 turns · $1.84`

### Requirement: Help for a phone
The top-level `--help` SHALL NOT list `report`, `gate`, `advance`, `instructions` or `comment`, and `question --help` and `finding --help` SHALL NOT list `question add`, `finding add` or `finding fixed`; each still runs and has its own `--help`. Every verb listed SHALL have a one-line summary of at most 45 characters; the longer text is shown by `<verb> --help`.

#### Scenario: Top-level help
- **WHEN** the user runs `factory --help`
- **THEN** `status`, `answer`, `show` and `attach` are listed and `report` and `gate` are not

#### Scenario: Hidden verb still documented
- **WHEN** an agent runs `factory report --help`
- **THEN** its help is printed and the exit status is 0

### Requirement: Relative times
Human text SHALL show times relative to now: `just now` under a minute, `<n>m ago` under an hour, `<n>h ago` under a day and since today started, `yesterday` for the day before, `<n>d ago` under 7 days, else the date as `Dec 2`. JSON SHALL keep the absolute RFC 3339 stamps.

#### Scenario: Earlier today
- **WHEN** an entry is 3 hours old and from today
- **THEN** it reads `3h ago`

#### Scenario: Last week
- **WHEN** an entry is from 10 days ago, on 2 December
- **THEN** it reads `Dec 2`

### Requirement: Width and wrapping
Human text of `list`, `status`, `attach` and the terse verbs SHALL fit the width: the terminal's columns when stdout is a terminal, else 80. Rows and transcript lines are cut with `…`; long text (a blocked reason, description lines, questions, activity) wraps at the width with its continuation lines indented under the text's start.

#### Scenario: Narrow terminal
- **WHEN** the terminal has 60 columns and a blocked reason has 100 characters
- **THEN** `status` prints it on two lines, the second indented 9 spaces under the text after `blocked: `

### Requirement: Colour
Human text SHALL be coloured only when stdout is a terminal and `NO_COLOR` is unset or empty, and never with `--json`: amber for a `needs you` label, green for an `agent` label, red for `blocked:` lines, failed activity entries and `failed:` lines of `attach`.

#### Scenario: Piped output
- **WHEN** the user runs `factory list | less`
- **THEN** the output has no escape sequences

#### Scenario: NO_COLOR
- **WHEN** `NO_COLOR=1` and stdout is a terminal
- **THEN** the output has no escape sequences
