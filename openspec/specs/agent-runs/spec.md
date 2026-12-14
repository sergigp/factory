# agent-runs Specification

## Purpose
How the factory drives one task with headless agents: the instructions each phase's
agent gets, how a phase's playbook is resolved, how the agent program is started
(command line, environment, timeout, stopping), where each session's log goes and how it
is read back, and the per-task locks. When and how many runs start is `scheduler`; what
happens to a reported outcome is `phase-gates`; phases and transitions are
`task-lifecycle`.

## Requirements

### Requirement: Phases with an agent
An agent SHALL work only in `planning`, `building`, `verification`, `publishing` and `revise`.
No other phase SHALL have instructions or a playbook.

#### Scenario: Instructions in a phase without an agent
- **WHEN** the instructions of a task in `ready-to-build` are asked for
- **THEN** it fails with code `no-agent-works` and message "no agent works in ready-to-build: there is nothing to run"

#### Scenario: Instructions in review
- **WHEN** the instructions of a task in `review` are asked for
- **THEN** it fails with code `no-agent-works` and message "no agent works in review: there is nothing to run"

### Requirement: Phase instructions
The `instructions` query SHALL return a brief naming the task and its worktree, a blank
line, then, in `revise`, the round's reasons and comments (see `pull-request-review`),
then the factory's built-in prompt for the task's current phase (`prompts/plan.md`,
`build.md`, `verify.md`, `publish.md` or `revise.md`). It SHALL NOT depend on whether the task is blocked and SHALL NOT include the
playbook's text. The text form SHALL end in exactly one newline.

#### Scenario: Brief
- **WHEN** the instructions of `add-due-dates` in `building` with worktree `/worktrees/add-due-dates` are asked for
- **THEN** the first line is "You do the building phase of the factory task `add-due-dates`. Nobody is present: never ask anything in the conversation and never stop to wait for an answer. Follow the instructions below exactly, and end by reporting the outcome to the factory."
- **AND** lines 3 to 6 are "Task: add-due-dates", "Worktree: /worktrees/add-due-dates", "" and "# Factory: building"

#### Scenario: Task without a worktree
- **WHEN** the task has no worktree
- **THEN** the brief says "Worktree: (none)"

#### Scenario: Revise skill
- **WHEN** the instructions of a task in `revise` are asked for
- **THEN** they hold the round's reasons and comments, then "# Factory: revise", the skill that tells the agent to answer each comment with `factory comment … --reply`, never to merge, approve or dismiss a review, and to end with `factory report <task> done --complexity …` or `needs-human`

#### Scenario: Verification applies an amend
- **WHEN** the instructions of a task in `verification` are asked for
- **THEN** "# Factory: verification" tells the agent that a `to-amend` finding is applied by editing the plan to match the code, committing it with a `Decided in verification: …` line in the design's `## Review`, then `factory finding fixed <task> <id>`
- **AND** it allows editing the plan only for a decided amend or a correction the playbook asks for, and still makes a plan wrong in what the program should do a `plan-gap` finding
- **AND** it lists `amend` among the decisions and recommendations

#### Scenario: Building may correct the plan as the playbook says
- **WHEN** the instructions of a task in `building` are asked for
- **THEN** "# Factory: building" allows the plan corrections the playbook asks for, recorded as `Decided while building` lines, and still forbids working around a plan gap in behaviour

### Requirement: Playbook resolution
For an agent phase the system SHALL resolve the playbook declared under the phase's table
in the configuration in effect, shared by every project, with no built-in fallback. A
name SHALL be `<name>` or `<set>/<name>`, each part lowercase letters, digits and single
hyphens, starting with a letter, not ending with a hyphen and at most 50 characters.
`<name>` SHALL resolve to `<factory home>/playbooks/<name>.md` and `<set>/<name>` to
`<factory home>/playbooks/<set>/<name>.md`; the playbooks directory and a set folder MAY
be symlinks to directories. Resolution SHALL fail when the playbook is not declared, its
name is invalid, the file is missing or unusable, or it is written for another phase.
The system SHALL NOT list, read or validate any other file in the playbooks directory.

