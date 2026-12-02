# Spec Delta

## ADDED Requirements

### Requirement: Events when a project's readiness changes
When a scheduler pass finds a project's readiness (see `project-readiness`) different from the one the previous pass found, `ready` or any item of `missing`, the server SHALL publish `changed` with that project and `task: null`. The first pass after the server starts SHALL publish nothing for it: a client reads the state first.

#### Scenario: Playbooks declared
- **WHEN** `yarrtube` was not ready and its missing playbooks are then declared and created
- **THEN** within `pass_interval_secs` seconds listeners receive `{"project": "yarrtube", "task": null, "kind": "changed"}`

#### Scenario: Nothing changes
- **WHEN** a project stays not ready for the same reasons across passes
- **THEN** no event is published for it

#### Scenario: One of several items fixed
- **WHEN** a project misses `cargo` and a playbook, and `cargo` is installed
- **THEN** listeners receive `changed` with `task: null` for it, though it is still not ready
