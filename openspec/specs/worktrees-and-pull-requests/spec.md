# worktrees-and-pull-requests Specification

## Purpose
The git worktree and branch each task is worked in, when they are created and removed, and
how the factory reads and closes the task's GitHub pull request through the `gh` CLI. Phase
moves themselves are in `task-lifecycle`; the gate checks that read the worktree and the
pull request (work committed, pull request open) are in `phase-gates`.

## Requirements

### Requirement: Branch naming
Each task's branch SHALL be named exactly after the task's slug. A task SHALL expose its
branch (`branch`) only while its phase has a worktree, i.e. any phase except `backlog`,
`closed` and `cancelled`; otherwise `branch` SHALL be null.

#### Scenario: Branch of a planning task
- **WHEN** task `add-due-dates` is in planning
- **THEN** its branch is `add-due-dates`

#### Scenario: Backlog task
- **WHEN** task `add-due-dates` is in backlog
- **THEN** its `branch` is null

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

### Requirement: Worktree creation on plan
When a task moves from `backlog` to `planning` (see `task-lifecycle`), the system SHALL
create its worktree from the repository's main checkout and record the worktree path on the
task, exposed as `worktree`. If the project is not initialised, planning SHALL fail with
`not-initialised`; if git fails, the task SHALL stay in backlog.

#### Scenario: New branch from the base branch
- **WHEN** task `add-due-dates` is planned with base branch `main` and no branch `add-due-dates` exists
- **THEN** the factory runs `git worktree prune` then `git worktree add -b add-due-dates <path> main`
- **AND** the task's `worktree` is `<path>`

#### Scenario: Branch already exists
- **WHEN** a branch named after the slug already exists (for example kept by an earlier cancel)
- **THEN** the factory runs `git worktree add <path> <slug>`, reusing that branch and its commits

#### Scenario: Folder already exists
- **WHEN** the worktree folder already exists
- **THEN** creation is skipped after pruning

#### Scenario: Folder deleted by hand
- **WHEN** the worktree folder was deleted by hand and the worktree is created again
- **THEN** stale worktree metadata is pruned and the worktree is recreated on the existing branch

### Requirement: Worktree observation
The system SHALL observe a task's worktree as missing when its folder does not exist, and
otherwise by its path, its uncommitted entries (lines of `git status --porcelain`:
modified, staged and untracked files), its commits ahead of the base branch
(`git rev-list --count <base_branch>..HEAD`), and its head commit.

#### Scenario: Dirty worktree with a commit
- **WHEN** the worktree has one commit on top of the base branch, one untracked file and one modified file
- **THEN** it is observed with 2 uncommitted files and 1 commit ahead

### Requirement: Worktree path cleared on leaving
When a task moves to a phase without a worktree (`closed`, `cancelled`), the system SHALL
clear the task's recorded worktree path.

#### Scenario: Closed task
- **WHEN** a published task is closed
- **THEN** its `worktree` and `branch` are null

### Requirement: Pull request lookup
The system SHALL find a task's pull request by running `gh pr view <slug> --json url,state,headRefOid`
in the repository's main checkout, interpreting `state` `OPEN` as open, `MERGED` as merged
and `CLOSED` as closed, and `headRefOid` as its head commit. A `gh` failure whose stderr contains `no pull requests found` or
`no git remotes found` SHALL mean no pull request; any other failure SHALL be an error with
code `internal`.

#### Scenario: Open pull request
- **WHEN** `gh pr view add-due-dates --json url,state,headRefOid` prints `{"url":"https://example.test/pr/1","state":"OPEN","headRefOid":"3f2a1c0d"}`
- **THEN** the task's pull request is that URL, open, at `3f2a1c0d`

#### Scenario: No pull request
- **WHEN** `gh` fails with `no pull requests found for branch "add-due-dates"` or `no git remotes found`
- **THEN** the task has no pull request

#### Scenario: gh fails otherwise
- **WHEN** `gh` fails with `HTTP 502: Bad Gateway`
- **THEN** the lookup fails with `` `gh pr view add-due-dates` failed: HTTP 502: Bad Gateway ``

#### Scenario: Unparseable output
- **WHEN** `gh` succeeds but prints `not json`
- **THEN** the lookup fails with `could not parse the output of `gh pr view``

#### Scenario: Unknown state
- **WHEN** `gh` reports state `DRAFT`
- **THEN** the lookup fails with `unknown pull request state 'DRAFT'`

### Requirement: Pull request URL recorded on publish
When a task advances from `publishing` to `review`, the system SHALL look up its pull
request and, if one is found, record its URL as the task's `pull_request_url`. The factory
SHALL NOT open pull requests itself: the publishing agent does.

#### Scenario: Published with a pull request
- **WHEN** a task advances from publishing to review and `gh` reports a pull request
- **THEN** the task's `pull_request_url` is its URL