#### Scenario: Declared and present
- **WHEN** `[building] playbook = "rust-build"` and `<factory home>/playbooks/rust-build.md` says `phase: building`
- **THEN** the building phase's playbook is that file

#### Scenario: Declared in a set and present
- **WHEN** `[building] playbook = "typescript/build"` and `<factory home>/playbooks/typescript/build.md` says `phase: building`
- **THEN** the building phase's playbook is that file, and `factory status <task> --json` of a task in `building` shows its absolute path as `playbook`

#### Scenario: Symlinked playbooks directory and set folder
- **WHEN** `<factory home>/playbooks` is a symlink to a directory whose `typescript` is itself a symlink to a directory holding `build.md` with `phase: building`, and `[building] playbook = "typescript/build"`
- **THEN** the building phase's playbook is `<factory home>/playbooks/typescript/build.md`

#### Scenario: Not initialised
- **WHEN** there is no configuration
- **THEN** resolution fails with code `not-initialised`

#### Scenario: Not declared
- **WHEN** `[publishing]` declares no playbook
- **THEN** resolution fails with code `playbook-not-declared` and "no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: Invalid name
- **WHEN** the declared name is empty, has more than one `/`, an empty part, a part longer than 50 characters, or a part that is not lowercase letters, digits and single hyphens starting with a letter and not ending with a hyphen (e.g. `../audit`, `audit.md`, `Rust`, `rust_audit`, `1-audit`, `audit-`, `rust--audit`, `a/b/c`, `/x`, `x/`, `x//y`, `X/y`, `x/.y`)
- **THEN** resolution fails with code `invalid-input` and "playbook name must be <name> or <set>/<name>, each part kebab-case, starting with a letter and at most 50 characters: '<name>'"

#### Scenario: File missing
- **WHEN** `rust-audit.md` does not exist in the playbooks directory
- **THEN** resolution fails with code `playbook-not-found` and "playbook 'rust-audit' not found; create rust-audit.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"

#### Scenario: File missing in a set
- **WHEN** `[building] playbook = "typescript/build"` and `typescript/build.md` does not exist in the playbooks directory
- **THEN** resolution fails with code `playbook-not-found` and "playbook 'typescript/build' not found; create typescript/build.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
- **AND** the project is not ready, with that message among `missing`

#### Scenario: Written for another phase
- **WHEN** `[building] playbook = "openspec-plan"` and that file says `phase: planning`
- **THEN** resolution fails with code `playbook-wrong-phase` and "playbook 'openspec-plan' is written for planning, but it is declared for building"

#### Scenario: Files next to a playbook are not read
- **WHEN** `typescript/build` resolves and `typescript/references/conventions.md` is unreadable or has no frontmatter
- **THEN** resolution succeeds; the agent is handed only the playbook's path

### Requirement: Playbook file format
A playbook SHALL start with a `---` line, then `key: value` lines, closed by another
`---` line (trailing whitespace allowed on fences). Keys and values SHALL be trimmed and
a value in matching single or double quotes unquoted. `phase` SHALL be required and be a
phase name; `description` SHALL be optional. An unusable file SHALL fail with code
`internal` and "could not read the playbook at <path>: <reason>".

#### Scenario: Quoted description with colons
- **WHEN** the frontmatter has `description: "Audits a Rust change: design, tests."`
- **THEN** the description is `Audits a Rust change: design, tests.`

#### Scenario: Unusable frontmatter
- **WHEN** the file has no opening fence, no closing fence, no `phase`, or `phase: auditing`
- **THEN** the reason is respectively "it does not start with a frontmatter", "its frontmatter is not closed", "its frontmatter has no `phase`" or "unknown phase 'auditing'"

### Requirement: Playbook in the task status
The task status SHALL include `playbook`, the path of the resolved playbook of the task's
phase (absent for phases without an agent), or `playbook_problem` with the resolution
failure message instead; a playbook problem SHALL NOT make the status query fail.

#### Scenario: Missing playbook shown
- **WHEN** the status of a task in `verification` is asked for and its playbook file is missing
- **THEN** the status succeeds with `playbook_problem` "playbook '<name>' not found; ..." and no `playbook`

