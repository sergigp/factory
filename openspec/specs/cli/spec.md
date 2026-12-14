# cli Specification

## Purpose
The `factory` command line as its user (a human, a script or an agent) sees it: verbs, arguments and flags, how it finds the server and the project, what it prints on success and failure, and its exit statuses. Every verb but `serve` is a client of the factory server; what a verb does to a task is specified by its own capability (`task-lifecycle`, `phase-gates`, `questions`, `findings`, `scheduler`, `project-setup`, `agent-runs`), and `serve` itself by `server-runtime`.

## Requirements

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

### Requirement: Global flags
`--json` and `--project <NAME>` SHALL be accepted before or after the verb, on every verb. `--json` SHALL switch success and error output to JSON. `--project` SHALL select a project by its name under the factory home instead of the repository of the working directory (see `project-setup`).

#### Scenario: Flags after the verb
- **WHEN** the user runs `factory status add-due-dates --json --project todo-cli`
- **THEN** it behaves as `factory --json --project todo-cli status add-due-dates`

### Requirement: Usage errors
A command line that does not parse SHALL print the parser's message and a usage line on stderr and exit with status 2, without contacting any server, whether or not `--json` was given.

#### Scenario: Unknown verb
- **WHEN** the user runs `factory frobnicate`
- **THEN** stderr starts with `error: unrecognized subcommand 'frobnicate'`, stdout is empty and the exit status is 2

#### Scenario: Missing argument with --json
- **WHEN** the user runs `factory --json status`
- **THEN** a plain-text usage error is printed on stderr (not JSON) and the exit status is 2

### Requirement: Server address resolution
Every verb but `serve` SHALL talk to the server named by the `FACTORY_SERVER` environment variable, else by the `server` key of `$HOME/.config/factory/client.toml`, else `http://127.0.0.1:7777`. An empty or blank value SHALL count as unset. Surrounding whitespace and trailing `/` SHALL be removed, and `http://` SHALL be prepended to an address without `://`.

#### Scenario: Variable wins
- **WHEN** `FACTORY_SERVER=100.64.0.1:7777` and `client.toml` says `server = "http://lab:7777"`
- **THEN** the server used is `http://100.64.0.1:7777`

#### Scenario: Configuration file
- **WHEN** `FACTORY_SERVER` is unset and `client.toml` says `server = "http://lab:7777/"`
- **THEN** the server used is `http://lab:7777`

#### Scenario: Default
- **WHEN** `FACTORY_SERVER` is unset or empty and there is no `client.toml`
- **THEN** the server used is `http://127.0.0.1:7777`

### Requirement: Client configuration file errors
The client configuration file SHALL be read only when `FACTORY_SERVER` is unset or blank. A missing file SHALL count as no address; a file that cannot be read or parsed SHALL fail the command with code `internal` and message `could not read <file>: <cause>`.

#### Scenario: Non-string server
- **WHEN** `FACTORY_SERVER` is unset and `client.toml` contains `server = 7777`
- **THEN** the command fails with code `internal` and a message starting `could not read <path of client.toml>: TOML parse error`

#### Scenario: Variable set
- **WHEN** `FACTORY_SERVER` is set and `client.toml` is malformed
- **THEN** the file is not read and the command proceeds

### Requirement: Unreachable server
Before its first request a command SHALL ask the server's version (`GET /api/v1/version`). When nothing answers it SHALL fail with code `server-unreachable`, naming the address, where it came from (`from FACTORY_SERVER`, ``from `server` in <file>`` or `the default address`) and how to name another. Connecting SHALL time out after 5 seconds; answers SHALL have no time limit.

#### Scenario: No server
- **WHEN** `FACTORY_SERVER` names a port nothing listens on and the user runs `factory projects --json`
- **THEN** stdout is `{"error":"no factory server answers at http://<address> (from FACTORY_SERVER); start one there with \`factory serve\`, or name another with FACTORY_SERVER=<address> or \`server = \"<address>\"\` in <$HOME>/.config/factory/client.toml","code":"server-unreachable"}` and the exit status is 1

### Requirement: Server identity checks
The command line SHALL refuse a server whose API version differs from its own with code `api-version-mismatch`, SHALL pass on the server's own JSON refusal of the version request (e.g. `host-not-allowed`), and SHALL fail with code `internal` when what answers is not a factory server.