### Requirement: gh readiness check
As part of a project's readiness (see `project-readiness`), the system SHALL run `gh auth
status` from a folder no project owns, at most once every 60 seconds for the whole server,
giving up after 5 seconds, and SHALL report the project not ready (`project-not-ready`)
when `gh` cannot be run, exits non-zero or does not answer in time.

#### Scenario: gh not logged in
- **WHEN** `gh auth status` exits non-zero saying it is not logged in
- **THEN** running the task fails with `project-not-ready` mentioning `` `gh` is not logged in to GitHub; run `gh auth login` ``

#### Scenario: gh check fails for another reason
- **WHEN** `gh auth status` exits non-zero and its last line is `X Timeout trying to log in to github.com`
- **THEN** the problem reads `` could not check the `gh` login: X Timeout trying to log in to github.com ``

#### Scenario: gh does not answer
- **WHEN** `gh auth status` has not ended after 5 seconds
- **THEN** it is stopped and the problem reads `` could not check the `gh` login: `gh auth status` did not answer within 5s ``

#### Scenario: gh not installed
- **WHEN** `gh` cannot be executed
- **THEN** the problem reads `` `gh` is needed to open the pull request: <cause> ``

### Requirement: Close requires a merged pull request
The system SHALL close a task in `review` or `merging` (see `task-lifecycle` and
`pull-request-review`) only when its pull request is merged, or, when the factory found
it closed without merging, closed; and only when its worktree has no uncommitted files. It
SHALL then remove the worktree and delete the branch before recording the task `closed`.
Without such a pull request, or with uncommitted files, the task, worktree and branch
SHALL be left untouched.

#### Scenario: Merged
- **WHEN** a task in review has its pull request `MERGED` and its worktree is clean
- **THEN** the factory runs `git worktree remove <path>` (no force), `git worktree prune` and `git branch -D <slug>`
- **AND** the task is `closed` with no worktree and no branch

#### Scenario: Not merged
- **WHEN** `factory close` is run on a task in review whose pull request is `OPEN`, `CLOSED`, or absent
- **THEN** close fails with code `pull-request-not-merged` and message `the pull request of '<slug>' is not merged; merge it first, or drop the task with `factory cancel <slug>``
- **AND** the task stays in review and the worktree remains

#### Scenario: Merged with uncommitted files
- **WHEN** a task in review has its pull request `MERGED` and its worktree has 3 uncommitted files
- **THEN** close fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit or delete them, then close again`
- **AND** `git worktree remove` is not run, and the task stays with its worktree and branch

#### Scenario: Worktree already gone
- **WHEN** the worktree folder was deleted by hand
- **THEN** close still prunes and deletes the branch, and the task is closed

### Requirement: Cancel removes the worktree and keeps the branch
When a task is cancelled from a phase that has a worktree, the system SHALL refuse if the
worktree has uncommitted files unless `--force` is given, and SHALL look up the task's pull
request, before changing anything. It SHALL then remove the worktree with
`git worktree remove --force <path>` and prune, keeping the branch, then close the pull
request with `gh pr close <url>` only if it is open, and only then record the task
`cancelled`. Cancelling a `backlog` task SHALL touch neither git nor `gh`.

#### Scenario: Cancel with open pull request
- **WHEN** a clean published task with an open pull request is cancelled
- **THEN** the pull request is closed, the worktree removed, and branch `<slug>` kept

#### Scenario: Uncommitted work
- **WHEN** a building task's worktree has 3 uncommitted files and cancel is run without `--force`
- **THEN** it fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force`
- **AND** the task, pull request and worktree are unchanged

#### Scenario: Forced
- **WHEN** the same cancel is run with `--force`
- **THEN** the worktree is removed with its uncommitted files and the task is cancelled

#### Scenario: Merged pull request left alone
- **WHEN** a published task whose pull request is merged is cancelled
- **THEN** `gh pr close` is not run

#### Scenario: Worktree already gone
- **WHEN** a planning task whose worktree folder is missing is cancelled
- **THEN** the task is cancelled

#### Scenario: Pull request lookup fails
- **WHEN** `gh pr view` fails with `HTTP 502: Bad Gateway` during a cancel
- **THEN** cancel fails with code `internal`
- **AND** the task, pull request and worktree are unchanged

#### Scenario: Worktree removal fails
- **WHEN** `git worktree remove --force <path>` fails during the cancel of a task with an open pull request
- **THEN** cancel fails with code `internal` and `gh pr close` is not run
- **AND** the task and its pull request are unchanged

#### Scenario: Pull request close fails
- **WHEN** the worktree is removed and `gh pr close <url>` then fails
- **THEN** cancel fails with code `internal`, and the task stays in its phase with no worktree
- **AND** a second cancel finds the worktree gone, closes the pull request and cancels the task

### Requirement: Rebasing and pushing a task's branch
To bring a pull request up to date (see `pull-request-review`) the system SHALL, in the
task's worktree, run `git fetch origin <base branch>`, then `git rebase
origin/<base branch>`; on a failed rebase it SHALL run `git rebase --abort` and fail; on
success it SHALL run `git push --force-with-lease origin <slug>`. It SHALL refuse to
start with uncommitted files in the worktree.

#### Scenario: Clean rebase
- **WHEN** the task's branch is 1 commit ahead of an older `main` and `origin/main` gained 2 commits touching other files
- **THEN** the branch is on top of `origin/main`, still holding its commit, and was pushed with `--force-with-lease`

#### Scenario: Conflicting rebase
- **WHEN** `origin/main` changed the same lines as the task's commit
- **THEN** the rebase is aborted, the branch and worktree are as they were, nothing is pushed, and the call fails
