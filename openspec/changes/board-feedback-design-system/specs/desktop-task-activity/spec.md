## MODIFIED Requirements

### Requirement: One entry per agent session
Each agent session SHALL be one entry, at the session's start, saying the phase, how long it ran and how it ended. A session SHALL stand for the `agent started` entry that started it (the first `agent started` of its phase at or after the session's start, to the second, that no earlier session stands for) and for the `agent stalled` and `reported <outcome>` entries after that `agent started` and before the next one; those SHALL NOT be listed on their own. An `agent started`, `agent stalled` or `reported <outcome>` entry no session stands for SHALL be listed as its history sentence. `needs-human` and every move SHALL stay entries of their own.

#### Scenario: Started and ended
- **WHEN** a building session started at 15:31, the history has `agent started` at 15:31 and `agent stalled` at 15:32, and the session exited with status 1 after 75 seconds
- **THEN** the activity has one entry at 15:31, "Building agent · 1m 15s · exited with status 1", and no entry for `agent started` or `agent stalled`

#### Scenario: Agent reported done
- **WHEN** a planning session ended after 28 minutes, its agent reported done and the task moved to ready-to-build
- **THEN** the activity has "Planning agent · 28m 0s · reported done" and "Moved to Ready to build.", and no "The agent said it is done."

#### Scenario: Agent at work
- **WHEN** the newest session has no end recorded, started 5 minutes ago, and an agent runs the task
- **THEN** its entry reads "Building agent · running for 5 m"

#### Scenario: History without its session
- **WHEN** the history has `agent started` in building and the task has no session
- **THEN** the activity lists "An agent started building."

#### Scenario: Two sessions in the same second
- **WHEN** two building sessions and two `agent started` entries share the same second
- **THEN** each session stands for one of them, in order, and neither is listed on its own
