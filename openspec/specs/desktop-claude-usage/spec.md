# desktop-claude-usage Specification

## Purpose
TBD - created by archiving change board-feedback-followup. Update Purpose after archive.

## Requirements

### Requirement: Claude usage widget
The board's sidebar SHALL show, above the Activity column, a region "Claude usage" headed "Claude usage" with "as of <time>" (the scheduler's `claude_usage.as_of` as the app's clock times say it: "14:56" today, "5 Dec 14:56" on another day; left out when `as_of` is null). Under it, two rows, "5-hour window" then "Weekly", each with its percent ("26%"), a bar filled to that percent (a `meter` with that value) and "resets <time> · in <duration>". The five-hour reset time SHALL read as the app's clock times say it; the weekly one SHALL always read as the weekday and the time ("Wed 22:00"). The duration SHALL read "<m> m" under an hour, "<h> h <m> m" under a day, and "<d> d <h> h" otherwise. The widget SHALL be read from the scheduler's status and move with it (see `desktop-board`, "Board follows the scheduler while agents work").

#### Scenario: Normal
- **WHEN** it is Sunday 14:00 and `claude_usage` is as_of 13:56, five-hour 26% resetting today at 18:00, weekly 45% resetting Wednesday at 22:00
- **THEN** the widget reads "Claude usage", "as of 13:56", "5-hour window 26% resets 18:00 · in 4 h 0 m" and "Weekly 45% resets Wed 22:00 · in 3 d 8 h"

#### Scenario: Under an hour
- **WHEN** the five-hour window resets in 42 minutes
- **THEN** its row ends "in 42 m"

#### Scenario: No reading yet
- **WHEN** the scheduler's status is known and its `claude_usage` is null, or a window is null
- **THEN** each missing row shows "—" and "known after the next agent run"

#### Scenario: Status not known
- **WHEN** the scheduler's status has not been read
- **THEN** the widget shows "Claude usage" and no rows

### Requirement: Usage widget states
Each row SHALL be in one of four states, decided from its window and now:
- past its reset (`resets_at` not after now): the percent reads "—", the bar is empty, and the line reads "reset at <time> · known after the next agent run"; the other row keeps its own state;
- at its limit (`status` `rejected`): the row is in the failure red, and under the rows the widget says "<window> limit reached. Agents paused until <reset time> · <n> queued tasks wait" (the window "5-hour" or "Weekly"; "1 queued task waits"; the count is every task in the scheduler's queue; left out at 0), in the failure red; when both are at their limit, the one that resets later is named;
- high (80% or more): the percent and bar in the needs-you amber;
- normal: otherwise.

#### Scenario: High
- **WHEN** the five-hour window is at 84% and allowed
- **THEN** its percent and bar are amber, and the weekly row is unchanged

#### Scenario: At the limit
- **WHEN** the five-hour window is at 100% with status `rejected`, resetting at 19:30, and 3 tasks wait in the scheduler's queue
- **THEN** the five-hour row is red and the widget says "5-hour limit reached. Agents paused until 19:30 · 3 queued tasks wait"

#### Scenario: Past its reset
- **WHEN** the five-hour window reset at 18:00, it is 18:05 and no new reading came, while the weekly window resets on Wednesday
- **THEN** the five-hour row reads "—" and "reset at 18:00 · known after the next agent run", and the weekly row keeps its percent

#### Scenario: Limit past its reset
- **WHEN** the five-hour window was `rejected` and its reset time has passed
- **THEN** its row is past its reset, not red, and the widget says nothing about paused agents
