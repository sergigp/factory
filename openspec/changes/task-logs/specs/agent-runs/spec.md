# Spec Delta

## MODIFIED Requirements

### Requirement: Readiness before any agent starts
Before starting any agent, the run SHALL check that the agent command is runnable, that
`[agent] timeout_minutes` is at least 1, that pull requests are reachable (see
`worktrees-and-pull-requests`), and that the playbook of the task's phase and of every
later agent phase resolves. On any failure it SHALL start nothing, change nothing in the
task's record (the failure goes to its factory log, see `task-timeline`), and
fail with code `not-ready-to-run` and "cannot run '<slug>': <problems>", problems joined
by "; " in that order.

#### Scenario: Everything missing
- **WHEN** a task in `building` is run, `claude` is not installed, `gh` is not logged in, `rust-audit.md` is missing for verification and publishing declares no playbook
- **THEN** it fails with "cannot run 'add-due-dates': the agent's command `claude` was not found; install it, or set `command` under [agent] in the config; <gh problem>; playbook 'rust-audit' not found; create rust-audit.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks); no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: Agent command resolution
- **WHEN** `[agent] command` contains a path separator
- **THEN** it is runnable only if that file exists
- **AND** a bare name is runnable only if a file of that name is in a `PATH` folder

#### Scenario: Zero timeout
- **WHEN** a task in `building` is run with `[agent] timeout_minutes = 0` and everything else ready
- **THEN** no agent starts, the task is unchanged, and it fails with code `not-ready-to-run` and "cannot run 'add-due-dates': `timeout_minutes` under [agent] must be at least 1"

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
