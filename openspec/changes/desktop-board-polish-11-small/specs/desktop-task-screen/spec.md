## MODIFIED Requirements

### Requirement: Task screen frame
The task screen SHALL show a "Board" button back to the board, the project name, and the task's title, or its description while it has none, without a trailing ",", ":" or ";" (the full description as its tooltip either way). The top bar SHALL NOT say where the task stands: the phase beside the task and the side's box say it. While loading it SHALL show "Loading…"; if the task cannot be read it SHALL show the factory's message as a danger notice. The screen SHALL be read again whenever the factory changes (see `desktop-shell`).

#### Scenario: Task cannot be read
- **WHEN** the task screen opens on a task the factory does not have
- **THEN** a danger notice with the factory's message is shown

#### Scenario: Titled task
- **WHEN** the task screen opens on a task titled "Due dates for todos" and described "Add due dates to todos and a filter for overdue ones"
- **THEN** the header reads "Due dates for todos" with "Add due dates to todos and a filter for overdue ones" as its tooltip
- **AND** the side still reads the full description

#### Scenario: Status said once
- **WHEN** a task queued "2 of 2" for an agent, or one an agent is building, is opened
- **THEN** the top bar shows neither "Waiting for an agent: 2 of 2 in the queue", "Agent is building" nor "Waiting on you"

### Requirement: Walking through what waits
The screen SHALL show "<i> of <n> waiting on you" when the task waits on the human, counting the project's waiting tasks in board order. A "Next waiting" button SHALL open the next waiting task after this one, wrapping to the first; from a task that does not wait it SHALL open the first waiting task. "Next waiting" SHALL be shown only when another task than this one waits on the human.

#### Scenario: Wrap around
- **WHEN** the user presses "Next waiting" from "4 of 4 waiting on you"
- **THEN** the first waiting task opens with "1 of 4 waiting on you"

#### Scenario: Only this task waits
- **WHEN** the task on screen is the only one of the project that waits on the human
- **THEN** no "Next waiting" button is shown

#### Scenario: Nothing waits
- **WHEN** no task of the project waits on the human
- **THEN** no "Next waiting" button is shown

### Requirement: Overview
The overview SHALL show the agent sessions, the answered questions ("Questions · <n>", each with the chosen option's text or the answer as written), the findings table "Findings of verification · <n>" and, if the task has plan files, the plan viewer. It SHALL NOT repeat the task's status line as a heading.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the overview has no "Agent is building" heading, and the side's box says it

### Requirement: Plan viewer
The plan viewer SHALL list one tab per markdown plan file (a path ending in ".md"), leaving out hidden files (any path part starting with ".") and every other file, such as `.openspec.yaml`, each labelled by its path with the plan folder prefix removed. It SHALL open on the plan's `proposal.md` when there is one, and on the first listed file otherwise; it SHALL show the selected file's full path and its content rendered as GitHub-flavoured markdown, with mermaid diagrams drawn (see "Diagrams in a plan"). "Open in VS Code" SHALL open the shown file on the server's machine (path under the task's worktree unless the factory gave an absolute path; see `desktop-shell`), saying a failure as a passing notice. With no markdown plan files it SHALL say "This task has no plan files yet.".

#### Scenario: Switch file
- **WHEN** the user clicks the tab of another plan file
- **THEN** that file is rendered as markdown

#### Scenario: Proposal first
- **WHEN** a plan's files are `design.md`, `proposal.md` and `tasks.md`, in that order
- **THEN** the viewer opens on `proposal.md`

#### Scenario: Only markdown files
- **WHEN** a plan's files are `.openspec.yaml`, `proposal.md`, `notes.txt` and `specs/.draft.md`
- **THEN** the viewer lists only `proposal.md`

### Requirement: Agent sessions and log dialog
Where shown, "Agent sessions" SHALL list the task's sessions from its timeline latest first with their time as the Logs tab says times, each with "Open log", and be hidden when there are none. A row SHALL read "<Phase> · running" for the newest session with no end while an agent works on the task, "<Phase> · <outcome>" as the Logs tab says outcomes when its agent reported one, "<Phase> · stopped at the Claude usage limit" when it reported nothing and ended at the usage limit, and otherwise "<Phase> · Failed: <reason>" in the danger colour, the reason being how it ended without "the agent " ("exited with status 1", "was killed", "ran out of time and was stopped"), "ended without reporting an outcome" for an agent that ended by itself, or "no end recorded". The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the session as a transcript (see `agent-transcript`), "The session wrote nothing." when its log is empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