#### Scenario: Other API version
- **WHEN** the server reports API version 2 and the command line speaks version 1
- **THEN** it fails with `api-version-mismatch` and message `the factory server at <url> speaks version 2 of the API (factory <server version>), and this factory <client version> speaks version 1; use the same version of factory on both sides`

#### Scenario: Refused by host name
- **WHEN** the server answers the version request with a `host-not-allowed` refusal
- **THEN** the command fails with that refusal's message and code

#### Scenario: Not a factory server
- **WHEN** what answers at the address does not answer as a factory server
- **THEN** it fails with code `internal` and message `<url> (<source>) answers, but not as a factory server`

### Requirement: Transport failures
A JSON refusal from the server SHALL be reported with its message and code unchanged. A request that fails at the network level after the version check SHALL fail with code `internal` (`the factory server at <url> did not answer the request: <cause>`), and an answer that cannot be read with code `internal` (`could not read the answer of the factory server at <url>: <cause>`).

#### Scenario: Server refusal passed through
- **WHEN** the server refuses `status` with `{"error":"task 'add-due-dates' not found","code":"not-found"}`
- **THEN** the command fails with exactly that message and code

### Requirement: Project from the working directory
Unless `--project` is given, a project-scoped verb SHALL send its absolute working directory, and the server SHALL pick the project whose repository contains it (see `project-setup`). The path SHALL be interpreted on the server's machine, so from another machine `--project` is needed. A working directory that is not UTF-8 SHALL be refused before any request with code `invalid-input`.

#### Scenario: Outside a repository
- **WHEN** the user runs `factory list --json` in a directory that is no git repository, without `--project`
- **THEN** stdout is `{"error":"not inside a git repository: <dir>; pass --project <name> (see \`factory projects\`) or cd into a repository","code":"not-in-repository"}` and the exit status is 1

#### Scenario: From a subdirectory
- **WHEN** the user runs `factory add "Add due dates"` from a subdirectory of an initialised repository
- **THEN** the task is added to that repository's project

#### Scenario: Unknown project
- **WHEN** the user runs `factory --project nope list`
- **THEN** it fails with code `project-not-found` and message `project 'nope' not found; \`factory projects\` lists the projects the factory is set up for`

#### Scenario: Non-UTF-8 directory
- **WHEN** the working directory's path is not valid UTF-8
- **THEN** it fails with code `invalid-input` and message `the path "<path>" is not UTF-8, so it cannot be sent to the factory server`

### Requirement: Names reach the server as typed
Task and project names SHALL reach the server exactly as typed, whatever characters they contain, so that the answer is the one the API gives for that name.

#### Scenario: Unusual task name
- **WHEN** a task name is empty, `.`, `..`, `-`, `%2e`, `a/b`, `../tasks` or `a b?c#d&task=x`
- **THEN** every verb on it fails with `invalid-input`, as the API answers in-process

#### Scenario: Unusual project name
- **WHEN** `--project` is one of those names
- **THEN** every project-scoped verb fails with `project-not-found`

### Requirement: Verbs that need no repository
`projects`, `scheduler status|pause|resume`, `run` without a task and `init --repository <PATH>` SHALL work from any directory. `list`, with or without `--all`, is project-scoped: it needs the repository's project or `--project`.

#### Scenario: Projects outside a repository
- **WHEN** the user runs `factory projects --json` outside any repository on a server with no project
- **THEN** stdout is `[]` and the exit status is 0

#### Scenario: All with project
- **WHEN** the user runs `factory list --all --project todo-cli`
- **THEN** the open and recently ended tasks of `todo-cli` are listed and the exit status is 0

### Requirement: Init target
`init` SHALL set up the repository of the working directory or, with `--repository <PATH>`, the repository at that path on the server's machine; `--project` SHALL be ignored by `init`.

#### Scenario: Init from another machine
- **WHEN** the user runs `factory init --repository /home/me/code/todo-cli` against a remote server
- **THEN** the server sets up the repository at that path on its own machine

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