### Requirement: Running a task
Running a task SHALL, while the task's next move is an agent's, start a fresh agent for
its current phase, wait for it, act on what it left, and continue with the next phase.
While the task waits on its pull request (`review`, `merging`), it SHALL watch the pull
request once (see `pull-request-review`) and go on only if that moved the task to a phase
where an agent works. It SHALL stop without error when the task waits on a human or on
nobody, when a watch leaves it waiting on its pull request, or before a phase when its
caller declines to continue, and SHALL return each phase run (phase, session end, log
path) and the final task.

#### Scenario: Drive to the pull request
- **WHEN** a task in `building` is run, each agent reports done, each gate passes, and the first watch finds CI still running
- **THEN** agents run for `building`, `verification` and `publishing` in order and the run ends with the task in `review`, waiting on `pull-request`

#### Scenario: Review sends it to revise
- **WHEN** a task in `review` is run and its pull request has a comment waiting for an outcome
- **THEN** the task moves to `revise`, a revise agent runs, and after it reports done the task is back in `review`

#### Scenario: Stop where a human decides
- **WHEN** a task in `planning` is run and its agent reports done
- **THEN** the run ends with the task in `ready-to-build` after one phase

#### Scenario: Not an agent's move
- **WHEN** a task in `ready-to-build` is run
- **THEN** no agent starts, no readiness check is made and the task is returned unchanged

#### Scenario: Missing task
- **WHEN** a task that does not exist is run
- **THEN** it fails with code `not-found` ("task '<slug>' not found")

### Requirement: Readiness before any agent starts
Before starting any agent, the run SHALL check its project's readiness (see
`project-readiness`): the factory's own dependencies, the config values a run needs, the
programs of the declared checks and commands, and a playbook for every agent phase, not
only the task's phase and the ones after it. When the project is not ready it SHALL start
nothing, change nothing in the task's record (the failure goes to its factory log, see
`task-timeline`), and fail with code `project-not-ready` and "project '<project>' is not
ready: <missing>", the missing items joined by "; " in readiness order.

#### Scenario: Everything missing
- **WHEN** a task in `building` of project `todo-cli` is run, `claude` is not installed, `gh` is not logged in, `rust-audit.md` is missing for verification and publishing declares no playbook
- **THEN** it fails with "project 'todo-cli' is not ready: the agent's command `claude` was not found; install it, or set `command` under [agent] in the config; <gh problem>; playbook 'rust-audit' not found; create rust-audit.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks); no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: An earlier phase without a playbook
- **WHEN** a task in `publishing` is run and only planning declares no playbook
- **THEN** no agent starts and it fails with `project-not-ready` naming "no playbook declared for planning; set `playbook` under [planning] in the config"

#### Scenario: Agent command resolution
- **WHEN** `[agent] command` contains a path separator
- **THEN** it is runnable only if that file exists
- **AND** a bare name is runnable only if a file of that name is in a `PATH` folder

#### Scenario: Zero timeout
- **WHEN** a task in `building` of project `todo-cli` is run with `[agent] timeout_minutes = 0` and everything else ready
- **THEN** no agent starts, the task is unchanged, and it fails with code `project-not-ready` and "project 'todo-cli' is not ready: `timeout_minutes` under [agent] must be at least 1"

### Requirement: Agent command line
Each agent session SHALL run `[agent] command` with the arguments `--print
<instructions> --output-format stream-json --verbose --permission-mode dontAsk
--allowedTools <the phase's allowed tools in effect joined by ","> --add-dir <project
home>/tasks/<slug>`, then, from the phase's agent settings (see `project-setup`), in this
order: `--model <model>` only when a model is set; `--effort <effort>` only when an
effort is set; `--tools <tools joined by ",">` only when tools are set (an empty
argument for the empty list); `--strict-mcp-config` only when `mcp_servers` is set,
followed by `--mcp-config <JSON {"mcpServers": {<name>: <definition>, ...}}>` with the
named servers in the order written, only when that list is not empty. A named server
that is not defined makes the project not ready (see `project-readiness`), so no agent
starts. Values SHALL be
passed as written.

