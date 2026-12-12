## MODIFIED Requirements

### Requirement: Running cards
Running SHALL show one card per task, two per row, each with a top edge in its phase's colour, the phase badge, its progress (while building with a known plan progress, a progress bar filled to done / total and "<done>/<total> tasks"; otherwise "round <failed gates + 1>"), "agent running" with a green dot, the time since its agent started (left out when not known) and the task's cost beside it ("21 m · $9.40", see "Task cost"), the title, the live tail in the dark log box, and the link "Full log". A click anywhere on the card SHALL open the task's screen, except a click on "Full log" or on an image thumbnail, which does only its own action, and a click that ends a text selection, which does nothing.

#### Scenario: Building
- **WHEN** an agent has built a task for 21 minutes with plan progress 5 of 10 and the task's `cost_usd` is 9.4
- **THEN** its card shows a progress bar at 5 of 10 and reads "5/10 tasks", "agent running", "21 m · $9.40" and the title

#### Scenario: Build not started
- **WHEN** an agent builds a task with plan progress 0 of 4
- **THEN** its card shows an empty progress bar and reads "0/4 tasks"

#### Scenario: Cost not known
- **WHEN** an agent has planned a task for 5 minutes and the task's `cost_usd` is null
- **THEN** its card reads "5 m" and shows no "$"

#### Scenario: Planning
- **WHEN** an agent plans a task with no failed gates
- **THEN** its card reads "round 1" and shows no progress bar

#### Scenario: Building without plan progress
- **WHEN** an agent builds a task whose plan progress is not known and 2 gates failed
- **THEN** its card reads "round 3" and shows no progress bar

#### Scenario: Open from anywhere on the card
- **WHEN** the user clicks the card's progress, its live tail or its title
- **THEN** the task's screen opens

#### Scenario: Open while naming
- **WHEN** the task's title is still being named and the user clicks the card
- **THEN** the task's screen opens

#### Scenario: No Open task link
- **WHEN** the board shows a Running card
- **THEN** it has no "Open task" link

#### Scenario: Full log
- **WHEN** the user clicks "Full log" on a card whose `current_log` is L
- **THEN** the log dialog opens on L and the task's screen does not open

#### Scenario: Selecting text
- **WHEN** the user selects text in the card's live tail
- **THEN** the task's screen does not open

#### Scenario: Slots busy
- **WHEN** the scheduler runs 2 tasks across every project and starts at most 3 agents
- **THEN** the Running hint reads "2 of 3 agent slots busy"