### Requirement: Error output and exit status
Every failure other than a usage error SHALL exit with status 1, whatever its code. Without `--json` it SHALL print `error: <message>` on stderr and nothing on stdout. With `--json` it SHALL print one compact line `{"error":"<message>","code":"<code>"}` on stdout and nothing on stderr.

#### Scenario: Refusal in text
- **WHEN** the user runs `factory advance add-due-dates` on a backlog task with no reported outcome
- **THEN** stdout is empty, stderr is `error: no outcome reported in backlog; run \`factory report\` first` and the exit status is 1

#### Scenario: Refusal as JSON
- **WHEN** the user runs `factory status add-due-dates --json` and no such task exists
- **THEN** stdout is `{"error":"task 'add-due-dates' not found","code":"not-found"}`, stderr is empty and the exit status is 1

#### Scenario: Client-only codes
- **WHEN** a command fails before reaching a compatible server
- **THEN** its code is `server-unreachable` or `api-version-mismatch`, codes only the command line produces; every other code is the API's (see `http-api`)

### Requirement: Gate and advance exit status
`gate` SHALL exit 1 when the phase has checks and one fails, else 0. `advance` SHALL exit 1 when the task stayed in its phase, 0 when it moved. Both SHALL print their normal view on stdout (JSON with `--json`), not an error.

#### Scenario: Failing gate
- **WHEN** the user runs `factory gate add-due-dates` and the planning check `plan exists` fails
- **THEN** stdout starts with `add-due-dates  [planning]  gate fails`, stderr is empty and the exit status is 1

#### Scenario: No gate
- **WHEN** the user runs `factory gate add-due-dates` on a backlog task
- **THEN** stdout is `add-due-dates  [backlog]  has no gate` and the exit status is 0

#### Scenario: Advance that did not move, as JSON
- **WHEN** the user runs `factory advance add-due-dates --json` and the gate fails
- **THEN** stdout is the advance view with `moved: false` and `from` equal to `to`, and the exit status is 1

### Requirement: Answer arguments
Each argument of `answer` after the task SHALL be a question answer when the text before its first `=` is a question id (`Q<n>`), else a finding decision when it is a finding id (`F<n>`), else a comment word. Comment words SHALL be joined with single spaces into one comment, none sent when there is none.

#### Scenario: Mixed arguments
- **WHEN** the user runs `factory answer add-due-dates Q1=a F2=plan "store in UTC" x=y`
- **THEN** the server receives answer `Q1`→`a`, decision `F2`→`plan` and comment `store in UTC x=y`

#### Scenario: Value with equals sign
- **WHEN** the user runs `factory answer t Q2=a=b`
- **THEN** question `Q2` is answered `a=b`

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

### Requirement: Run and follow
`run <TASK> --follow` SHALL subscribe to the task's events before starting it, print `<task>: <event kind>` on stderr per event, and return the task view on stdout once the task waits on a human or on nobody, or waits on an agent that no agent runs. A task waiting on its pull request SHALL be followed on, through review, revise and merging, until the factory merges or closes it. If the event stream ends first it SHALL fail with code `internal`.

#### Scenario: Follow until a human is needed
- **WHEN** the user runs `factory run add-due-dates --follow` and the agent asks a question
- **THEN** stderr starts with `add-due-dates: changed` and stdout shows the task waiting on `human`, blocked

#### Scenario: Follow to the merge
- **WHEN** the user runs `factory run add-due-dates --follow` on a task in building whose route will be `auto`, and every agent reports done
- **THEN** stdout shows the task `closed` once the factory merged its pull request

#### Scenario: Refused start
- **WHEN** the task does not exist
- **THEN** it fails with `not-found` and nothing is printed on stderr before the error

### Requirement: Scheduler verbs and --project
`scheduler pause|resume` SHALL act on every project, or with `--project` on that one only, and print the scheduler view. `scheduler status` with `--project` SHALL keep only that project's tasks in `running` and `queue`, and only that project in `paused_projects`, leaving `paused` and `max_agents` as they are. See `scheduler`.

#### Scenario: Pause one project
- **WHEN** the user runs `factory --project todo-cli scheduler pause --json`
- **THEN** the printed view lists `todo-cli` in `paused_projects`

#### Scenario: Unknown project
- **WHEN** the user runs `factory --project nope scheduler pause`
- **THEN** it fails with `project-not-found`

