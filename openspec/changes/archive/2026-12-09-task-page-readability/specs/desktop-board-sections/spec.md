## MODIFIED Requirements

### Requirement: Phase badge
Every card and row SHALL show the task's phase as a badge with its name ("Planning", "Ready to build", "Building", …), in the phase's own text and ground colours, including Review, Revise and Merging; no two phases SHALL share a ground. Everywhere in the app (board, Archive, task screen) a badge SHALL have no dot and be as wide as its text: 20px tall, 0 8px padding, 11px text in weight 600, radius 4. In a row, the badge SHALL come first, after the queue's handle and place, left-aligned in a column 104px wide, so the badges of a section line up without being stretched whatever the phase. A task cancelled SHALL show the "Cancelled" badge, never "Closed". Every phase badge of the app (Activity, task screen) SHALL use the same colours.

#### Scenario: Badge
- **WHEN** a task in merging is in Pull requests
- **THEN** its row shows a "Merging" badge

#### Scenario: Every phase its own colour
- **WHEN** the board shows a badge of every phase
- **THEN** each badge's text and ground are its phase's pair of the design library, and no two badges have the same ground

#### Scenario: Badges line up
- **WHEN** Not started shows a "Backlog" row and Pull requests shows a "Review" row and a "Merging" row
- **THEN** in each section the titles start at the same distance from the badges' left edge

#### Scenario: As wide as its text
- **WHEN** Done recently shows a "Closed" row and a "Cancelled" row
- **THEN** each badge starts at the left of its column, shows no dot, and the two badges differ in width

#### Scenario: Task screen
- **WHEN** a closed task is opened
- **THEN** its "Closed" badge beside the title shows no dot
