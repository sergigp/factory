## ADDED Requirements

### Requirement: Fake archive
The fake factory SHALL archive as the factory does (closed or cancelled before the local day began), leave archived tasks out of its board, mark its task views `archived`, and answer the archived list with the same `search`, `outcome`, `offset`, `limit`, `counts` and `more` rules. Its sample data SHALL hold archived tasks of each outcome, from this week, last week and earlier months.

#### Scenario: Fake archive on screen
- **WHEN** the app runs with `npm run dev:fake` and the user opens the Archive
- **THEN** merged and cancelled sample tasks are listed in This week, Last week and month groups, and none of them is on the board