#### Scenario: Command line
- **WHEN** an agent runs with instructions "do the phase", allowed tools `Read`, `Bash(git *)` and model `opus`
- **THEN** its arguments are `--print`, `do the phase`, `--output-format`, `stream-json`, `--verbose`, `--permission-mode`, `dontAsk`, `--allowedTools`, `Read,Bash(git *)`, `--add-dir`, `<task dir>`, `--model`, `opus`

#### Scenario: No per-phase settings
- **WHEN** a config has no `[<phase>.agent]` table and none of `effort`, `tools`, `mcp_servers`
- **THEN** every phase's agent gets exactly the arguments of "Command line", with `--model` only when `[agent] model` is set

#### Scenario: Building on Sonnet without MCP servers
- **WHEN** `[agent] model = "opus"` and `[building.agent]` has `model = "sonnet"`, `effort = "medium"` and `mcp_servers = []`
- **THEN** the building agent's arguments end with `--model`, `sonnet`, `--effort`, `medium`, `--strict-mcp-config`, with no `--mcp-config`
- **AND** the planning agent's end with `--model`, `opus`

#### Scenario: Named MCP servers and tools
- **WHEN** publishing's `mcp_servers = ["playwright"]`, `playwright` is defined as `{"command": "npx", "args": ["@playwright/mcp"]}` and publishing's `tools = ["Read", "Bash"]`
- **THEN** the publishing agent's arguments end with `--tools`, `Read,Bash`, `--strict-mcp-config`, `--mcp-config` and a JSON argument equal to `{"mcpServers":{"playwright":{"command":"npx","args":["@playwright/mcp"]}}}` (the order of a definition's own keys is not significant)

#### Scenario: No tools
- **WHEN** building's `tools = []`
- **THEN** the building agent's arguments include `--tools` followed by an empty argument

### Requirement: Agent process
The agent SHALL run with the task's worktree as working directory, stdin closed, stdout
and stderr both appended to the session's log, in a process group of its own. A task
without a worktree SHALL fail the run with "task '<slug>' has no worktree to work in". A
program that cannot be started SHALL fail the run with "could not start the agent with
`<command>` in <worktree>".

#### Scenario: Output goes to the log
- **WHEN** the agent prints to stdout and stderr
- **THEN** both appear in the session's log and nothing is read from the terminal

### Requirement: Agent start without a worktree
A task whose worktree folder does not exist SHALL NOT start an agent: the run SHALL block
the task in its phase with reason `the task's worktree is missing` and history event
`worktree missing`, and end.

#### Scenario: Worktree missing
- **WHEN** the server runs a task in `planning` with `done` reported, the planning check `a plan exists` declared, and its worktree folder removed
- **THEN** the gate fails on `a plan exists` with `failed_gates` 1, no agent is started, and the task ends blocked in `planning` with `the task's worktree is missing`, waiting on `human`

### Requirement: Agent environment
The agent SHALL inherit the factory's environment with `PATH` prefixed by the directory
of the running `factory` binary. When the server runs it, `FACTORY_SERVER` SHALL be set
to `http://<address>` of the server: a loopback address it listens on, `127.0.0.1` or
`::1` with its port when it listens on an unspecified address, else its first address.

#### Scenario: Server address for the agent
- **WHEN** the server listens on `127.0.0.1:7777`
- **THEN** each agent it starts sees `FACTORY_SERVER=http://127.0.0.1:7777`

#### Scenario: Agent finds this factory
- **WHEN** the agent runs `factory`
- **THEN** it runs the same binary that started it, wherever it is installed

### Requirement: Agent session end
The system SHALL describe how a session ended as "the agent ended" (status 0), "the agent exited with status <n>", "the agent was killed" (ended by a signal), "the agent ran out of time and was stopped", or, for a session that hit the usage limit (see "Usage limit recognised"), "the agent hit the Claude usage limit, which resets at <reset time as RFC 3339 UTC, to the second, with `Z`>" or "the agent hit the Claude usage limit" when its reset time is unknown. A session still running after its phase's `timeout_minutes` (see `project-setup`) SHALL have its whole process group killed with SIGKILL and count as timed out.

