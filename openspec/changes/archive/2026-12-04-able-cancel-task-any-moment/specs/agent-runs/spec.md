## ADDED Requirements

### Requirement: Stopping one task's agent
The server SHALL be able to stop the agent session at work on one task, leaving every other session alone: SIGTERM to the session's process group, up to 5 seconds for the group to end, then SIGKILL to what is left. The run SHALL then fail with "the agent was stopped: its task was cancelled" without recording a stall, even when the agent ended by itself meanwhile; the failure SHALL go to the task's factory log.

#### Scenario: Stop one task's agent
- **WHEN** agents are at work on `add-due-dates` and `json-output` and the agent of `add-due-dates` is stopped
- **THEN** the process group of `add-due-dates`'s agent is ended within the grace, and `json-output`'s agent keeps running

#### Scenario: Agent that ignores SIGTERM
- **WHEN** the stopped agent's child ignores SIGTERM
- **THEN** the child is killed after the grace period and the run fails with "the agent was stopped: its task was cancelled"

#### Scenario: Stop before the agent starts
- **WHEN** a session is stopped after its start was recorded but before its process started
- **THEN** no process starts and the run fails with "the agent was not started: its task was cancelled"

#### Scenario: No stall for a stopped agent
- **WHEN** the agent of a task in `building` is stopped without having reported
- **THEN** the task's history has no `agent stalled` entry and its `failed_gates` is unchanged
- **AND** its factory log has a `run-failed` entry with message "the agent was stopped: its task was cancelled"