#### Scenario: Status of one project hides other projects' pauses
- **WHEN** the scheduler is paused for `api` by name and the user runs `factory --project todo-cli scheduler status --json`
- **THEN** `paused_projects` is empty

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

### Requirement: Gate and advance text
`gate` SHALL print `<slug>  [<phase>]  gate passes|gate fails|has no gate`, then per check `  pass  <name>` or `  FAIL  <name>` with each detail line of a failed check indented 8 spaces. `advance` SHALL print `<slug>  [<from>] -> [<to>]` or `<slug>  stays in [<from>]: gate failed`, the checks, `blocked:` when blocked, `now:` when moved, then the `next:` lines.

#### Scenario: Failing advance text
- **WHEN** `advance` finds `questions answered` passing and `plan exists` failing with output `no plan yet`
- **THEN** stdout is `add-due-dates  stays in [planning]: gate failed`, `  pass  questions answered`, `  FAIL  plan exists`, `        \`echo no plan yet; exit 1\` failed:`, `        no plan yet`, `  next:         factory report add-due-dates done`, `  next:         factory report add-due-dates needs-human --reason "<why>"`

#### Scenario: Moved
- **WHEN** `advance` moves a task to building
- **THEN** a line `  now:          in building, the next move is the agent's that works this phase` is printed (or `a human's`, `a reviewer's`, `the factory's`, `nobody's`)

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

### Requirement: Question and finding text
`question list` SHALL print `<slug>  <count>`, each question, then `  answer:  factory answer <slug> Q<n>=<answer>...` for the open ones. `finding list` SHALL print `<slug>  <count>`, each finding, then `  decide:  factory answer <slug> F<n>=<fix|leave|plan>...` for those awaiting a decision; with `--markdown` the verification report (see `findings`). `finding add` SHALL print `recorded <id> (<status>): <summary>`.

#### Scenario: Counts
- **WHEN** a task has 2 questions, 1 open
- **THEN** the first line is `<slug>  2 questions, 1 open` (also `no questions`, `1 question, open`, `<n> questions, none open`; findings likewise)

#### Scenario: Question lines
- **WHEN** an open question has options and a recommendation `a`
- **THEN** it prints `  Q1   [planning, open]`, the question indented 7 spaces, `why: <context>` when given, and each option as `         a) <text>` with `  <- recommended` on the recommended one

### Requirement: Remaining views as text
`remove` SHALL print `removed <slug>  [<phase>]`. `init` SHALL print `initialised with base branch '<b>'; declare the build, test and lint commands in <config file>` or `already initialised with base branch '<b>'`. `config` SHALL print one labelled line per setting, `(not declared)` when unset. `instructions` SHALL print the instructions with trailing whitespace trimmed and one final newline.

#### Scenario: Remove
- **WHEN** the user removes a backlog task `t`
- **THEN** stdout is `removed t  [backlog]`

#### Scenario: Config checks
- **WHEN** the planning phase declares check `plan exists`
- **THEN** `config` prints `planning check:  plan exists: <command>` among base branch, plan, playbooks, build, test, lint, agent command, agent model (when set), agent timeout and allowed tools

### Requirement: Serve verb
`factory serve` SHALL NOT resolve a server address or a project; it SHALL start the server in this process, print `factory server listening on http://<address>` on stdout per address, and run until stopped. A refusal to start SHALL print `error: <message>` on stderr and exit 1 (see `server-runtime`).

#### Scenario: Every interface refused
- **WHEN** the user runs `factory serve --listen 0.0.0.0:0`
- **THEN** stderr is `error: refusing to listen on every interface (0.0.0.0:0): listen on the machine's tailnet address instead (--listen <tailnet address>:0), or pass --allow-all-interfaces` and the exit status is 1

### Requirement: Resuming one project while everything is paused
When `run` without a task or `scheduler resume` is given `--project <p>` and the answer says every project is still paused, the CLI SHALL, without `--json`, print on stderr `note: every project is paused, so '<p>' still starts no agent; \`factory scheduler resume\` without --project resumes them all`, and still print the view on stdout and exit 0. With `--json` it SHALL print nothing on stderr.