#### Scenario: Timeout
- **WHEN** an agent runs past its timeout
- **THEN** it and every process of its group are killed and the session is timed out

#### Scenario: Error exit
- **WHEN** the agent exits with status 3
- **THEN** the session ended "the agent exited with status 3" and its stderr is in its log

#### Scenario: Phase timeout
- **WHEN** `[agent] timeout_minutes = 60` and `[building.agent] timeout_minutes = 90`
- **THEN** a building session is stopped after 90 minutes and a planning session after 60

### Requirement: Acting on what the agent left
The system SHALL record `agent started` in the task's history before each agent starts.
After the session it SHALL leave the task as is when it left the phase, is blocked, or
gained history entries; act on a reported outcome as `advance` does (see `phase-gates`);
leave the task unchanged, counting no round, when the session hit the usage limit;
otherwise record `agent stalled`, which counts as a round (see `phase-gates`).

#### Scenario: Agent ends without reporting
- **WHEN** a publishing agent times out without reporting
- **THEN** the task records `agent stalled` with "the agent ran out of time and was stopped without reporting an outcome; its log is <log path>"

#### Scenario: Leftover report
- **WHEN** a task in `publishing` has a reported `done` outcome nobody acted on and is run
- **THEN** it advances to `review` with no agent started, and that phase run has no session end and no log

#### Scenario: Agent hits the usage limit without reporting
- **WHEN** a planning agent of a task with `failed_gates` 2 and round cap 2 ends having hit the usage limit without reporting
- **THEN** the task keeps `failed_gates` 2, is not blocked, has no `agent stalled` entry, and still waits on an agent

### Requirement: Stopping with the server
When the server hosting the agents stops, the system SHALL start no new agent, send
SIGTERM to each running agent's process group, wait up to 5 seconds for the group to end,
then SIGKILL what is left. The run SHALL fail without recording a stall, even when the
agent ended by itself meanwhile.

#### Scenario: Stop while running
- **WHEN** the server stops while an agent's child ignores SIGTERM
- **THEN** the child is killed after the grace period and the run fails with "the agent was stopped: the factory is stopping"

#### Scenario: Stop before start
- **WHEN** an agent would start after the server began stopping
- **THEN** no process starts, no log is created, and the run fails with "the agent was not started: the factory is stopping"

### Requirement: Session logs
Each session SHALL log to
`<project home>/tasks/<slug>/logs/agents/<YYYYMMDDTHHMMSSZ>-<phase>.jsonl`, named after the UTC
time it started. When that file already exists, the session SHALL log to
`<YYYYMMDDTHHMMSSZ>-<phase>-<n>.jsonl` instead, `<n>` being the lowest number from 2 whose
file does not exist, so no two sessions share a log. Session logs written directly under
`logs/` by earlier versions SHALL NOT be read.

#### Scenario: Log name
- **WHEN** a building agent starts at 2026-01-01 00:01:00 UTC
- **THEN** its log is `logs/agents/20260101T000100Z-building.jsonl`

#### Scenario: Two sessions in the same second
- **WHEN** two building sessions start at 2026-01-01 00:01:00 UTC, one after the other
- **THEN** the first logs to `logs/agents/20260101T000100Z-building.jsonl` and the second to `logs/agents/20260101T000100Z-building-2.jsonl`, and the `logs` query lists both

#### Scenario: Log of an earlier version
- **WHEN** a task has `logs/20260101T000100Z-building.jsonl` and no `logs/agents/` folder
- **THEN** the `logs` query lists no logs

#### Scenario: The factory log is not a session
- **WHEN** a task has `logs/factory.jsonl` and `logs/agents/20260101T000100Z-building.jsonl`
- **THEN** the `logs` query lists only `20260101T000100Z-building.jsonl`, and `log` of `factory.jsonl` fails with `log-not-found`

### Requirement: Reading logs
The `logs` query SHALL list a task's log files as `{name, bytes}` in the order their
sessions started: by name, with a numbered `<stem>-<n>.jsonl` after `<stem>.jsonl` and
the numbered ones in numeric order. The
`log` query SHALL return `{name, content}` of one listed file, with invalid UTF-8
replaced, and fail with code `log-not-found` for any name not listed. Both SHALL fail
with `not-found` for a missing task.

