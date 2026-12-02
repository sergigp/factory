# Spec Delta

## MODIFIED Requirements

### Requirement: Moves beside the task
The side SHALL offer:
- in the backlog, "Start planning" (staying on the task), disabled with the project's missing items listed under it while the project is not ready;
- with no agent running and a ready project, "No agent is running", the task's `problem` when it has one, and "Start agent", which asks the factory to run the task now;
- with no agent running in a project that is not ready, "The project is not ready", the project's missing items, and no "Start agent";
- when published, "Open pull request" and "Close if merged", as on the board (see `desktop-board`).

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the side shows "No agent is running", that problem, and "Start agent"

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the side shows "The project is not ready" and the 4 missing playbooks, and no "Start agent" button

#### Scenario: Start planning while not ready
- **WHEN** a backlog task is opened in a project that is not ready
- **THEN** "Start planning" is disabled and the missing items are listed under it
