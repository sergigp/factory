# Spec Delta

## MODIFIED Requirements

### Requirement: Waiting on you strip
Above the columns the board SHALL show a "Waiting on you · <n>" strip with a card per waiting task of the project, in the order the factory lists them, each with its description (opening the task), a sentence saying why and its next move. For each other project with waiting tasks it SHALL show a pill "<n> waiting in <project>" that switches to that project. When no task of the project waits, the strip SHALL show only those pills, with no heading; when no project has a waiting task, the board SHALL show no strip at all.

#### Scenario: Other projects waiting
- **WHEN** `yarrtube` has 1 waiting task and the user is on `todo-cli`
- **THEN** the strip shows "1 waiting in yarrtube", which switches to `yarrtube`

#### Scenario: Nothing waiting here, something elsewhere
- **WHEN** no task of `todo-cli` waits on the human, `yarrtube` has 1 waiting task and the user is on `todo-cli`
- **THEN** the strip shows only the pill "1 waiting in yarrtube", with no "Waiting on you · 0" heading and no "Nothing here needs you."

#### Scenario: Nothing waiting
- **WHEN** no task of any project waits on the human
- **THEN** the board shows no "Waiting on you" strip above the columns