#### Scenario: List logs
- **WHEN** a task has `20260101T000100Z-building.jsonl` (3 bytes) and `20260101T000000Z-planning.jsonl` (6 bytes)
- **THEN** `logs` returns the planning log then the building log with their sizes, shown as "<name>  <bytes> bytes", or "<slug>  no logs" when there are none

#### Scenario: Sessions started in the same second
- **WHEN** a task has `20260101T000000Z-building-10.jsonl`, `20260101T000000Z-building-2.jsonl` and `20260101T000000Z-building.jsonl`
- **THEN** `logs` returns them as `…-building.jsonl`, `…-building-2.jsonl`, `…-building-10.jsonl`, so the last listed is the newest session

#### Scenario: Name outside the logs
- **WHEN** `log` is asked for `../task.json`
- **THEN** it fails with code `log-not-found` and "log '../task.json' not found for task 'add-due-dates'"

### Requirement: Task locks
The system SHALL serialise every change to a task's record with an exclusive file lock
`<project home>/tasks/<slug>.lock`, and task creation with `tasks/_creation.lock`. A run
SHALL hold a separate lock `tasks/<slug>.run.lock` for its whole duration, so the
agent's own commands are not blocked. Removing a task SHALL delete its lock files.

#### Scenario: Agent commands during a run
- **WHEN** the running agent reports or asks a question on its task
- **THEN** its command takes the task lock and proceeds while the run lock stays held

### Requirement: One run per task
A run of a task while another run holds its run lock, in any process, SHALL fail with
code `already-running` ("an agent is already running task '<slug>'") and start nothing.
The operating system SHALL release a run lock when its process ends, and the task status
SHALL report `agent_running` true exactly while a run lock is held.

#### Scenario: Second run refused
- **WHEN** a run holds the run lock of `add-due-dates` and another run of it is asked for
- **THEN** it fails with code `already-running` and no agent starts

#### Scenario: Crash frees the run
- **WHEN** the process running a task dies
- **THEN** the task no longer reports `agent_running` and can be run again

### Requirement: Usage limit recognised
A session whose process ended by itself SHALL count as having hit the usage limit when the last `"type": "result"` line of its log has `"api_error": "usage_limit_reached"`, whatever its exit status. Its reset time SHALL be the `resetsAt` (Unix seconds) of the log's last `rate_limit_info` with `status` `rejected`, in a `rate_limit_event` line or in `api_error_params`, else unknown.

#### Scenario: Limit with a reset time
- **WHEN** an agent prints a `rate_limit_event` with `rate_limit_info` `{"status": "rejected", "resetsAt": 1796412600}`, then a `result` line with `"is_error": true` and `"api_error": "usage_limit_reached"`, and exits with status 1
- **THEN** the session ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z"

#### Scenario: Limit without a reset time
- **WHEN** an agent prints a line that is not JSON, then only a `result` line with `"api_error": "usage_limit_reached"`, and exits with status 1
- **THEN** the session ended "the agent hit the Claude usage limit"

#### Scenario: Another error
- **WHEN** an agent prints a `result` line with `"is_error": true` and `"api_error": "overloaded_error"` and exits with status 1
- **THEN** the session ended "the agent exited with status 1"

#### Scenario: Allowed rate limit event
- **WHEN** an agent prints a `rate_limit_event` with `status` `allowed`, then a successful `result` line, and exits with status 0
- **THEN** the session ended "the agent ended"

### Requirement: A run ends at the usage limit
A run SHALL end after a phase whose session hit the usage limit, starting no further agent, whatever the task's next move is.

#### Scenario: Limit after reporting done
- **WHEN** a building agent reports `done`, the gate passes, and its session then ends having hit the usage limit
- **THEN** the task advances to `verification` and the run ends with no verification agent started

### Requirement: Stopping one task's agent
The server SHALL be able to stop the agent session at work on one task, leaving every other session alone: SIGTERM to the session's process group, up to 5 seconds for the group to end, then SIGKILL to what is left. The run SHALL then fail with "the agent was stopped: its task was cancelled" without recording a stall, even when the agent ended by itself meanwhile; the failure SHALL go to the task's factory log.

