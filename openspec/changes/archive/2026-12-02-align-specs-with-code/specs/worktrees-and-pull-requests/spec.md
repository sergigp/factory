## MODIFIED Requirements

### Requirement: Worktree location
The task's worktree SHALL be at `<worktrees dir>/<slug>`. The worktrees dir SHALL default to
`<FACTORY_HOME>/<project>/worktrees`, outside the repository. The project's
`worktrees_dir` config key, when set, SHALL override it, read as in `project-setup`: `~` is
the user's home, a value starting with `~/` is under it, any other value starting with `~` is
refused, and any other value is joined to the repository root, so an absolute path is used
as is.

#### Scenario: Default location
- **WHEN** no `worktrees_dir` is configured, FACTORY_HOME is `/f` and the repository is `/src/todo-cli`
- **THEN** task `add-due-dates` is worked in `/f/todo-cli/worktrees/add-due-dates`

#### Scenario: Home-relative location
- **WHEN** `worktrees_dir = "~/.herdr/worktrees/todo-cli"`
- **THEN** worktrees go under `$HOME/.herdr/worktrees/todo-cli/`

#### Scenario: Relative location
- **WHEN** `worktrees_dir = "../wt"` and the repository is `/src/todo-cli`
- **THEN** worktrees go under `/src/todo-cli/../wt/`