#### Scenario: Run with a project while everything is paused
- **WHEN** the scheduler is paused for every project and the user runs `factory --project todo-cli run`
- **THEN** stdout shows the view with `scheduler:  paused`, stderr is the note naming `todo-cli`, and the exit status is 0

#### Scenario: JSON stays quiet
- **WHEN** the scheduler is paused for every project and the user runs `factory --project todo-cli scheduler resume --json`
- **THEN** stdout is the view with `paused: true` and stderr is empty

#### Scenario: Nothing to note
- **WHEN** only `todo-cli` is paused and the user runs `factory --project todo-cli run`
- **THEN** the view shows the scheduler running and stderr is empty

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

### Requirement: List archived flags
`factory list` SHALL take `--archived`, with `--sort <newest|cost|longest>` for the order and `--offset <N>` and `--limit <N>` for paging, and answer the archived list (see `task-lifecycle`). `--archived` combined with `--waiting` or `--all`, or `--sort`, `--offset` or `--limit` without `--archived`, SHALL be a usage error. An unknown `--sort` value SHALL fail as the list refuses it.

#### Scenario: Archived with all
- **WHEN** the user runs `factory list --archived --all`
- **THEN** it fails as a usage error

#### Scenario: Sort without archived
- **WHEN** the user runs `factory list --sort cost`
- **THEN** it fails as a usage error

#### Scenario: Next page
- **WHEN** the user runs `factory list --archived --offset 50`
- **THEN** the archived list is asked for with `offset` 50 and the default `limit`

#### Scenario: Most expensive
- **WHEN** the user runs `factory list --archived --sort cost`
- **THEN** the archived list is asked for with `sort` `cost`

### Requirement: Archived list text
`list --archived` SHALL print one line per task: the UTC date of `closed_at` (`YYYY-MM-DD`), two spaces, the outcome padded to 9, a space, `PR #<n>` (or `-` without a pull request) padded to 8, a space, the agent time padded to 9 ("<1 m" under a minute, "<m> m" under an hour, "<h> h <mm> m" above, `-` for none), a space, the cost as `$<dollars>.<cents>` padded to 8, a space, the slug, then two spaces and the title when it has one. With `more`, a last line SHALL say `more: factory list --archived[ --sort <sort>] --offset <next offset>`, the sort only when it is not `newest`. With no task it SHALL print `no archived tasks`.

#### Scenario: Two archived tasks
- **WHEN** `pin-todos` "Pin todos" merged on 2026-12-01 with pull request 41 after 11400 agent seconds costing $31.20, and `remote-sync` without a title was cancelled on 2026-11-28 with no agent session
- **THEN** `factory list --archived` prints `2026-12-01  merged    PR #41   3 h 10 m  $31.20   pin-todos  Pin todos` then `2026-11-28  cancelled -        -         $0.00    remote-sync`

#### Scenario: More to read
- **WHEN** 60 tasks are archived and the user runs `factory list --archived`
- **THEN** 50 lines are printed, then `more: factory list --archived --offset 50`

#### Scenario: More to read by cost
- **WHEN** 60 tasks are archived and the user runs `factory list --archived --sort cost`
- **THEN** 50 lines are printed, most expensive first, then `more: factory list --archived --sort cost --offset 50`

#### Scenario: Empty archive
- **WHEN** no task is archived
- **THEN** `factory list --archived` prints `no archived tasks`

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
`answer <TASK>` with no answers and no images, on a terminal with fzf (as "Picking the task" requires), SHALL ask each open question in fzf, its id, question and `why:` as the header, its recommended option first marked `(recommended)`, then the other options, then `own answer…`, which prompts for text on stderr; an open-ended question offers its recommendation then `own answer…`. Then each finding awaiting a decision likewise, with `fix`, `leave`, `plan` and `amend`, its recommended decision first marked `(recommended)`. Then it SHALL prompt `comment (enter for none): ` and send everything in one answer.

#### Scenario: Recommended answers
- **WHEN** task 29 has open questions Q1 (recommended `a`) and Q2, the user picks the first entry of each and enters no comment
- **THEN** the server receives `Q1`→`a` and `Q2`→its recommendation, and stdout is `#29 answered Q1, Q2 · planning resumes`

#### Scenario: Own answer
- **WHEN** the user picks `own answer…` on Q1 and types `only on weekdays`
- **THEN** `Q1` is answered `only on weekdays`