#### Scenario: Stop one task's agent
- **WHEN** agents are at work on `add-due-dates` and `json-output` and the agent of `add-due-dates` is stopped
- **THEN** the process group of `add-due-dates`'s agent is ended within the grace, and `json-output`'s agent keeps running

#### Scenario: Agent that ignores SIGTERM
- **WHEN** the stopped agent's child ignores SIGTERM
- **THEN** the child is killed after the grace period and the run fails with "the agent was stopped: its task was cancelled"

#### Scenario: Stop before the agent starts
- **WHEN** a session is stopped after its start was recorded but before its process started
- **THEN** no process starts and the run fails with "the agent was not started: its task was cancelled"

#### Scenario: No stall for a stopped agent
- **WHEN** the agent of a task in `building` is stopped without having reported
- **THEN** the task's history has no `agent stalled` entry and its `failed_gates` is unchanged
- **AND** its factory log has a `run-failed` entry with message "the agent was stopped: its task was cancelled"

### Requirement: MCP servers of a session
When the phase's `mcp_servers` is set, its session SHALL load only the named servers, each defined as in Claude Code's MCP config: the first of `projects["<repository root>"].mcpServers` in `.claude.json`, `mcpServers` in the repository root's `.mcp.json`, then top-level `mcpServers` in `.claude.json`. `.claude.json` SHALL be `$CLAUDE_CONFIG_DIR/.claude.json` when that variable is set, else `$HOME/.claude.json`. A missing file SHALL define no server.

#### Scenario: Local scope wins
- **WHEN** `playwright` is defined both under `projects["/code/todo-cli"].mcpServers` and at the top level of `.claude.json`, and building's `mcp_servers = ["playwright"]`
- **THEN** the building session gets the definition from `projects["/code/todo-cli"]`

#### Scenario: Project file
- **WHEN** `docs` is defined only in `/code/todo-cli/.mcp.json` and building's `mcp_servers = ["docs"]`
- **THEN** the building session gets that definition

### Requirement: Session start record
The first line of each session log SHALL be the JSON object `{"type": "factory_session", "phase", "model", "effort", "tools", "mcp_servers"}` with the phase and its agent settings (`mcp_servers` by name), a setting that is not set being `null`. What the agent prints SHALL follow it. A session that is not started SHALL create no log.

#### Scenario: Record of a building session
- **WHEN** a building session starts with model `sonnet`, effort `medium`, no tools set and `mcp_servers = []`
- **THEN** its log's first line is `{"type":"factory_session","phase":"building","model":"sonnet","effort":"medium","tools":null,"mcp_servers":[]}`

#### Scenario: Transcript leaves it out
- **WHEN** the board shows the transcript of that session
- **THEN** nothing is shown for the `factory_session` line

### Requirement: Green commit in the verification brief
In `verification`, when the task has a last green gate (see `phase-gates`), the brief SHALL add, after the `Worktree:` line, a line naming its full commit and its phase (for example `Green gate: 3f2a1c0… (building)`), so the audit playbook can skip running the suites when that commit is `HEAD`. Without one, and in every other phase, the brief SHALL be as before. The verification prompt (`prompts/verify.md`) SHALL say what the line means (the suites already passed on that commit) and SHALL tell the agent to run mutation testing and any other long, CPU-heavy command through `factory heavy <task> -- <command>`.

#### Scenario: Verification brief with a green gate
- **WHEN** the instructions of a task in `verification` are asked for, and building's gate passed on commit `3f2a1c0…`
- **THEN** the brief names that full commit and `building` on a line after `Worktree:`

#### Scenario: No green gate
- **WHEN** the instructions of a task in `verification` without a green gate are asked for
- **THEN** the brief is the task and worktree lines only, as before

#### Scenario: Other phases unchanged
- **WHEN** the instructions of a task in `building` with a green gate are asked for
- **THEN** the brief has no green gate line

#### Scenario: Prompt names factory heavy
- **WHEN** the instructions of a task in `verification` are asked for
- **THEN** they tell the agent to run mutation testing through `factory heavy <task> -- <command>`
