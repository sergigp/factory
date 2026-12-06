## MODIFIED Requirements

### Requirement: Fake archive
The fake factory SHALL archive as the factory does (closed or cancelled before the local day began), leave archived tasks out of its board, mark its task views `archived`, and answer the archived list with the same `search`, `outcome`, `sort`, `offset`, `limit`, `counts` and `more` rules, each task with `cost_usd` and `agent_seconds` summed from its sample sessions (revise counted as review). It SHALL answer the archive stats with the same window and rules as the factory. Its sample data SHALL hold archived tasks of each outcome, from this week, last week and earlier months, with sessions of several phases and costs.

#### Scenario: Fake archive on screen
- **WHEN** the app runs with `npm run dev:fake` and the user opens the Archive
- **THEN** merged and cancelled sample tasks are listed in This week, Last week and month groups with their Took and Cost, none of them is on the board, and the aside shows the last 30 days and a cost bar of several phases

#### Scenario: Fake sort
- **WHEN** the user chooses "Most expensive" on the fake Archive
- **THEN** the sample tasks are listed most expensive first
