## ADDED Requirements

### Requirement: Usage beside the task
The side SHALL show a "Usage" section just above "History", with one row per phase that has an agent session, in pipeline order (Planning, Building, Verification, Publishing), then a "Total" row. Each row SHALL show the phase label, the summed run time of its sessions said as the agent sessions list says a duration, the summed cost, and the summed output and cache-write tokens. The section SHALL be hidden when the task has no session.

#### Scenario: Two phases
- **WHEN** a task had two planning sessions of 300 s and 420 s costing $1.50 and $2.73, and one building session of 3900 s costing $7.40
- **THEN** "Usage" lists "Planning" with "12 min" and "$4.23", "Building" with "1 h 05 min" and "$7.40", then "Total" with "1 h 17 min" and "$11.63"

#### Scenario: No session
- **WHEN** a task in the backlog is opened
- **THEN** the side has no "Usage" section

### Requirement: Tokens in the usage
Each usage row SHALL say its tokens as "<output> output · <cache write> cache write", each count under 1,000 as is, under a million in thousands with one decimal and "k", and above in millions with one decimal and "M".

#### Scenario: Building tokens
- **WHEN** the building sessions used 60,323 output tokens and 224,848 cache-write tokens
- **THEN** the Building row reads "60.3k output · 224.8k cache write"

#### Scenario: Large and small counts
- **WHEN** a phase used 512 output tokens and 1,250,000 cache-write tokens
- **THEN** its row reads "512 output · 1.3M cache write"

### Requirement: Usage not yet known
A session whose `usage` is null SHALL add nothing to a row's cost and tokens. A row with such a session SHALL show its cost followed by "+", with the title "<n> run(s) without a cost yet", and so SHALL the "Total" row. A session with no recorded duration SHALL add nothing to the run time.

#### Scenario: Killed run
- **WHEN** a task had a building session costing $7.40 and a second building session that was killed and left no usage
- **THEN** the Building row's cost reads "$7.40+" with the title "1 run without a cost yet", and the "Total" row's cost ends with "+"

#### Scenario: Agent at work
- **WHEN** a verification agent is at work and its session has no usage yet
- **THEN** the Verification row's cost reads "$0.00+"
