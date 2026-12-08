## ADDED Requirements

### Requirement: Where a task's plan was read
`GET …/tasks/{t}/plan` SHALL answer `{slug, files: [{path, content}], source?}`, each `path` relative to the folder read. `source` SHALL be `{folder, branch?}` for a plan read elsewhere than the task's plan folder in its worktree, `folder` relative to the repository root and `branch` absent when read in the worktree. A plan read from the worktree's plan folder, or no plan, SHALL have no `source`.

#### Scenario: Live plan
- **WHEN** a client reads `…/plan` of a building task whose worktree has `openspec/changes/add-due-dates/proposal.md`
- **THEN** the answer is `{"slug": "add-due-dates", "files": [{"path": "proposal.md", …}]}` with no `source`

### Requirement: Archived plan in the worktree
With no file in the task's plan folder in its worktree, `GET …/plan` SHALL read the change's archive in the worktree: the newest folder `archive/<date>-<slug>/` beside the plan folder.

#### Scenario: Archived in the worktree
- **WHEN** the worktree of a task in merging has no `openspec/changes/add-due-dates/` but has `openspec/changes/archive/2026-12-07-add-due-dates/proposal.md`
- **THEN** the answer lists `proposal.md` with `"source": {"folder": "openspec/changes/archive/2026-12-07-add-due-dates"}`

### Requirement: Committed plan of an ended task
For a closed or cancelled task without a worktree, `GET …/plan` SHALL read, with git in the main checkout, the change's archive on the project's base branch (`origin/<base>` first, else `<base>`), else the plan folder on the task's own branch. Nothing found, and a git read that fails, SHALL answer `files: []` without `source`. No git command SHALL run for any other task.

#### Scenario: Merged task
- **WHEN** a closed task without a worktree is read and `main` has `openspec/changes/archive/2026-12-07-add-due-dates/tasks.md` committed
- **THEN** the answer lists `tasks.md` with its committed content and `"source": {"folder": "openspec/changes/archive/2026-12-07-add-due-dates", "branch": "main"}`

#### Scenario: Cancelled task with its branch kept
- **WHEN** a cancelled task without a worktree is read, no archive of it is on the base branch, and its branch `add-due-dates` has `openspec/changes/add-due-dates/proposal.md`
- **THEN** the answer lists `proposal.md` with `"source": {"folder": "openspec/changes/add-due-dates", "branch": "add-due-dates"}`

#### Scenario: Nothing found
- **WHEN** a closed task's change is neither on the base branch nor on a branch of its own
- **THEN** the answer is `{"slug": "add-due-dates", "files": []}`

#### Scenario: Backlog task
- **WHEN** a client reads `…/plan` of a backlog task without a worktree
- **THEN** the answer is `files: []` and no git command is run

### Requirement: Fetch for a task merged since the last fetch
When none of the references read for an ended task's committed plan has it, `GET …/plan` SHALL fetch `origin <base>` in the main checkout and look for the archive on `origin/<base>` again; a fetch that fails (no `origin`, no network) SHALL count as nothing found.

#### Scenario: Merged since the last fetch
- **WHEN** a closed task without a worktree and without its branch is read, `origin`'s `main` has `openspec/changes/archive/2026-12-07-add-due-dates/tasks.md` but the main checkout has not fetched it yet
- **THEN** the answer lists `tasks.md` with `"source": {"folder": "openspec/changes/archive/2026-12-07-add-due-dates", "branch": "main"}`

#### Scenario: No remote to fetch
- **WHEN** a closed task's change is on no local reference and the main checkout has no `origin`
- **THEN** the answer is `files: []` without `source`, not an error

### Requirement: Branch a cancel kept
A task as the API answers it (`GET …/tasks/{t}`, the task list, and a command's answer) SHALL carry `kept_branch`, the name of the task's branch, when the task is cancelled and its cancel removed its worktree and kept its branch: it was cancelled from a phase that has a worktree. Otherwise `kept_branch` SHALL be absent. It SHALL be read from the task's history, so a task cancelled before this field existed has it too.

#### Scenario: Cancelled while building
- **WHEN** a client reads a task that was cancelled from building
- **THEN** the task has `"kept_branch": "add-due-dates"` while its `worktree` and `branch` are null

#### Scenario: Cancelled in the backlog
- **WHEN** a client reads a task that was cancelled from the backlog
- **THEN** the task has no `kept_branch`

#### Scenario: Merged task
- **WHEN** a client reads a closed task
- **THEN** the task has no `kept_branch`
