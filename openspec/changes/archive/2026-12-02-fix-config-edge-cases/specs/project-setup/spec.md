# Spec Delta

## MODIFIED Requirements

### Requirement: Worktrees directory
`worktrees_dir` SHALL be taken as absolute, as `$HOME` when it is `~`, as under `$HOME`
when it starts with `~/`, or else as relative to the repository root. A value starting
with `~` followed by anything other than `/` SHALL be refused. Without it, worktrees
SHALL go in `<project home>/worktrees`.

#### Scenario: Configured worktrees directory
- **WHEN** `worktrees_dir` is `/tmp/trees`, `~/.herdr/worktrees/todo-cli`, or `.trees`
- **THEN** task `add-due-dates`'s worktree is `/tmp/trees/add-due-dates`, `$HOME/.herdr/worktrees/todo-cli/add-due-dates`, or `<repo>/.trees/add-due-dates` respectively

#### Scenario: Home directory
- **WHEN** `worktrees_dir` is `~`
- **THEN** task `add-due-dates`'s worktree is `$HOME/add-due-dates`

#### Scenario: Another user's home
- **WHEN** `worktrees_dir` is `~bob/trees`
- **THEN** every command and query on the project fails with "worktrees_dir `~bob/trees` is not supported: use an absolute path, `~`, a path starting with `~/`, or one relative to the repository" and nothing is created

### Requirement: Allowed tools in effect
The tools an agent may use SHALL be `[agent] allowed_tools` in order, then
`Bash(<program> *)` for the program of every declared check command (phases planning,
building, verification, publishing; checks in the order written within a phase), then
of `build`, `test`, `lint`, keeping only the first occurrence of each. A command's
program SHALL be its first word after skipping one leading `!` word and then any
leading `NAME=value` words, words split as the shell splits them (quotes group a value
with spaces); a command whose quotes do not balance is split on whitespace. A command
with no word left, or whose program would be `!`, SHALL add no tool.

#### Scenario: Programs of declared commands are allowed
- **WHEN** `allowed_tools = ["Read"]` and `[commands] build = "cargo build"`, `test = "cargo test"`
- **THEN** the allowed tools in effect are `Read`, `Bash(cargo *)`

#### Scenario: Negated and prefixed commands
- **WHEN** `allowed_tools = ["Read"]` and building declares `no todos` = `! grep -r TODO src` then `tests` = `RUST_LOG=debug FOO=1 cargo test`
- **THEN** the allowed tools in effect are `Read`, `Bash(grep *)`, `Bash(cargo *)`

#### Scenario: Quoted variable value
- **WHEN** `allowed_tools = ["Read"]` and `[commands] lint = "RUSTFLAGS=\"-D warnings\" cargo clippy"`
- **THEN** the allowed tools in effect are `Read`, `Bash(cargo *)`

#### Scenario: Negation out of place
- **WHEN** `allowed_tools = ["Read"]` and building declares `twice` = `! ! grep x` then `late` = `FOO=1 ! grep x`
- **THEN** the allowed tools in effect are `Read`

#### Scenario: Nothing but a prefix
- **WHEN** `allowed_tools = ["Read"]` and building declares `odd` = `FOO=1`
- **THEN** the allowed tools in effect are `Read`

## ADDED Requirements

### Requirement: Reserved project name
A repository whose main checkout's directory is named `playbooks` SHALL NOT be a
project, since its project home would be the shared playbooks folder. Every command and
query on it, `init` included, SHALL fail and write nothing.

#### Scenario: Repository named playbooks
- **WHEN** `factory init` runs in `/code/playbooks`
- **THEN** it fails with "a repository named `playbooks` cannot be a project: <home>/playbooks holds the shared playbooks; rename the repository's directory" and nothing is written