#### Scenario: Findings to decide
- **WHEN** task 29 in verification has F2 awaiting a decision, recommended `fix`, and the user picks its first entry
- **THEN** the server receives decision `F2`→`fix`

#### Scenario: Recommended amend
- **WHEN** task 29 in verification has F2 awaiting a decision, recommended `amend`
- **THEN** fzf lists `amend (recommended)` first, then `fix`, `leave` and `plan`, and picking the first entry sends `F2`→`amend`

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

### Requirement: Auto build on add
`factory add` SHALL take `--auto-build`, which creates the task with auto build on (see `task-lifecycle`, "Auto build flag"); without it the task is created with auto build off. Its output SHALL be the same as any add's.

#### Scenario: Add with auto build
- **WHEN** the user runs `factory add "Add due dates" --auto-build` and it becomes task 4
- **THEN** stdout is `#4 added · backlog · needs you · <1m`, and `factory status 4 --json` has `auto_build` true

#### Scenario: Help names the flag
- **WHEN** the user runs `factory add --help`
- **THEN** the help lists `--auto-build` and says the plan goes to building without waiting for approval

### Requirement: Auto build in the short status
Without flags, `status` of a task with auto build on, while it is in `backlog` or `planning`, SHALL print the line `auto build: builds once the plan is ready, without approval` right after its `<phase> · <waiting label>` line. In any other phase, or with auto build off, there SHALL be no such line.

#### Scenario: Planning an auto-build task
- **WHEN** task 4 "Add due dates" with auto build on is in planning
- **THEN** `factory status 4` prints `#4 Add due dates`, `planning · <waiting label>`, then `auto build: builds once the plan is ready, without approval`

#### Scenario: Building an auto-build task
- **WHEN** that task is in building
- **THEN** `factory status 4` prints no `auto build:` line

### Requirement: Heavy command
`factory heavy <task> -- <program> [args…]` SHALL run the program with its arguments, in the current directory, with the terminal's input and output, while holding one slot of the machine's heavy-work pool (see `phase-gates` and `server-runtime`), waiting first while every slot is held. While it waits it SHALL print a line to stderr saying it waits for a heavy-work slot, and the task's status SHALL show `queued_for_slot` true. It SHALL exit with the program's exit status, and free the slot when the program ends. It SHALL run on the machine it is called on, never through a factory server, and fail with code `not-found` when no task has that slug, without running the program. It SHALL NOT cap how long the program runs.

#### Scenario: Runs the command
- **WHEN** an agent runs `factory heavy add-due-dates -- cargo mutants --in-diff diff.patch` and no slot is held
- **THEN** `cargo mutants` runs at once in the agent's directory and `factory heavy` exits with its status

#### Scenario: Waits for a slot
- **WHEN** the pool has 1 slot and another task's gate is running its commands
- **THEN** the program starts only once that gate's commands end, and meanwhile `factory status add-due-dates --json` shows `queued_for_slot` true

#### Scenario: Failing program
- **WHEN** the program exits with status 3
- **THEN** `factory heavy` exits with status 3 and the slot is free

#### Scenario: Unknown task
- **WHEN** no task is called `nope`
- **THEN** `factory heavy nope -- true` fails with code `not-found` and runs nothing

### Requirement: Green gate and slot wait in the status
The task view (`factory status --json`, and the HTTP API's task) SHALL include `green_gate`: `{ "commit", "phase", "at" }` of the task's last green gate (see `phase-gates`), or null when it has none; and `queued_for_slot`: true while a gate or `factory heavy` of the task waits for a heavy-work slot, else false. The short status SHALL say, on its phase line or a line of its own, that the task waits for a heavy-work slot while `queued_for_slot` is true.

#### Scenario: Green gate in the status
- **WHEN** building's gate passed on commit `3f2a1c0…`
- **THEN** `factory status --json` has `green_gate` with that full commit, `building` and the gate's time

#### Scenario: No green gate
- **WHEN** the task never passed a gate with commands
- **THEN** `green_gate` is null

#### Scenario: Queued in the short status
- **WHEN** the task's gate waits for a slot
- **THEN** `factory status <task>` says it waits for a heavy-work slot