#### Scenario: Second session in the same second
- **WHEN** a task's sessions log to `20260101T000000Z-building.jsonl` and `20260101T000000Z-building-2.jsonl`
- **THEN** both sessions show the phase "Building", the `-2` one listed first

#### Scenario: Outcome shown
- **WHEN** a planning session's agent reported `done`
- **THEN** its row reads "Planning · reported done", not in the danger colour

#### Scenario: Failed session
- **WHEN** a building session ended "the agent exited with status 1" and its agent reported nothing
- **THEN** its row reads "Building · Failed: exited with status 1" in the danger colour

#### Scenario: Session at the usage limit
- **WHEN** a building session ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z" and its agent reported nothing
- **THEN** its row reads "Building · stopped at the Claude usage limit", not in the danger colour

### Requirement: Task details beside the task
The side SHALL show the task's description, its slug, followed by " · branch <branch>" only when the branch is named differently from the slug, the pull request URL when any, "Open worktree in VS Code" when the task has a worktree, and its history latest first, each entry with its time ("11:42" today, "3 Dec 11:42" on another day this year, "28 Nov 2025 09:15" before), shown whole, and a sentence for its event.

#### Scenario: Details
- **WHEN** a task with slug `add-due-dates` on branch `add-due-dates` is opened
- **THEN** the side reads its description and "add-due-dates", with no "· branch add-due-dates"

#### Scenario: Branch named otherwise
- **WHEN** a task with slug `add-due-dates` on branch `feature/due-dates` is opened
- **THEN** the side reads "add-due-dates · branch feature/due-dates"

#### Scenario: Entry from another day
- **WHEN** a history entry is from 3 December at 14:50 and today is 4 December
- **THEN** its time reads "3 Dec 14:50"

### Requirement: Moves beside the task
The side SHALL say, under the phase, what the task waits for in a box, amber only when the next move is the human's:
- in the backlog, "Your move" with "Start planning" (staying on the task), disabled with the project's missing items listed under it while the project is not ready;
- with no agent running and a ready project, "No agent is running", the task's `problem` when it has one, and "Start agent", which asks the factory to run the task now;
- with no agent running in a project that is not ready, "The project is not ready", the project's missing items, and no "Start agent";
- when published, "Your move", "Open pull request" and "Close if merged", as on the board (see `desktop-board`);
- queued, "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.", neutral;
- paused, "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.", neutral;
- limited, "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it), neutral;
- with an agent at work, "Agent is planning|building|verifying|opening the pull request" (by phase) and "This page updates when the agent is done.", in the agent's blue.

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the side shows "No agent is running", that problem, and "Start agent", in the amber box

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the side shows "The project is not ready" and the 4 missing playbooks, and no "Start agent" button

#### Scenario: Start planning while not ready
- **WHEN** a backlog task is opened in a project that is not ready
- **THEN** "Start planning" is disabled and the missing items are listed under it

#### Scenario: Queued
- **WHEN** a building task second of two in the scheduler's queue is opened
- **THEN** the side's box reads "Waiting for an agent" and "2 of 2 in the queue. An agent starts on it when one is free." in the neutral style, not amber

#### Scenario: Agent at work
- **WHEN** a task an agent is building is opened
- **THEN** the side's box reads "Agent is building" and "This page updates when the agent is done." in the agent's blue style

## ADDED Requirements

### Requirement: Log of a history entry
A history entry whose note ends with "; its log is <path>" SHALL be said without that part, followed by an "Open log" link that opens the log dialog on the log named like the path's last part. The absolute path SHALL NOT be shown.

#### Scenario: Agent that stalled
- **WHEN** a history entry `agent stalled` has the note "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/add-due-dates/logs/agents/20261204T145054Z-building.jsonl"
- **THEN** it reads "The agent ended with nothing to act on: the agent exited with status 1 without reporting an outcome." followed by "Open log"
- **AND** clicking "Open log" opens the log dialog on `20261204T145054Z-building.jsonl`

#### Scenario: Entry without a log
- **WHEN** a history entry's note names no log
- **THEN** it reads as its sentence, with no "Open log"
