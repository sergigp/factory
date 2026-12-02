# Spec Delta

## MODIFIED Requirements

### Requirement: Declared checks
A project SHALL be able to declare checks per phase as `[<phase>] checks` (name → shell command) and `build`, `test`, `lint` under `[commands]` (see `project-setup`). Declared phase checks SHALL run, and show, in the order they are written in the configuration; `build`, `test`, `lint` SHALL run in that order, only those declared, and only in `building` and `verification`. `{task}` in a command SHALL become the task's slug.

#### Scenario: Declared checks with placeholders
- **WHEN** planning declares `plan validates` = `openspec validate {task} --type change` and then `a plan exists` = `test -d openspec/changes/{task}`, and the first fails
- **THEN** the gate shows `questions answered`, then `plan validates` failing with ``` `openspec validate add-due-dates --type change` failed```, then `a plan exists` passing with `test -d openspec/changes/add-due-dates`

#### Scenario: Written order, not name order
- **WHEN** building declares `zeta` then `alpha`, as a table or as an inline table
- **THEN** the building gate runs and shows `zeta` before `alpha`, and `config` lists `building_checks` as `zeta` then `alpha`

#### Scenario: Publishing runs no build commands
- **WHEN** publishing declares `ci green` = `gh pr checks {task}` and `[commands]` declares build, test and lint
- **THEN** the publishing gate is `questions answered`, `pull request open`, `ci green`
