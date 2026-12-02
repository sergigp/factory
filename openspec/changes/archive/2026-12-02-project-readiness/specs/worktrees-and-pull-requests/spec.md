# Spec Delta

## MODIFIED Requirements

### Requirement: gh readiness check
As part of a project's readiness (see `project-readiness`), the system SHALL run `gh auth
status` in the main checkout, at most once every 60 seconds for the whole server, and SHALL
report the project not ready (`project-not-ready`) when `gh` cannot be run or exits
non-zero.

#### Scenario: gh not logged in
- **WHEN** `gh auth status` exits non-zero
- **THEN** running the task fails with `project-not-ready` mentioning `` `gh` is not logged in to GitHub; run `gh auth login` ``

#### Scenario: gh not installed
- **WHEN** `gh` cannot be executed
- **THEN** the problem reads `` `gh` is needed to open the pull request: <cause> ``
