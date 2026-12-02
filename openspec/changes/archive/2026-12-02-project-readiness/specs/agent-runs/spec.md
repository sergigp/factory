# Spec Delta

## MODIFIED Requirements

### Requirement: Readiness before any agent starts
Before starting any agent, the run SHALL check its project's readiness (see
`project-readiness`): the factory's own dependencies, the config values a run needs, the
programs of the declared checks and commands, and a playbook for every agent phase, not
only the task's phase and the ones after it. When the project is not ready it SHALL start
nothing, change nothing, and fail with code `project-not-ready` and "project '<project>' is
not ready: <missing>", the missing items joined by "; " in readiness order.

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
