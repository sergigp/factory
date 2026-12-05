## MODIFIED Requirements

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

## ADDED Requirements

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
