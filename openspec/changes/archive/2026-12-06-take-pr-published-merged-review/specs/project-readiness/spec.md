## MODIFIED Requirements

### Requirement: Every phase needs a playbook
Readiness SHALL require a playbook that resolves for every agent phase (planning, building, verification, publishing, revise), whatever phase the project's tasks are in.

#### Scenario: Only publishing lacks a playbook
- **WHEN** planning, building, verification and revise declare playbooks that exist and publishing declares none
- **THEN** the project is not ready, also for a task in planning, and `missing` is "no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: A project from before revise
- **WHEN** a project declares playbooks for planning, building, verification and publishing only
- **THEN** the project is not ready and `missing` is "no playbook declared for revise; set `playbook` under [revise] in the config"
