## MODIFIED Requirements

### Requirement: Main panel by need
The middle of the screen SHALL show, by the task's need: questions → the questions panel; findings → the findings panel; blocked → the checks panel; plan → the plan viewer; anything else → an overview. Below every panel but the plan viewer, the screen SHALL show the task's change (see "Change under every panel"). The panel SHALL start fresh (its inputs reset) whenever the task's need changes.

#### Scenario: Plan ready
- **WHEN** a task in ready-to-build is opened
- **THEN** the plan viewer is shown in the middle and the verdict beside it

#### Scenario: Findings with the change
- **WHEN** a task in verification waits on findings and has plan files
- **THEN** the findings panel is shown, and the "Change" section with the plan viewer below it

### Requirement: Overview
The overview SHALL show the task's status line as heading (see `desktop-board`), "This page updates when the agent is done." while an agent runs, the agent sessions, the answered questions ("Questions · <n>", each with the chosen option's text or the answer as written) and the findings table "Findings of verification · <n>"; the change follows it as below every panel.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the heading reads "Agent is building" with "This page updates when the agent is done."

### Requirement: Plan viewer
The plan viewer SHALL show one tab per plan file, labelled by its path with the plan folder prefix removed, in this order: `proposal.md`, `design.md`, `tasks.md`, then every other file by path; the first in that order selected. A `tasks.md` with checkbox lines SHALL be labelled "tasks.md · <done>/<total>". It SHALL show the selected file's full path and its content rendered as GitHub-flavoured markdown, with mermaid diagrams drawn (see "Diagrams in a plan"). The file chosen SHALL stay chosen while the task is read again, as long as it still exists. "Open in VS Code" SHALL open the shown file on the server's machine (path under the task's worktree unless the factory gave an absolute path; see `desktop-shell`), saying a failure as a passing notice. With no plan files it SHALL say "This task has no plan files yet.".

#### Scenario: Switch file
- **WHEN** the user clicks the tab of another plan file
- **THEN** that file is rendered as markdown

#### Scenario: Files in reading order
- **WHEN** the factory lists a plan's files as `design.md`, `proposal.md`, `specs/b/spec.md`, `specs/a/spec.md`, `tasks.md`
- **THEN** the tabs read `proposal.md`, `design.md`, `tasks.md`, `specs/a/spec.md`, `specs/b/spec.md`, with `proposal.md` selected

#### Scenario: Plan without a proposal
- **WHEN** a plan has only `tasks.md` and `notes.md`
- **THEN** the tabs read `tasks.md`, `notes.md`, with `tasks.md` selected

#### Scenario: Task list progress in its tab
- **WHEN** the plan's `tasks.md` holds 8 checkbox lines, 3 of them ticked
- **THEN** its tab reads "tasks.md · 3/8"

#### Scenario: Choice kept on a new read
- **WHEN** the user shows `tasks.md` and the task is read again
- **THEN** `tasks.md` is still the file shown

## ADDED Requirements

### Requirement: Change under every panel
Below every panel but the plan viewer, the task screen SHALL show a section headed "Change" holding the plan viewer of the task's plan files, in every phase and for every need; with no plan files it SHALL say "This task has no plan files yet.". The section SHALL keep the file chosen when the task's need changes.

#### Scenario: Questions with the change
- **WHEN** a planning task waits on questions and already has plan files
- **THEN** the questions panel is shown, and below it the "Change" section with the plan's files

#### Scenario: Blocked with the change
- **WHEN** a building task is blocked on failed checks
- **THEN** the checks panel is shown, and below it the "Change" section

#### Scenario: Backlog task
- **WHEN** a backlog task is opened
- **THEN** the "Change" section says "This task has no plan files yet."

### Requirement: Task screen follows the agent
While an agent runs the task on screen, the screen SHALL read the task again every 5 seconds, on top of reading it whenever the factory changes, so its change shows what the agent writes as it writes it. When no agent runs it, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building the task on screen ticks a checkbox in `tasks.md`
- **THEN** within about 5 seconds the "tasks.md" tab and the rendered task list show it ticked

### Requirement: Readable task list
In a rendered plan file, a ticked checklist item SHALL be shown muted and struck through, so the open ones stand out; headings SHALL decrease in size from level 1 to level 4, and a level 2 heading SHALL be set apart from what precedes it by a rule above it.

#### Scenario: Ticked and open tasks
- **WHEN** `tasks.md` holds `- [x] Walking skeleton` and `- [ ] Behaviour`
- **THEN** "Walking skeleton" is shown muted and struck through, and "Behaviour" in normal text
